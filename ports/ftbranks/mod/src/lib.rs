//! Horizon port of FTB Ranks (`ftbranks`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//! Clean-room Rust rewrite matching ATM10 Aeronautics `ftb-ranks-neoforge-2101.1.4`.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    HANDLER_ID, MOD_ID, NODE_NAME_FORMAT, PlayerSnapshot, RankStore, StyledSpan,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Shared mod state across server and formatting hooks.
#[derive(Default)]
struct State {
    store: RankStore,
    spawn_protection_radius: i32,
    /// Cached `ftbranks.name_format` spans keyed by lowercase username.
    name_cache_by_name: BTreeMap<String, Vec<StyledSpan>>,
    /// Cached `ftbranks.name_format` spans keyed by player UUID.
    name_cache_by_uuid: BTreeMap<u128, Vec<StyledSpan>>,
    /// Cached player statistics for live condition evaluation.
    stat_cache: BTreeMap<u128, BTreeMap<String, i64>>,
    tick_counter: u64,
    initialized: bool,
    /// Why the open world's files could not be read. Until `/ftbranks reload` reads them,
    /// nothing is saved over them.
    unread: Option<String>,
}

impl State {
    fn ensure_initialized(&mut self, host: &dyn ServerHost) {
        if !self.initialized {
            self.load(host);
        }
    }

    /// Loads the open world's ranks; the default ones apply while its files can't be read.
    fn load(&mut self, host: &dyn ServerHost) {
        self.spawn_protection_radius = game::read_spawn_protection_radius(host);
        self.store = RankStore::default();
        self.unread = game::reload_store(host, &mut self.store).err();
        if let Some(error) = &self.unread {
            eprintln!("[ftbranks] {error}; the default ranks apply and nothing is saved");
        }
        self.initialized = true;
    }

    /// Saves what changed, or says why it is not saved.
    fn save(&mut self, host: &dyn ServerHost) -> Option<String> {
        if let Some(error) = &self.unread {
            return Some(format!("Not saved: {error}. Repair it, then run /ftbranks reload."));
        }
        if self.initialized {
            game::save_store(host, &mut self.store);
        }
        None
    }

    fn update_name_cache_for(&mut self, snap: &PlayerSnapshot) {
        let fmt_val = self.store.get_permission_value(snap, NODE_NAME_FORMAT);
        let key = snap.name.to_ascii_lowercase();
        let Some(template) = fmt_val.as_str().filter(|s| !s.is_empty()) else {
            self.name_cache_by_name.remove(&key);
            self.name_cache_by_uuid.remove(&snap.uuid);
            return;
        };
        if let Ok(spans) = rules::parse_formatted_name(&template, &snap.name)
            && !spans.is_empty()
        {
            self.name_cache_by_name.insert(key, spans.clone());
            self.name_cache_by_uuid.insert(snap.uuid, spans);
        } else {
            self.name_cache_by_name.remove(&key);
            self.name_cache_by_uuid.remove(&snap.uuid);
        }
    }

    fn refresh_all_name_caches(&mut self, host: &dyn ServerHost) {
        self.name_cache_by_name.clear();
        self.name_cache_by_uuid.clear();
        for p in host.players().server_players() {
            let cached = self.stat_cache.get(&p.uuid());
            let snap = game::snapshot_online_player(
                host,
                p,
                cached,
                self.spawn_protection_radius,
                self.store.reads_stats(),
            );
            self.stat_cache.insert(p.uuid(), snap.stats.clone());
            self.update_name_cache_for(&snap);
        }
    }

    fn snapshot_uuid(&self, host: &dyn ServerHost, uuid: u128) -> PlayerSnapshot {
        if let Some(p) = host.player(uuid) {
            let cached = self.stat_cache.get(&uuid);
            return game::snapshot_online_player(
                host,
                p,
                cached,
                self.spawn_protection_radius,
                self.store.reads_stats(),
            );
        }
        let known_name = self
            .store
            .get_player(uuid)
            .map(|p| p.name.clone())
            .or_else(|| host.profile_by_uuid(uuid).map(|p| p.name))
            .unwrap_or_default();
        game::snapshot_offline_player(host, uuid, known_name)
    }
}

#[derive(Default)]
pub struct Ftbranks {
    state: Arc<Mutex<State>>,
}

