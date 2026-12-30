//! Horizon port of BotanyPots-Mystical (`botanypotsmystical`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Jar-extracted crop/soil/tag definitions live in generated `data_catalog.rs`.
//! Horizon host glue (recipe type/serializer registration, config files, dynamic data-pack
//! overlays, reload-stable recipe cache, and typed commands) lives here.

pub mod data_catalog;
pub mod rules;
mod game;

use mod_api::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

/// Shared runtime state across hooks.
#[derive(Default)]
pub struct State {
    config: RwLock<rules::GeneralConfig>,
    tiers: RwLock<rules::TierConfigStore>,
    loaded_crops: RwLock<Vec<String>>,
    has_botanypots: AtomicBool,
    has_mysticalagriculture: AtomicBool,
    has_mysticalagradditions: AtomicBool,
}

impl State {
    fn snapshot_loaded_mods(&self, mods: &LoadedMods) {
        self.has_botanypots
            .store(mods.get("botanypots").is_some(), Ordering::Relaxed);
        self.has_mysticalagriculture
            .store(mods.get("mysticalagriculture").is_some(), Ordering::Relaxed);
        self.has_mysticalagradditions
            .store(mods.get("mysticalagradditions").is_some(), Ordering::Relaxed);
    }

    fn snapshot_config(&self) -> rules::GeneralConfig {
        self.config.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn snapshot_tiers(&self) -> rules::TierConfigStore {
        self.tiers.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn loaded_crop_count(&self) -> usize {
        self.loaded_crops
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .len()
    }

    fn apply_config_file(&self, file: &ConfigFile) {
        self.apply_config_text(&file.mod_id, &file.file, &file.text);
    }

    fn apply_config_text(&self, mod_id: &str, file: &str, text: &str) {
        if mod_id != rules::MOD_ID {
            return;
        }
        match file {
            rules::CONFIG_FILE_GENERAL => {
                let mut cfg = self.config.write().unwrap_or_else(|e| e.into_inner());
                cfg.merge_toml(text);
            }
            rules::CONFIG_FILE_TIERS => {
                let mut tiers = self.tiers.write().unwrap_or_else(|e| e.into_inner());
                tiers.merge_toml(text);
            }
            _ => {}
        }
    }

    fn clear_loaded_crops(&self) {
        let mut crops = self.loaded_crops.write().unwrap_or_else(|e| e.into_inner());
        crops.clear();
    }

    fn rebuild_loaded_crops(&self, host: &dyn Host) {
        let recipes = host.recipes_of_type(rules::RECIPE_TYPE_MYSTICAL_CROP);
        let mut next = Vec::with_capacity(recipes.len());
        for recipe in recipes.iter() {
            let json_text = recipe.json.to_string();
            if let Ok(crop_id) = rules::parse_mystical_crop_recipe(&json_text) {
                next.push(crop_id);
            }
        }
        let mut crops = self.loaded_crops.write().unwrap_or_else(|e| e.into_inner());
        *crops = next;
    }
}

#[derive(Default)]
pub struct Botanypotsmystical {
    state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Botanypotsmystical {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        // Snapshot optional companion mod presence during Registration phase.
        self.state.snapshot_loaded_mods(ctx.mods());

        // Matches MysticalBotanyPotsContent.defineRecipeSerializers:
        // registers `botanypotsmystical:mystical_crop` recipe type and raw JSON serializer.
        r.register_recipe_type(rules::RECIPE_TYPE_MYSTICAL_CROP);
        r.register_raw_recipe_serializer(
            rules::RECIPE_TYPE_MYSTICAL_CROP,
            rules::RECIPE_TYPE_MYSTICAL_CROP,
        );
    }

    fn register_configs(&self, _host: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(
            Config::new(
                rules::MOD_ID,
                ConfigKind::Common,
                &rules::GeneralConfig::default().to_toml(),
            )
            .file(rules::CONFIG_FILE_GENERAL),
        );
        event.configs.push(
            Config::new(
                rules::MOD_ID,
                ConfigKind::Common,
                &rules::TierConfigStore::default().to_toml(),
            )
            .file(rules::CONFIG_FILE_TIERS),
        );
    }

    fn config_loading(&self, _host: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
        self.state.apply_config_file(event.config);
    }

    fn config_reloading(&self, _host: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
        self.state.apply_config_file(event.config);
    }

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        // Horizon registry botanypots 0.2.43 does not yet register `botanypots:block_derived_soil`;
        // emitting those recipe JSONs causes the datapack loader to reject the entire pack.
        // Mark farmland tag references optional when `mysticalagriculture` is absent so the
        // `botanypots:soil/dirt` tag loads cleanly without missing-reference errors.
        let _ = self.state.has_botanypots.load(Ordering::Relaxed);
        let has_ma = self.state.has_mysticalagriculture.load(Ordering::Relaxed);
        event
            .files
            .extend(game::build_data_pack_overlays_for(false, has_ma));
    }

    fn server_about_to_start(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut ServerAboutToStartEvent,
    ) {
        self.state.clear_loaded_crops();
    }

    fn server_stopping(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut ServerStoppingEvent,
    ) {
        self.state.clear_loaded_crops();
    }

    fn tags_updated(&self, host: HostSide<'_>, event: &mut TagsUpdatedEvent) {
        if matches!(event.cause, TagsUpdateCause::ServerDataLoad { .. }) {
            if let HostSide::Server(server_host) = host {
                self.state.rebuild_loaded_crops(&*server_host);
            }
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .push(Command::new("botanypotsmystical status").alias("bpm"));
        event.commands.push(Command::new("botanypotsmystical soils"));
        event.commands.push(Command::new("botanypotsmystical tiers"));
        event
            .commands
            .push(Command::new("botanypotsmystical generate <crop_id:id>"));
        event.commands.push(Command::new(
            "botanypotsmystical resolve <crop_id:id> [tier:integer]",
        ));
        event.commands.push(Command::op(
            "botanypotsmystical set <key:word> <value:word>",
            2,
        ));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let lits: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let is_root = matches!(lits.first().copied(), Some("botanypotsmystical" | "bpm"));
        if !is_root {
            return Flow::Continue;
        }

        let sub = lits.get(1).copied().unwrap_or("");
        match sub {
            "status" => {
                let cfg = self.state.snapshot_config();
                let loaded = self.state.loaded_crop_count();
                let has_bp = self.state.has_botanypots.load(Ordering::Relaxed);
                let has_ma = self.state.has_mysticalagriculture.load(Ordering::Relaxed);
                let has_madd = self.state.has_mysticalagradditions.load(Ordering::Relaxed);
                game::feedback(
                    host,
                    format!(
                        "botanypotsmystical: catalog_crops={} loaded_recipes={} soils={} | require_soil_tier={} allow_seed_drops={} secondary_seed_drops={} allow_fertilized_essence={} essence_chance={:.2} | mods(botanypots={}, mysticalagriculture={}, mysticalagradditions={})",
                        data_catalog::JAR_CROPS.len(),
                        loaded,
                        data_catalog::JAR_SOILS.len(),
                        cfg.require_soil_tier,
                        cfg.allow_seed_drops,
                        cfg.secondary_seed_drops,
                        cfg.allow_fertilized_essence_drops,
                        cfg.fertilized_essence_drop_chance,
                        has_bp,
                        has_ma,
                        has_madd,
                    ),
                );
                Flow::Cancel
            }
            "soils" => {
                game::feedback(
                    host,
                    format!(
                        "botanypotsmystical soils ({}):",
                        data_catalog::JAR_SOILS.len()
                    ),
                );
                for soil in data_catalog::JAR_SOILS {
                    game::feedback(
                        host,
                        format!("  {} (+{:.0}%)", soil.block_id, soil.growth_modifier * 100.0),
                    );
                }
                Flow::Cancel
            }
            "tiers" => {
                let tiers = self.state.snapshot_tiers();
                let has_madd = self.state.has_mysticalagradditions.load(Ordering::Relaxed);
                game::feedback(host, "botanypotsmystical tiers:");
                for tier in rules::CropTier::all_builtins() {
                    let rate = tiers.get(&tier).tier_tick_rate;
                    let soil = rules::soil_tag_for_tier(&tier.id, has_madd)
                        .map(|t| format!("#{t}"))
                        .unwrap_or_else(|| tier.farmland_id.clone());
                    game::feedback(
                        host,
                        format!("  {} (val={}): {}t ({:.1}s), soil={soil}", tier.id, tier.value, rate, f64::from(rate) / 20.0),
                    );
                }
                Flow::Cancel
            }
            "generate" => {
                let Some(CommandArgumentValue::String(crop_id)) = event.command.argument("crop_id")
                else {
                    game::failure(host, "missing argument: crop_id");
                    return Flow::Cancel;
                };
                if let Some(entry) = game::find_jar_crop(crop_id) {
                    let json = rules::generate_upstream_crop_json(
                        entry.block_id,
                        entry.seed_id,
                        entry.crop_id,
                    );
                    game::feedback(host, json);
                } else {
                    let name = crop_id.split_once(':').map_or(crop_id.as_str(), |(_, p)| p);
                    let json = rules::generate_upstream_crop_json(
                        &format!("mysticalagriculture:{name}_crop"),
                        &format!("mysticalagriculture:{name}_seeds"),
                        crop_id,
                    );
                    game::feedback(host, json);
                }
                Flow::Cancel
            }
            "resolve" => {
                let Some(CommandArgumentValue::String(crop_id)) = event.command.argument("crop_id")
                else {
                    game::failure(host, "missing argument: crop_id");
                    return Flow::Cancel;
                };
                let known_crux = rules::crux_block_for_crop(crop_id);
                let tier_val = match event.command.argument("tier") {
                    Some(CommandArgumentValue::Integer(v)) => *v,
                    _ if known_crux.is_some() => 6,
                    _ => 1,
                };
                let tier = rules::CropTier::by_value(tier_val);
                let mut desc = rules::CropDescriptor::from_crop_id(crop_id, tier);
                if let Some(entry) = game::find_jar_crop(crop_id) {
                    desc.crop_block_id = entry.block_id.to_owned();
                    desc.seeds_item_id = entry.seed_id.to_owned();
                }
                desc.crux_block_id = known_crux.map(str::to_owned);
                let cfg = self.state.snapshot_config();
                let tiers = self.state.snapshot_tiers();
                let has_madd = self.state.has_mysticalagradditions.load(Ordering::Relaxed);
                let resolved = rules::resolve_mystical_crop(&desc, &cfg, &tiers, has_madd);
                for line in game::format_resolved_crop(&resolved) {
                    game::feedback(host, line);
                }
                Flow::Cancel
            }
            "set" => {
                let Some(CommandArgumentValue::String(key)) = event.command.argument("key") else {
                    game::failure(host, "missing argument: key");
                    return Flow::Cancel;
                };
                let Some(CommandArgumentValue::String(value)) = event.command.argument("value")
                else {
                    game::failure(host, "missing argument: value");
                    return Flow::Cancel;
                };
                let result = {
                    let mut cfg = self.state.config.write().unwrap_or_else(|e| e.into_inner());
                    cfg.set_key(key, value)
                };
                match result {
                    Ok(msg) => game::feedback(host, format!("botanypotsmystical set {msg}")),
                    Err(err) => game::failure(host, err),
                }
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_entries(mod_impl: Botanypotsmystical) -> Vec<ModEntry> {
        vec![ModEntry::new("botanypotsmystical", Box::new(mod_impl))]
    }

    #[test]
    fn registers_commands_and_configs_on_fake_host() {
        let entries = make_entries(Botanypotsmystical::default());
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();

            let mut configs = Vec::new();
            let mut cfg_event = RegisterConfigsEvent {
                configs: &mut configs,
            };
            Botanypotsmystical::default().register_configs(HostSide::Server(&mut host), &mut cfg_event);
            assert_eq!(configs.len(), 2);
            assert_eq!(configs[0].file, rules::CONFIG_FILE_GENERAL);
            assert_eq!(configs[1].file, rules::CONFIG_FILE_TIERS);

            let mut commands = Vec::new();
            let mut cmd_event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            Botanypotsmystical::default().register_commands(&mut host, &mut cmd_event);
            assert_eq!(commands.len(), 6);
            assert_eq!(commands[0].usage, "botanypotsmystical status");
            assert_eq!(commands[0].aliases, vec!["bpm".to_owned()]);
            assert_eq!(commands[5].level, 2);
        });
    }

    #[test]
    fn data_pack_files_emits_dirt_tag_overlay() {
        let entries = make_entries(Botanypotsmystical::default());
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut files = Vec::new();
            let mut event = DataPackFilesEvent { files: &mut files };
            Botanypotsmystical::default().data_pack_files(&mut host, &mut event);
            // Without `mysticalagriculture` loaded, every dirt tag entry is marked optional
            // so Horizon's tag loader does not emit missing-reference errors.
            assert!(files.iter().any(|(k, _)| k == "tags/botanypots:item/soil/dirt"));
            assert!(!files.iter().any(|(k, _)| k.starts_with("recipe/botanypots:")));
            let dirt = files
                .iter()
                .find(|(k, _)| k == "tags/botanypots:item/soil/dirt")
                .unwrap();
            let text = std::str::from_utf8(&dirt.1).unwrap();
            assert!(text.contains("{\"id\":\"mysticalagriculture:inferium_farmland\",\"required\":false}"));
            assert!(text.contains("{\"id\":\"mysticalagradditions:insanium_farmland\",\"required\":false}"));

            // With `mysticalagriculture` loaded, exact upstream required flags are preserved.
            let upstream = game::build_data_pack_overlays_for(false, true);
            let upstream_text = std::str::from_utf8(
                &upstream
                    .iter()
                    .find(|(k, _)| k == "tags/botanypots:item/soil/dirt")
                    .unwrap()
                    .1,
            )
            .unwrap();
            assert!(upstream_text.contains("\"mysticalagriculture:inferium_farmland\""));
            assert!(upstream_text.contains("{\"id\":\"mysticalagradditions:insanium_farmland\",\"required\":false}"));
        });
    }

    #[test]
    fn full_soil_overlays_include_all_twelve_soils() {
        let files = game::build_data_pack_overlays(true);
        assert_eq!(files.len(), 13);
        assert_eq!(
            files
                .iter()
                .filter(|(k, _)| k.starts_with("recipe/botanypots:"))
                .count(),
            12
        );
    }

    #[test]
    fn catalog_contains_expected_upstream_counts() {
        assert_eq!(data_catalog::JAR_CROPS.len(), 154);
        assert_eq!(data_catalog::JAR_SOILS.len(), 12);
        assert_eq!(data_catalog::DIRT_SOIL_TAG_ENTRIES.len(), 6);
        assert!(game::find_jar_crop("mysticalagriculture:inferium").is_some());
        assert!(game::find_jar_crop("mysticalagradditions:nether_star").is_some());
        assert!(game::find_jar_crop("mysticalcustomization:allthemodium").is_some());
    }

    #[test]
    fn config_loading_and_reloading_update_state() {
        let m = Botanypotsmystical::default();
        let entries = make_entries(Botanypotsmystical::default());
        testing::with_mods(entries.into(), || {
            m.state.apply_config_text(
                rules::MOD_ID,
                rules::CONFIG_FILE_GENERAL,
                "require_soil_tier = false\nfertilized_essence_drop_chance = 0.25\n",
            );
            let cfg = m.state.snapshot_config();
            assert!(!cfg.require_soil_tier);
            assert!((cfg.fertilized_essence_drop_chance - 0.25).abs() < 1e-9);

            m.state.apply_config_text(
                rules::MOD_ID,
                rules::CONFIG_FILE_GENERAL,
                "allow_seed_drops = false\n",
            );
            let cfg = m.state.snapshot_config();
            assert!(!cfg.allow_seed_drops);
            assert!(!cfg.require_soil_tier);

            // Foreign mod config is ignored.
            m.state.apply_config_text(
                "other_mod",
                rules::CONFIG_FILE_GENERAL,
                "allow_seed_drops = true\n",
            );
            assert!(!m.state.snapshot_config().allow_seed_drops);

            // Tier override applies cleanly.
            m.state.apply_config_text(
                rules::MOD_ID,
                rules::CONFIG_FILE_TIERS,
                "\"mysticalagriculture:1\" = 400\n",
            );
            let tiers = m.state.snapshot_tiers();
            assert_eq!(
                tiers
                    .get(&rules::CropTier::builtin("mysticalagriculture:1").unwrap())
                    .tier_tick_rate,
                400
            );
        });
    }

    #[test]
    fn commands_status_soils_tiers_generate_resolve_and_set() {
        let m = Botanypotsmystical::default();
        let entries = make_entries(Botanypotsmystical::default());
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };
            let run = |host: &mut FakeHost, literals: &[&str], args: Vec<(&str, CommandArgumentValue)>| {
                let cmd = CommandInvocation::new(
                    literals.iter().map(|s| (*s).to_owned()).collect(),
                    args.into_iter()
                        .map(|(k, v)| CommandArgument::new(k.to_owned(), v))
                        .collect(),
                    DimensionKey::OVERWORLD,
                    [0.0, 64.0, 0.0],
                );
                let mut event = RunModCommandEvent {
                    source: &source,
                    command: &cmd,
                    cancelled: false,
                };
                m.run_mod_command(host, &mut event)
            };

            assert_eq!(run(&mut host, &["botanypotsmystical", "status"], vec![]), Flow::Cancel);
            assert_eq!(run(&mut host, &["botanypotsmystical", "soils"], vec![]), Flow::Cancel);
            assert_eq!(run(&mut host, &["botanypotsmystical", "tiers"], vec![]), Flow::Cancel);
            assert_eq!(
                run(
                    &mut host,
                    &["botanypotsmystical", "generate"],
                    vec![("crop_id", CommandArgumentValue::String("mysticalagriculture:inferium".into()))]
                ),
                Flow::Cancel
            );
            assert_eq!(
                run(
                    &mut host,
                    &["botanypotsmystical", "resolve"],
                    vec![
                        ("crop_id", CommandArgumentValue::String("mysticalagriculture:diamond".into())),
                        ("tier", CommandArgumentValue::Integer(5)),
                    ]
                ),
                Flow::Cancel
            );
            assert_eq!(
                run(
                    &mut host,
                    &["botanypotsmystical", "set"],
                    vec![
                        ("key", CommandArgumentValue::String("require_soil_tier".into())),
                        ("value", CommandArgumentValue::String("false".into())),
                    ]
                ),
                Flow::Cancel
            );
            assert!(!m.state.snapshot_config().require_soil_tier);

            assert_eq!(run(&mut host, &["other", "cmd"], vec![]), Flow::Continue);

            let joined: Vec<String> = host
                .commands
                .feedback
                .iter()
                .map(|t| t.plain())
                .collect();
            assert!(joined.iter().any(|s| s.contains("catalog_crops=154")));
            assert!(joined.iter().any(|s| s.contains("mysticalagradditions:dragon_egg_crux (+50%)")));
            assert!(joined.iter().any(|s| s.contains("mysticalagriculture:5 (val=5): 2400t")));
            assert!(joined.iter().any(|s| s.contains("\"type\":\"botanypotsmystical:mystical_crop\"")));
            assert!(joined.iter().any(|s| s.contains("growth_ticks: 2400")));
        });
    }

    #[test]
    fn resolve_auto_attaches_crux_and_defaults_to_tier_six() {
        let m = Botanypotsmystical::default();
        let entries = make_entries(Botanypotsmystical::default());
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };
            let cmd = CommandInvocation::new(
                vec!["botanypotsmystical".into(), "resolve".into()],
                vec![CommandArgument::new(
                    "crop_id".into(),
                    CommandArgumentValue::String("mysticalagradditions:nether_star".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let mut event = RunModCommandEvent {
                source: &source,
                command: &cmd,
                cancelled: false,
            };
            assert_eq!(m.run_mod_command(&mut host, &mut event), Flow::Cancel);
            let lines: Vec<String> = host.commands.feedback.iter().map(|t| t.plain()).collect();
            assert!(lines.iter().any(|s| s.contains("mysticalagradditions:nether_star_crux")));
            assert!(lines.iter().any(|s| s.contains("growth_ticks: 2700")));
            assert!(lines.iter().any(|s| s.contains("mysticalagriculture:nether_star_seeds")));
        });
    }

    #[test]
    fn bpm_alias_generate_variants_and_invalid_set_preserve_state() {
        let m = Botanypotsmystical::default();
        let entries = make_entries(Botanypotsmystical::default());
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let source = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };
            let run = |host: &mut FakeHost, literals: &[&str], args: Vec<(&str, CommandArgumentValue)>| {
                let cmd = CommandInvocation::new(
                    literals.iter().map(|s| (*s).to_owned()).collect(),
                    args.into_iter()
                        .map(|(k, v)| CommandArgument::new(k.to_owned(), v))
                        .collect(),
                    DimensionKey::OVERWORLD,
                    [0.0, 64.0, 0.0],
                );
                let mut event = RunModCommandEvent {
                    source: &source,
                    command: &cmd,
                    cancelled: false,
                };
                m.run_mod_command(host, &mut event)
            };

            assert_eq!(run(&mut host, &["bpm", "status"], vec![]), Flow::Cancel);
            assert_eq!(
                run(
                    &mut host,
                    &["botanypotsmystical", "generate"],
                    vec![("crop_id", CommandArgumentValue::String("mysticalcustomization:allthemodium".into()))],
                ),
                Flow::Cancel
            );
            assert_eq!(
                run(
                    &mut host,
                    &["botanypotsmystical", "generate"],
                    vec![("crop_id", CommandArgumentValue::String("custommod:example".into()))],
                ),
                Flow::Cancel
            );
            assert_eq!(
                run(
                    &mut host,
                    &["botanypotsmystical", "set"],
                    vec![
                        ("key", CommandArgumentValue::String("fertilized_essence_drop_chance".into())),
                        ("value", CommandArgumentValue::String("0.5".into())),
                    ],
                ),
                Flow::Cancel
            );
            assert_eq!(
                run(
                    &mut host,
                    &["botanypotsmystical", "set"],
                    vec![
                        ("key", CommandArgumentValue::String("fertilized_essence_drop_chance".into())),
                        ("value", CommandArgumentValue::String("not_a_number".into())),
                    ],
                ),
                Flow::Cancel
            );
            assert!((m.state.snapshot_config().fertilized_essence_drop_chance - 0.5).abs() < 1e-9);
            let lines: Vec<String> = host.commands.feedback.iter().map(|t| t.plain()).collect();
            assert!(lines.iter().any(|s| s.contains("catalog_crops=154")));
            assert!(lines.iter().any(|s| s.contains("\"mysticalagriculture:allthemodium_crop\"")));
            assert!(lines.iter().any(|s| s.contains("\"mysticalagriculture:example_seeds\"")));
            assert!(lines.iter().any(|s| s.contains("fertilized_essence_drop_chance = 0.5")));
            assert!(!host.commands.failure.is_empty());
        });
    }

    #[test]
    fn all_packaged_crop_recipes_and_lifecycle_clear_work() {
        let recipe_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("data/botanypotsmystical/recipe");
        let mut stack = vec![recipe_root];
        let mut parsed_ids = Vec::new();
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
                    let raw = std::fs::read_to_string(&path).unwrap();
                    let crop_id = rules::parse_mystical_crop_recipe(&raw).unwrap();
                    assert!(!raw.contains("bookshelf:load_conditions"), "unstripped load condition in {path:?}");
                    assert!(game::find_jar_crop(&crop_id).is_some(), "missing catalog entry for {crop_id}");
                    parsed_ids.push(crop_id);
                }
            }
        }
        assert_eq!(parsed_ids.len(), data_catalog::JAR_CROPS.len());

        let m = Botanypotsmystical::default();
        let entries = make_entries(Botanypotsmystical::default());
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            m.state
                .loaded_crops
                .write()
                .unwrap()
                .push("mysticalagriculture:inferium".into());
            assert_eq!(m.state.loaded_crop_count(), 1);
            let mut start = ServerAboutToStartEvent { dedicated: false };
            m.server_about_to_start(&mut host, &mut start);
            assert_eq!(m.state.loaded_crop_count(), 0);
            m.state
                .loaded_crops
                .write()
                .unwrap()
                .push("mysticalagriculture:diamond".into());
            let mut stop = ServerStoppingEvent { dedicated: false };
            m.server_stopping(&mut host, &mut stop);
            assert_eq!(m.state.loaded_crop_count(), 0);
        });
    }
}
