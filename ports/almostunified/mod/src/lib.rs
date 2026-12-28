//! Horizon port of AlmostUnified (`almostunified`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon host helpers live in `game.rs`; hooks and commands live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    AlmostUnifiedConfig, DuplicateReport, STRIP_DEFAULT_RADIUS, STRIP_MAX_RADIUS, StripJob,
    UnificationLookup, build_custom_tag_pack_files, format_help_lines, format_lookup,
    format_status, format_tag, unify_loot_table_json,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Shared runtime state held across hooks.
#[derive(Default)]
pub struct State {
    inner: Mutex<Runtime>,
}

#[derive(Default)]
struct Runtime {
    config: AlmostUnifiedConfig,
    lookup: Arc<UnificationLookup>,
    item_key_names: Arc<HashMap<ItemKey, String>>,
    duplicates: DuplicateReport,
    strip_job: Option<StripJob>,
    strip_cache: game::StripLayerCache,
    loot_tables_unified: u64,
    loot_drops_remapped: u64,
}

impl State {
    fn lock(&self) -> std::sync::MutexGuard<'_, Runtime> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn reload_from_host(&self, host: &dyn Host, load_configs: bool) -> (rules::LookupStats, usize) {
        let config = if load_configs {
            game::load_or_create_configs(host)
        } else {
            self.lock().config.clone()
        };
        let item_tags = game::collect_item_tags(host);
        let block_tags = game::collect_ore_in_ground_block_tags(host);
        let item_key_names = Arc::new(game::collect_item_key_names(host));
        let lookup = Arc::new(UnificationLookup::build_with_block_tags(
            &config,
            &item_tags,
            &block_tags,
        ));
        let duplicates = game::audit_duplicates(host, &config, &lookup);
        let stats = lookup.stats();
        let dup_count = duplicates.total_duplicates;

        let mut rt = self.lock();
        rt.config = config;
        rt.lookup = lookup;
        rt.item_key_names = item_key_names;
        rt.duplicates = duplicates;
        (stats, dup_count)
    }

    fn rebuild_lookup_only(&self, host: &dyn Host) {
        let config = self.lock().config.clone();
        let item_tags = game::collect_item_tags(host);
        let block_tags = game::collect_ore_in_ground_block_tags(host);
        let item_key_names = Arc::new(game::collect_item_key_names(host));
        let lookup = Arc::new(UnificationLookup::build_with_block_tags(
            &config,
            &item_tags,
            &block_tags,
        ));
        let mut rt = self.lock();
        rt.lookup = lookup;
        rt.item_key_names = item_key_names;
    }

    fn lookup_snapshot(&self) -> Arc<UnificationLookup> {
        Arc::clone(&self.lock().lookup)
    }

    fn choice_snapshot(&self) -> (Arc<UnificationLookup>, Arc<HashMap<ItemKey, String>>) {
        let rt = self.lock();
        (Arc::clone(&rt.lookup), Arc::clone(&rt.item_key_names))
    }

    #[doc(hidden)]
    pub fn set_for_test(&self, config: AlmostUnifiedConfig, lookup: Arc<UnificationLookup>) {
        let mut rt = self.lock();
        rt.config = config;
        rt.lookup = lookup;
    }

    #[doc(hidden)]
    pub fn loot_tables_unified(&self) -> u64 {
        self.lock().loot_tables_unified
    }
}

/// AlmostUnified native Horizon mod.
#[derive(Default)]
pub struct Almostunified {
    state: Arc<State>,
}

impl Almostunified {
    /// Construct a fresh instance sharing `state` (used by tests to inspect runtime state).
    pub fn with_state(state: Arc<State>) -> Self {
        Self { state }
    }