impl Ftbranks {
    fn resolve_target_player(
        &self,
        host: &dyn ServerHost,
        name: &str,
    ) -> (u128, String) {
        if let Some(p) = host.players().player_by_name(name) {
            let resolved_name = p.name(host).unwrap_or_else(|| name.to_owned());
            return (p.uuid(), resolved_name);
        }
        if let Some(profile) = host.profile_by_name(name) {
            return (profile.uuid, profile.name);
        }
        if let Ok(st) = self.state.lock()
            && let Some(existing) = st.store.find_player_by_name(name)
        {
            return (existing.uuid, existing.name.clone());
        }
        (rules::offline_uuid_from_name(name), name.to_owned())
    }

    fn handle_ftbranks_command(
        &self,
        host: &mut dyn ServerHost,
        inv: &CommandInvocation,
    ) {
        let lits: Vec<&str> = inv.literals.iter().map(String::as_str).collect();
        let arg_str = |name: &str| -> Option<String> {
            match inv.argument(name)? {
                CommandArgumentValue::String(s) => Some(s.clone()),
                CommandArgumentValue::Integer(i) => Some(i.to_string()),
                CommandArgumentValue::Long(i) => Some(i.to_string()),
                CommandArgumentValue::Number(f) => Some(f.to_string()),
                CommandArgumentValue::Boolean(b) => Some(b.to_string()),
                _ => None,
            }
        };
        let arg_i32 = |name: &str| -> Option<i32> {
            match inv.argument(name)? {
                CommandArgumentValue::Integer(i) => Some(*i),
                CommandArgumentValue::Long(i) => Some(*i as i32),
                _ => None,
            }
        };

        let mut needs_refresh = false;
        let mut feedback_lines: Vec<String> = Vec::new();
        let mut error_msg: Option<String> = None;
        let mut do_readme = false;

        {
            let Ok(mut st) = self.state.lock() else {
                game::fail(host, "FTB Ranks state lock unavailable");
                return;
            };
            st.ensure_initialized(host);

            match lits.as_slice() {
                ["ftbranks", "reload"] => {
                    match game::reload_store(host, &mut st.store) {
                        Ok((_ranks, _players)) => {
                            st.unread = None;
                            st.spawn_protection_radius = game::read_spawn_protection_radius(host);
                            feedback_lines.push("Rank definitions refreshed from storage.".to_owned());
                            needs_refresh = true;
                        }
                        Err(e) => {
                            error_msg = Some(format!("Failed to reload ranks: {e}"));
                        }
                    }
                }
                ["ftbranks", "refresh_readme"] => {
                    do_readme = true;
                }
                ["ftbranks", "list_all_ranks"] => {
                    let ranks = st.store.sorted_ranks();
                    feedback_lines.push("Ranks:".to_owned());
                    for r in ranks {
                        feedback_lines.push(format!("- {} ({}, power {})", r.id, r.name, r.power));
                    }
                }
                ["ftbranks", "create"] => {
                    let Some(name) = arg_str("name") else {
                        error_msg = Some("Missing rank name".to_owned());
                        // fall through
                        drop(st);
                        game::fail(host, error_msg.unwrap());
                        return;
                    };
                    let power = arg_i32("power").unwrap_or(1);
                    match st.store.create_rank(&name, power) {
                        Ok(rank) => {
                            feedback_lines.push(format!(
                                "Created rank '{}' (name '{}', power {})",
                                rank.id, rank.name, rank.power
                            ));
                            needs_refresh = true;
                        }
                        Err(e) => error_msg = Some(e),
                    }
                }
                ["ftbranks", "delete"] => {
                    let Some(rank_id) = arg_str("rank") else {
                        error_msg = Some("Missing rank ID".to_owned());
                        drop(st);
                        game::fail(host, error_msg.unwrap());
                        return;
                    };
                    match st.store.delete_rank(&rank_id) {
                        Ok(removed) => {
                            feedback_lines.push(format!("Deleted rank '{}'", removed.id));
                            needs_refresh = true;
                        }
                        Err(e) => error_msg = Some(e),
                    }
                }
                ["ftbranks", "add"] => {
                    let (Some(player_name), Some(rank_id)) = (arg_str("player"), arg_str("rank"))
                    else {
                        drop(st);
                        game::fail(host, "Usage: /ftbranks add <player> <rank>");
                        return;
                    };
                    drop(st);
                    let (uuid, resolved_name) = self.resolve_target_player(host, &player_name);
                    let Ok(mut st) = self.state.lock() else {
                        game::fail(host, "FTB Ranks state lock unavailable");
                        return;
                    };
                    let norm_id = rules::normalize_rank_name(&rank_id);
                    let ts = game::now_secs(host);
                    match st
                        .store
                        .add_player_to_rank(uuid, &resolved_name, &rank_id, ts)
                    {
                        Ok(true) => {
                            feedback_lines
                                .push(format!("Player {resolved_name} added to rank '{norm_id}'!"));
                            needs_refresh = true;
                        }
                        Ok(false) => {
                            feedback_lines.push(format!(
                                "Player {resolved_name} already has rank '{norm_id}'."
                            ));
                        }
                        Err(e) => error_msg = Some(e),
                    }
                    if needs_refresh {
                        feedback_lines.extend(st.save(host));
                        st.refresh_all_name_caches(host);
                    }
                    drop(st);
                    if let Some(err) = error_msg {
                        game::fail(host, err);
                    } else {
                        for line in feedback_lines {
                            game::reply(host, line);
                        }
                        if needs_refresh {
                            game::refresh_all_command_trees(host);
                        }
                    }
                    return;
                }
                ["ftbranks", "remove"] => {
                    let (Some(player_name), Some(rank_id)) = (arg_str("player"), arg_str("rank"))
                    else {
                        drop(st);
                        game::fail(host, "Usage: /ftbranks remove <player> <rank>");
                        return;
                    };
                    drop(st);
                    let (uuid, resolved_name) = self.resolve_target_player(host, &player_name);
                    let Ok(mut st) = self.state.lock() else {
                        game::fail(host, "FTB Ranks state lock unavailable");
                        return;
                    };
                    let norm_id = rules::normalize_rank_name(&rank_id);
                    match st.store.remove_player_from_rank(uuid, &rank_id) {
                        Ok(true) => {
                            feedback_lines.push(format!(
                                "Player {resolved_name} removed from rank '{norm_id}'!"
                            ));
                            needs_refresh = true;
                        }
                        Ok(false) => {
                            feedback_lines.push(format!(
                                "Player {resolved_name} did not have rank '{norm_id}'."
                            ));
                        }
                        Err(e) => error_msg = Some(e),
                    }
                    if needs_refresh {
                        feedback_lines.extend(st.save(host));
                        st.refresh_all_name_caches(host);
                    }
                    drop(st);
                    if let Some(err) = error_msg {
                        game::fail(host, err);
                    } else {
                        for line in feedback_lines {
                            game::reply(host, line);
                        }
                        if needs_refresh {
                            game::refresh_all_command_trees(host);
                        }
                    }
                    return;
                }
                ["ftbranks", "list_ranks_of"] => {
                    let Some(player_name) = arg_str("player") else {
                        drop(st);
                        game::fail(host, "Usage: /ftbranks list_ranks_of <player>");
                        return;
                    };
                    drop(st);
                    let (uuid, resolved_name) = self.resolve_target_player(host, &player_name);
                    let Ok(st) = self.state.lock() else {
                        game::fail(host, "FTB Ranks state lock unavailable");
                        return;
                    };
                    let ranks = st.store.list_ranks_of(uuid);
                    feedback_lines.push(format!("Ranks added to player '{resolved_name}':"));
                    if ranks.is_empty() {
                        feedback_lines.push("- (none)".to_owned());
                    } else {
                        for r in ranks {
                            feedback_lines.push(format!("- {}", r.id));
                        }
                    }
                    drop(st);
                    for line in feedback_lines {
                        game::reply(host, line);
                    }
                    return;
                }
                ["ftbranks", "list_players_with"] => {
                    let Some(rank_id) = arg_str("rank") else {
                        error_msg = Some("Usage: /ftbranks list_players_with <rank>".to_owned());
                        drop(st);
                        game::fail(host, error_msg.unwrap());
                        return;
                    };
                    match st.store.list_players_with(&rank_id) {
                        Ok(players) => {
                            feedback_lines.push(format!("Players with rank '{rank_id}':"));
                            if players.is_empty() {
                                feedback_lines.push("- (none)".to_owned());
                            } else {
                                for p in players {
                                    feedback_lines.push(format!("- {}", p.name));
                                }
                            }
                        }
                        Err(e) => error_msg = Some(e),
                    }
                }
                ["ftbranks", "node", "add"] => {
                    let (Some(rank_id), Some(node), Some(raw_val)) =
                        (arg_str("rank"), arg_str("node"), arg_str("value"))
                    else {
                        error_msg =
                            Some("Usage: /ftbranks node add <rank> <node> <value>".to_owned());
                        drop(st);
                        game::fail(host, error_msg.unwrap());
                        return;
                    };
                    let parsed = rules::parse_permission_value(&raw_val);
                    let display = parsed.to_display_string();
                    match st.store.set_rank_permission(&rank_id, &node, parsed) {
                        Ok(()) => {
                            feedback_lines.push(format!(
                                "Permission node '{node}'='{display}' added to rank '{rank_id}'"
                            ));
                            needs_refresh = true;
                        }
                        Err(e) => error_msg = Some(e),
                    }
                }
                ["ftbranks", "node", "remove"] => {
                    let (Some(rank_id), Some(node)) = (arg_str("rank"), arg_str("node")) else {
                        error_msg = Some("Usage: /ftbranks node remove <rank> <node>".to_owned());
                        drop(st);
                        game::fail(host, error_msg.unwrap());
                        return;
                    };
                    match st.store.remove_rank_permission(&rank_id, &node) {
                        Ok(true) => {
                            feedback_lines.push(format!(
                                "Permission node '{node}' removed from rank '{rank_id}'"
                            ));
                            needs_refresh = true;
                        }
                        Ok(false) => {
                            feedback_lines.push(format!(
                                "Permission node '{node}' was not set on rank '{rank_id}'"
                            ));
                        }
                        Err(e) => error_msg = Some(e),
                    }
                }
                ["ftbranks", "node", "list"] => {
                    let Some(rank_id) = arg_str("rank") else {
                        error_msg = Some("Usage: /ftbranks node list <rank>".to_owned());
                        drop(st);
                        game::fail(host, error_msg.unwrap());
                        return;
                    };
                    match st.store.get_rank(&rank_id) {
                        Some(rank) => {
                            if rank.permissions.is_empty() {
                                feedback_lines
                                    .push(format!("No permission nodes in rank '{}'", rank.id));
                            } else {
                                feedback_lines.push(format!(
                                    "{} permission node(s) in rank '{}':",
                                    rank.permissions.len(),
                                    rank.id
                                ));
                                for (k, v) in &rank.permissions {
                                    feedback_lines.push(format!("- {k} = {}", v.to_display_string()));
                                }
                            }
                        }
                        None => error_msg = Some(format!("Unknown rank '{rank_id}'!")),
                    }
                }
                ["ftbranks", "condition"] => {
                    let (Some(rank_id), Some(raw_val)) = (arg_str("rank"), arg_str("value")) else {
                        error_msg = Some("Usage: /ftbranks condition <rank> <value>".to_owned());
                        drop(st);
                        game::fail(host, error_msg.unwrap());
                        return;
                    };
                    match rules::parse_condition(&raw_val) {
                        Ok(cond) => {
                            let desc = cond.describe();
                            match st.store.set_rank_condition(&rank_id, cond) {
                                Ok(()) => {
                                    feedback_lines.push(format!(
                                        "Condition '{desc}' added to rank '{rank_id}'"
                                    ));
                                    needs_refresh = true;
                                }
                                Err(e) => error_msg = Some(e),
                            }
                        }
                        Err(e) => error_msg = Some(format!("Invalid condition: {e}")),
                    }
                }
                ["ftbranks", "show_rank"] => {
                    let Some(rank_id) = arg_str("rank") else {
                        error_msg = Some("Usage: /ftbranks show_rank <rank>".to_owned());
                        drop(st);
                        game::fail(host, error_msg.unwrap());
                        return;
                    };
                    match st.store.get_rank(&rank_id) {
                        Some(rank) => {
                            feedback_lines.push(format!(
                                "Rank ID: {}, Rank Name: {}, Power: {}",
                                rank.id, rank.name, rank.power
                            ));
                            feedback_lines
                                .push(format!("Condition: {}", rank.condition.describe()));
                            feedback_lines.push("Permission nodes:".to_owned());
                            if rank.permissions.is_empty() {
                                feedback_lines.push("- (none)".to_owned());
                            } else {
                                for (k, v) in &rank.permissions {
                                    feedback_lines.push(format!("- {k} = {}", v.to_display_string()));
                                }
                            }
                        }
                        None => error_msg = Some(format!("Unknown rank '{rank_id}'!")),
                    }
                }
                _ => {
                    error_msg = Some(format!("Unknown ftbranks subcommand: {}", lits.join(" ")));
                }
            }

            if needs_refresh {
                feedback_lines.extend(st.save(host));
                st.refresh_all_name_caches(host);
            }
        }

        if do_readme {
            match game::write_readme(host) {
                Ok(n) => game::reply(host, format!("README file refreshed! ({n} commands)")),
                Err(e) => game::fail(host, e),
            }
            return;
        }

        if let Some(err) = error_msg {
            game::fail(host, err);
            return;
        }
        for line in feedback_lines {
            game::reply(host, line);
        }
        if needs_refresh {
            game::refresh_all_command_trees(host);
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Ftbranks {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn permission_gather_handler(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PermissionGatherHandlerEvent<'_>,
    ) {
        if !event.handlers.iter().any(|h| h == HANDLER_ID) {
            event.handlers.push(HANDLER_ID.to_owned());
        }
    }

    fn permission_handler_query(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PermissionHandlerQueryEvent<'_>,
    ) -> Option<Result<PermissionValue, PermissionError>> {
        if event.provider != MOD_ID || event.handler != HANDLER_ID {
            return None;
        }
        let Ok(mut st) = self.state.lock() else {
            return Some(Err(PermissionError::HandlerFailed));
        };
        st.ensure_initialized(host);
        let snap = st.snapshot_uuid(host, event.uuid);
        let val = st.store.get_permission_value(&snap, &event.node.name);
        if !val.is_empty() {
            return match game::perm_to_horizon(&val, event.node.value_type) {
                Some(converted) => Some(Ok(converted)),
                None => Some(Err(PermissionError::WrongType)),
            };
        }
        Some(game::evaluate_default(event.default, snap.op_level))
    }

    /// The game keeps one value of a mod for every world it opens: forget the world before.
    fn server_about_to_start(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut ServerAboutToStartEvent,
    ) {
        if let Ok(mut st) = self.state.lock() {
            *st = State::default();
        }
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        if let Ok(mut st) = self.state.lock() {
            st.load(host);
            st.refresh_all_name_caches(host);
        }
        let _ = game::write_readme(host);
    }

    fn world_saved(&self, host: &mut dyn ServerHost, _event: &mut WorldSavedEvent) {
        if let Ok(mut st) = self.state.lock() {
            st.save(host);
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        if let Ok(mut st) = self.state.lock() {
            st.save(host);
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickStart { .. }) {
            return;
        }
        let Ok(mut st) = self.state.lock() else {
            return;
        };
        st.tick_counter = st.tick_counter.wrapping_add(1);
        // Refresh cached name formats once per second so condition transitions stay live.
        if st.initialized && st.tick_counter % 20 == 0 && host.server_has_time() {
            st.refresh_all_name_caches(host);
        }
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let Ok(mut st) = self.state.lock() else {
            return;
        };
        st.ensure_initialized(host);
        st.store.ensure_player(event.player, event.name);
        let snap = st.snapshot_uuid(host, event.player);
        st.stat_cache.insert(event.player, snap.stats.clone());
        st.update_name_cache_for(&snap);
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        let Ok(mut st) = self.state.lock() else {
            return;
        };
        st.name_cache_by_name.remove(&event.name.to_ascii_lowercase());
        st.name_cache_by_uuid.remove(&event.player);
        st.stat_cache.remove(&event.player);
        st.save(host);
    }

    fn player_stat_award(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut PlayerStatAwardEvent<'_>,
    ) -> Flow {
        if let Ok(mut st) = self.state.lock() {
            let entry = st.stat_cache.entry(event.player).or_default();
            let full_key = format!("{}:{}", event.stat_type, event.stat);
            *entry.entry(full_key).or_insert(0) += i64::from(event.value);
            if event.stat_type == "minecraft:custom" {
                *entry.entry(event.stat.clone()).or_insert(0) += i64::from(event.value);
            }
        }
        Flow::Continue
    }

    fn player_name_format(
        &self,
        _context: &dyn LoopContext,
        event: &mut PlayerNameFormatEvent<'_>,
    ) {
        let key = event.username.plain().to_ascii_lowercase();
        let Ok(st) = self.state.lock() else {
            return;
        };
        if let Some(spans) = st.name_cache_by_name.get(&key) {
            *event.displayname = game::spans_to_text(spans);
        }
    }

    fn player_tab_list_name_format(
        &self,
        _context: &dyn LoopContext,
        event: &mut PlayerTabListNameFormatEvent<'_>,
    ) {
        let Ok(st) = self.state.lock() else {
            return;
        };
        if let Some(spans) = st.name_cache_by_uuid.get(&event.player) {
            *event.display_name = Some(game::spans_to_text(spans));
        }
    }

    fn server_chat(&self, host: &mut dyn ServerHost, event: &mut ServerChatEvent<'_>) -> Flow {
        let Ok(mut st) = self.state.lock() else {
            return Flow::Continue;
        };
        st.ensure_initialized(host);
        let snap = st.snapshot_uuid(host, event.player);
        let style = st.store.chat_style_for(&snap);
        game::apply_chat_style(event.message, &style);
        Flow::Continue
    }

    fn player_commands_sent(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerCommandsSentEvent<'_>,
    ) {
        let Ok(mut st) = self.state.lock() else {
            return;
        };
        st.ensure_initialized(host);
        let snap = st.snapshot_uuid(host, event.player);
        event
            .names
            .retain(|root| st.store.is_root_command_allowed(&snap, root));
    }

    fn player_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerCommandEvent<'_>,
    ) -> Flow {
        let Ok(mut st) = self.state.lock() else {
            return Flow::Continue;
        };
        st.ensure_initialized(host);
        let snap = st.snapshot_uuid(host, event.player);
        if st.store.check_command_line(&snap, event.command) == Some(false) {
            let root = event
                .command
                .trim()
                .trim_start_matches('/')
                .split_whitespace()
                .next()
                .unwrap_or(event.command);
            event.replies.push(Text::literal(format!(
                "You do not have permission to run '/{root}'"
            )));
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        let cmds = [
            "ftbranks reload",
            "ftbranks refresh_readme",
            "ftbranks list_all_ranks",
            "ftbranks create <name:word> [power:integer]",
            "ftbranks delete <rank:word>",
            "ftbranks add <player:word> <rank:word>",
            "ftbranks remove <player:word> <rank:word>",
            "ftbranks list_ranks_of <player:word>",
            "ftbranks list_players_with <rank:word>",
            "ftbranks node add <rank:word> <node:word> <value:text>",
            "ftbranks node remove <rank:word> <node:word>",
            "ftbranks node list <rank:word>",
            "ftbranks condition <rank:word> <value:text>",
            "ftbranks show_rank <rank:word>",
        ];
        for usage in cmds {
            event.commands.push(Command::op(usage, 2));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if event.command.literals.first().map(String::as_str) != Some("ftbranks") {
            return Flow::Continue;
        }
        self.handle_ftbranks_command(host, event.command);
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{Condition, PermValue, TimeUnit};
    use mod_api::testing::{self, FakeHost};

    /// Minimal LoopContext fixture for testing `player_name_format` and `player_tab_list_name_format`.
    struct TestLoopCtx;
    impl LoopContext for TestLoopCtx {
        fn side(&self) -> LoopSide {
            LoopSide::Server
        }
        fn mod_recipe_property_contains(&self, _: &str, _: ItemKey) -> bool {
            false
        }
        fn registry(&self, _: &str) -> Option<Arc<[String]>> {
            None
        }
        fn setting(&self, _: &str, _: &str) -> Option<String> {
            None
        }
        fn mods(&self) -> LoadedMods {
            use mod_api::prelude::ConfigHost;
            FakeHost::new().mods()
        }
    }

    #[test]
    fn registers_handler_and_commands_on_fake_host() {
        let mod_inst = Ftbranks::default();
        let mut host = FakeHost::new();

        let mut handlers = Vec::new();
        let mut h_event = PermissionGatherHandlerEvent {
            handlers: &mut handlers,
        };
        mod_inst.permission_gather_handler(&mut host, &mut h_event);
        assert_eq!(handlers, vec![HANDLER_ID.to_owned()]);

        let mut commands = Vec::new();
        let mut c_event = RegisterCommandsEvent {
            commands: &mut commands,
        };
        mod_inst.register_commands(&mut host, &mut c_event);
        assert_eq!(commands.len(), 14);
        assert!(commands.iter().all(|c| c.level == 2));
    }

    #[test]
    fn name_format_and_tab_list_hooks_apply_cached_spans() {
        let mod_inst = Ftbranks::default();
        let alice: u128 = 0x1111_2222_3333_4444_5555_6666_7777_8888;
        {
            let mut st = mod_inst.state.lock().unwrap();
            st.initialized = true;
            st.store.add_player_to_rank(alice, "Alice", "vip", 100).unwrap();
            let snap = PlayerSnapshot {
                uuid: alice,
                name: "Alice".to_owned(),
                ..PlayerSnapshot::default()
            };
            st.update_name_cache_for(&snap);
        }

        let ctx = TestLoopCtx;
        let username = Text::literal("Alice");
        let mut displayname = Text::literal("Alice");
        mod_inst.player_name_format(
            &ctx,
            &mut PlayerNameFormatEvent {
                username: &username,
                displayname: &mut displayname,
            },
        );
        assert_eq!(displayname.plain(), "VIP Alice");
        assert_eq!(displayname.style.color.as_deref(), Some("aqua"));

        let mut tab_name = None;
        mod_inst.player_tab_list_name_format(
            &ctx,
            &mut PlayerTabListNameFormatEvent {
                player: alice,
                name: "Alice",
                display_name: &mut tab_name,
            },
        );
        let tab = tab_name.expect("tab list name should be formatted");
        assert_eq!(tab.plain(), "VIP Alice");
        assert_eq!(tab.style.color.as_deref(), Some("aqua"));
    }

    #[test]
    fn permission_provider_filter_and_stat_award_tracking() {
        let mod_inst = Ftbranks::default();
        let mut host = FakeHost::new();
        let alice: u128 = 0x1111_2222_3333_4444_5555_6666_7777_8888;
        let node_fly = PermissionNode::new("test.fly", PermissionValueType::Boolean);

        // Queries for another provider return None cleanly without touching world host APIs.
        let ans = mod_inst.permission_handler_query(
            &mut host,
            &mut PermissionHandlerQueryEvent {
                handler: HANDLER_ID,
                provider: "someone_else",
                node: &node_fly,
                default: &NodeDefault::Nobody,
                online: false,
                uuid: alice,
                contexts: &[],
            },
        );
        assert_eq!(ans, None);

        // Stat award hook accumulates custom & namespaced stat counters.
        let mut st_type = "minecraft:custom".to_owned();
        let mut st_id = "minecraft:jump".to_owned();
        let flow = mod_inst.player_stat_award(
            &mut host,
            &mut PlayerStatAwardEvent {
                player: alice,
                name: "Alice",
                stat_type: &mut st_type,
                stat: &mut st_id,
                value: 7,
                cancelled: false,
            },
        );
        assert_eq!(flow, Flow::Continue);
        let st = mod_inst.state.lock().unwrap();
        assert_eq!(
            st.stat_cache
                .get(&alice)
                .and_then(|m| m.get("minecraft:jump")),
            Some(&7)
        );
    }

    #[test]
    fn game_helpers_convert_permissions_defaults_and_styles() {
        let mut text = Text::literal("hello");
        let style = rules::ChatStyle {
            color: Some("gold".to_owned()),
            bold: Some(true),
            italic: Some(false),
            ..rules::ChatStyle::default()
        };
        assert!(game::apply_chat_style(&mut text, &style));
        assert_eq!(text.style.color.as_deref(), Some("gold"));
        assert_eq!(text.style.bold, Some(true));
        assert_eq!(text.style.italic, Some(false));

        assert_eq!(
            game::perm_to_horizon(&PermValue::Bool(true), PermissionValueType::Boolean),
            Some(PermissionValue::Boolean(true))
        );
        assert_eq!(
            game::perm_to_horizon(&PermValue::Int(42), PermissionValueType::Integer),
            Some(PermissionValue::Integer(42))
        );
        assert_eq!(
            game::perm_to_horizon(&PermValue::Str("hi".into()), PermissionValueType::String),
            Some(PermissionValue::String("hi".into()))
        );
        assert_eq!(
            game::evaluate_default(&NodeDefault::Level(PermissionLevel::Gamemasters), 1),
            Ok(PermissionValue::Boolean(false))
        );
        assert_eq!(
            game::evaluate_default(&NodeDefault::Level(PermissionLevel::Gamemasters), 2),
            Ok(PermissionValue::Boolean(true))
        );
        assert_eq!(
            game::evaluate_default(&NodeDefault::Nobody, 4),
            Ok(PermissionValue::Boolean(false))
        );
    }

    #[test]
    fn end_to_end_rank_store_lifecycle_and_conditions() {
        let mut store = RankStore::default();
        let rank = store.create_rank("MVP+", 200).unwrap();
        assert_eq!(rank.id, "mvp_plus");
        store
            .set_rank_condition(
                "mvp_plus",
                Condition::Playtime {
                    time: 10,
                    unit: TimeUnit::Minutes,
                },
            )
            .unwrap();
        store
            .set_rank_permission("mvp_plus", "command.fly", PermValue::Bool(true))
            .unwrap();

        let mut snap = PlayerSnapshot {
            uuid: 0xabcd,
            name: "Steve".to_owned(),
            ..PlayerSnapshot::default()
        };
        assert_eq!(store.check_command_line(&snap, "fly"), None);
        snap.playtime_ticks = 12_000;
        assert_eq!(store.check_command_line(&snap, "fly"), Some(true));
        store.delete_rank("mvp_plus").unwrap();
        assert!(store.get_rank("mvp_plus").is_none());
    }

    #[test]
    fn registers_cleanly_with_mods_harness() {
        let entries = vec![ModEntry::new("ftbranks", Box::new(Ftbranks::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(MOD_ID));
        });
    }

    #[test]
    fn run_mod_command_ignores_other_namespaces() {
        let mod_inst = Ftbranks::default();
        let mut host = FakeHost::new();
        let cmd = CommandInvocation::new(
            vec!["other".to_owned(), "sub".to_owned()],
            Vec::new(),
            DimensionKey::OVERWORLD,
            [0.0; 3],
        );
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let flow = mod_inst.run_mod_command(
            &mut host,
            &mut RunModCommandEvent {
                source: &source,
                command: &cmd,
                cancelled: false,
            },
        );
        assert_eq!(flow, Flow::Continue);
    }

    #[test]
    fn spans_to_text_preserves_hex_color_with_bold_and_escapes() {
        let spans = rules::parse_formatted_name(r"&l&#12ab34[VIP] \& \{name\} {name}&r", "Bob")
            .unwrap();
        let text = game::spans_to_text(&spans);
        assert_eq!(text.plain(), "[VIP] & {name} Bob");
        assert_eq!(text.style.color.as_deref(), Some("#12ab34"));
        assert_eq!(text.style.bold, Some(true));
    }

    #[test]
    fn perm_to_horizon_supports_text_and_rejects_mismatched_types() {
        let text_val = game::perm_to_horizon(
            &PermValue::Str("&6Hello".to_owned()),
            PermissionValueType::Text,
        );
        match text_val {
            Some(PermissionValue::Text(t)) => {
                assert_eq!(t.plain(), "Hello");
                assert_eq!(t.style.color.as_deref(), Some("gold"));
            }
            other => panic!("expected Text permission value, got {other:?}"),
        }
        assert_eq!(
            game::perm_to_horizon(&PermValue::Str("nope".into()), PermissionValueType::Integer),
            None
        );
        assert_eq!(
            game::perm_to_horizon(&PermValue::Str("maybe".into()), PermissionValueType::Boolean),
            None
        );
        assert_eq!(
            game::evaluate_default(&NodeDefault::Value(PermissionValue::Integer(7)), 0),
            Ok(PermissionValue::Integer(7))
        );
    }

    #[test]
    fn name_cache_clears_when_format_node_is_removed() {
        let mod_inst = Ftbranks::default();
        let alice: u128 = 0xaaaa_bbbb_cccc_dddd_0000_1111_2222_3333;
        let snap = PlayerSnapshot {
            uuid: alice,
            name: "Alice".to_owned(),
            ..PlayerSnapshot::default()
        };
        let mut st = mod_inst.state.lock().unwrap();
        st.initialized = true;
        st.store
            .add_player_to_rank(alice, "Alice", "vip", 10)
            .unwrap();
        st.update_name_cache_for(&snap);
        assert!(st.name_cache_by_uuid.contains_key(&alice));
        assert!(st.name_cache_by_name.contains_key("alice"));

        st.store.remove_player_from_rank(alice, "vip").unwrap();
        st.update_name_cache_for(&snap);
        assert!(!st.name_cache_by_uuid.contains_key(&alice));
        assert!(!st.name_cache_by_name.contains_key("alice"));
    }

    #[test]
    fn reserved_fields_and_wildcard_migration_work_through_store() {
        let mut store = RankStore::default();
        assert!(
            store
                .set_rank_permission("vip", "condition", PermValue::Str("op".into()))
                .is_err()
        );
        assert!(
            store
                .set_rank_permission("vip", "name", PermValue::Str("Fake".into()))
                .is_err()
        );
        assert!(
            store
                .set_rank_permission("vip", "power", PermValue::Int(999))
                .is_err()
        );
        store
            .set_rank_permission("vip", "command.fly.*", PermValue::Bool(true))
            .unwrap();
        assert_eq!(
            store.get_rank("vip").unwrap().get_permission("command.fly"),
            &PermValue::Bool(true)
        );
    }
}