    fn handle_server_tick_phase(&self, host: &mut dyn ServerHost, phase: ServerTickPhase) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        if !matches!(phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let (mut job, mut cache) = {
            let mut rt = self.state.lock();
            let Some(j) = rt.strip_job.take() else {
                return;
            };
            let c = std::mem::take(&mut rt.strip_cache);
            (j, c)
        };
        let (finished, _removed) = game::step_stripper(host, &mut job, &mut cache);
        if finished {
            let msg = format!(
                "AlmostUnified strip complete: inspected={} removed={}",
                job.inspected, job.removed
            );
            let _ = host.messages().broadcast(Text::literal(msg));
        } else {
            let mut rt = self.state.lock();
            rt.strip_job = Some(job);
            rt.strip_cache = cache;
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Almostunified {
    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        let _ = self.state.reload_from_host(&*host, true);
    }

    fn tags_updated(&self, host: HostSide, event: &mut TagsUpdatedEvent) {
        if !event.cause.should_update_static_data() {
            return;
        }
        match host {
            HostSide::Server(server) => {
                if !server.on(rules::MOD_ID) {
                    return;
                }
                self.state.rebuild_lookup_only(&*server);
            }
            HostSide::Client(client) => {
                if !client.on(rules::MOD_ID) {
                    return;
                }
                self.state.rebuild_lookup_only(&*client);
            }
        }
    }

    fn loot_table_load(&self, _context: &dyn DataLoadContext, event: &mut LootTableLoadEvent<'_>) {
        let (enabled, lookup) = {
            let rt = self.state.lock();
            (rt.config.unify.loot_unification, Arc::clone(&rt.lookup))
        };
        if !enabled {
            return;
        }
        let Some(mut local_table) = game::from_api_json(event.table) else {
            return;
        };
        let (changed, _count) = unify_loot_table_json(event.id, &mut local_table, &lookup);
        if changed {
            if let Some(api_table) = game::to_api_json(&local_table) {
                *event.table = api_table;
            }
            self.state.lock().loot_tables_unified += 1;
        }
    }

    fn data_pack_files(&self, host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        let tags_cfg = game::load_tags_config(&*host);
        let files = build_custom_tag_pack_files(&tags_cfg);
        if !files.is_empty() {
            event.files.extend(files);
        }
        self.state.lock().config.tags = tags_cfg;
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        let (enabled, lookup) = {
            let rt = self.state.lock();
            (rt.config.unify.loot_unification, Arc::clone(&rt.lookup))
        };
        if !enabled || lookup.is_ignored_loot_table(event.context.table) {
            return;
        }
        let mut remapped = 0u64;
        for stack in event.drops.iter_mut() {
            let current = stack.item().id(host);
            if let Some(target) = lookup.variant_item_target(&current)
                && target != current
                && let Some(replaced) = game::remap_stack(&*host, stack, target)
            {
                *stack = replaced;
                remapped += 1;
            }
        }
        if remapped > 0 {
            self.state.lock().loot_drops_remapped += remapped;
        }
    }

    fn crafting_recipe_choice(
        &self,
        _context: &dyn LoopContext,
        event: &mut CraftingRecipeChoiceEvent<'_>,
    ) {
        if event.results.len() <= 1 {
            return;
        }
        let (lookup, key_names) = self.state.choice_snapshot();
        let recipe_ids: Vec<&str> = event.recipes.iter().map(String::as_str).collect();
        let result_ids: Vec<&str> = event
            .results
            .iter()
            .map(|stack| {
                key_names
                    .get(&stack.item())
                    .map(String::as_str)
                    .unwrap_or("")
            })
            .collect();
        let chosen = lookup.choose_crafting_recipe_with_ids(&recipe_ids, &result_ids);
        if chosen < event.results.len() {
            event.choice = chosen as u32;
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        self.handle_server_tick_phase(host, event.phase);
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        event.commands.push(Command::new("almostunified"));
        event.commands.push(Command::new("almostunified help"));
        event.commands.push(Command::new("almostunified status"));
        event.commands.push(Command::new("almostunified lookup <item:id>"));
        event.commands.push(Command::new("almostunified tag <tag:id>"));
        event.commands.push(Command::op("almostunified strip", 2));
        event
            .commands
            .push(Command::op("almostunified strip <radius:integer>", 2));
        event.commands.push(Command::op("almostunified reload", 2));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let lits = &event.command.literals;
        if lits.first().map(String::as_str) != Some("almostunified") {
            return Flow::Continue;
        }
        if !host.on(rules::MOD_ID) {
            return Flow::Continue;
        }

        match lits.get(1).map(String::as_str) {
            None | Some("help") => {
                for line in format_help_lines() {
                    game::feedback(host, line);
                }
                Flow::Cancel
            }
            Some("status") => {
                let msg = {
                    let rt = self.state.lock();
                    format_status(
                        rt.lookup.stats(),
                        rt.config.unify.mod_priorities.len(),
                        rt.config.unify.loot_unification,
                        rt.loot_tables_unified,
                        rt.loot_drops_remapped,
                        rt.duplicates.total_duplicates,
                        rt.strip_job.as_ref().map(StripJob::remaining),
                    )
                };
                game::feedback(host, msg);
                Flow::Cancel
            }
            Some("lookup") => {
                let Some(item_id) = arg_id(event.command, "item") else {
                    game::feedback(host, "Usage: /almostunified lookup <item:id>");
                    return Flow::Cancel;
                };
                let msg = format_lookup(&item_id, &self.state.lookup_snapshot());
                game::feedback(host, msg);
                Flow::Cancel
            }
            Some("tag") => {
                let Some(tag_id) = arg_id(event.command, "tag") else {
                    game::feedback(host, "Usage: /almostunified tag <tag:id>");
                    return Flow::Cancel;
                };
                let msg = format_tag(&tag_id, &self.state.lookup_snapshot());
                game::feedback(host, msg);
                Flow::Cancel
            }
            Some("reload") => {
                let (stats, dups) = self.state.reload_from_host(&*host, true);
                game::feedback(
                    host,
                    format!(
                        "AlmostUnified Reloaded: tags={} unified={} duplicates={}",
                        stats.active_tags, stats.unified_mappings, dups
                    ),
                );
                Flow::Cancel
            }
            Some("strip") => {
                if !matches!(event.source, CommandSource::Player { .. }) {
                    game::feedback(host, "This command can only be used in-game!");
                    return Flow::Cancel;
                }
                let raw_radius = arg_int(event.command, "radius").unwrap_or(STRIP_DEFAULT_RADIUS);
                let radius = raw_radius.clamp(0, STRIP_MAX_RADIUS);
                let pos = event.command.position;
                let dim = event
                    .command
                    .dimension
                    .id(host)
                    .unwrap_or_else(|| "minecraft:overworld".to_owned());
                let (min_y, max_y_excl) = host
                    .levels()
                    .list_levels()
                    .into_iter()
                    .find(|l| l.dimension_id() == dim)
                    .and_then(|l| l.height(host))
                    .map(|(min_y, height)| (min_y, min_y + height))
                    .unwrap_or((-64, 320));
                let job = StripJob::new(
                    dim,
                    pos[0].floor() as i32,
                    pos[2].floor() as i32,
                    radius,
                    min_y,
                    max_y_excl,
                );
                let total = job.total;
                {
                    let mut rt = self.state.lock();
                    rt.strip_job = Some(job);
                    rt.strip_cache = game::StripLayerCache::default();
                }
                game::feedback(
                    host,
                    format!(
                        "AlmostUnified strip queued: radius={radius} blocks={total} (4096/tick)"
                    ),
                );
                Flow::Cancel
            }
            Some(_) => Flow::Continue,
        }
    }
}

#[doc(hidden)]
pub fn arg_id(cmd: &CommandInvocation, name: &str) -> Option<String> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::ResourceOrTag { id, .. } => Some(id.to_string()),
        _ => None,
    })
}

#[doc(hidden)]
pub fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find(|a| a.name == name).and_then(|a| match &a.value {
        CommandArgumentValue::Integer(v) => Some(*v),
        _ => None,
    })
}
