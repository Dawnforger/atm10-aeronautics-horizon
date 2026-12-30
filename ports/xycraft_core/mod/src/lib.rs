//! Horizon port of XyCraft Core (`xycraft_core`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic/`).
//! Horizon host glue (commands, ticks, player events, block-change tracking) lives here.

pub mod rules;
mod game;

use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Server command usages registered with Horizon's command dispatcher.
///
/// Mirrors upstream `StageCommand` and `SystemCommand`, plus clean-room
/// inspection/config commands for colors, energy paradigm, and runtime info.
pub const COMMANDS: &[&str] = &[
    "xycraft info",
    "xycraft stage unlock all <targets:players>",
    "xycraft stage lock all <targets:players>",
    "xycraft stage unlock <stage:id> <targets:players>",
    "xycraft stage lock <stage:id> <targets:players>",
    "xycraft stage list <target:player>",
    "xycraft systems <system:id> enabled",
    "xycraft systems <system:id> enabled <enabled:boolean>",
    "xycraft systems <system:id> frequency",
    "xycraft systems <system:id> frequency <frequency:integer>",
    "xycraft color get <target:player>",
    "xycraft color set <target:player> <color:string>",
    "xycraft config paradigm",
    "xycraft config paradigm <paradigm:word>",
];

/// Read an `<name:id>` argument, accepting both `CommandArgumentValue::Id` and
/// `CommandArgumentValue::String`. Bare names (parsed by the dispatcher into the
/// default `minecraft` namespace) are re-homed to `xycraft_core`.
pub fn id_argument(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name) {
        Some(CommandArgumentValue::Id(ident)) => {
            if ident.namespace() == "minecraft" {
                Some(format!("{}:{}", rules::MOD_ID, ident.path()))
            } else {
                Some(ident.to_string())
            }
        }
        Some(CommandArgumentValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Mutable runtime state owned by `xycraft_core`.
#[derive(Clone, Debug, Default)]
pub struct CoreState {
    pub stages: rules::PlayerStages,
    pub systems: rules::SystemRegistry,
    pub favored_colors: BTreeMap<u128, u32>,
    pub hydration_volumes: rules::VolumeRegistry,
    pub rain_shield_volumes: rules::VolumeRegistry,
    pub server_config: rules::CoreServerConfig,
    pub client_config: rules::CoreClientConfig,
    pub server_tick: u64,
    pub block_changes: u64,
    pub commands_run: u64,
    pub last_system_drain_count: usize,
}

impl CoreState {
    pub fn favored_color(&self, player: u128) -> u32 {
        self.favored_colors
            .get(&player)
            .copied()
            .unwrap_or_else(|| rules::XyCraftColor::Blue.argb())
    }

    pub fn set_favored_color(&mut self, player: u128, color: u32) {
        self.favored_colors.insert(player, color);
    }

    pub fn on_player_login(&mut self, player: u128) {
        self.favored_colors
            .entry(player)
            .or_insert_with(|| rules::XyCraftColor::Blue.argb());
    }

    pub fn on_block_changed(&mut self, pos: [i32; 3]) {
        self.block_changes += 1;
        if let Some(cleanup) = self.systems.get_mut(rules::SYSTEM_CLEANUP) {
            if cleanup.enabled {
                cleanup.queue.add(pos);
            }
        }
    }

    pub fn on_server_tick_end(&mut self) -> Vec<(String, Vec<[i32; 3]>)> {
        self.server_tick += 1;
        let drained = self.systems.tick_due(self.server_tick);
        self.last_system_drain_count = drained.iter().map(|(_, p)| p.len()).sum();
        drained
    }

    pub fn format_info(&self) -> String {
        let sys_list = self
            .systems
            .ids()
            .into_iter()
            .filter_map(|id| {
                let s = self.systems.get(id)?;
                Some(format!(
                    "{}({}, {})",
                    s.id,
                    if s.enabled { "enabled" } else { "disabled" },
                    rules::format_frequency(s.frequency_ticks)
                ))
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "[xycraft_core] paradigm={} unit={} ticks={} block_changes={} volumes(h={},r={}) systems=[{}]",
            self.server_config.energy_paradigm.name(),
            self.client_config.fluid_unit.name(),
            self.server_tick,
            self.block_changes,
            self.hydration_volumes.len(),
            self.rain_shield_volumes.len(),
            sys_list,
        )
    }
}

/// Shared handle held by `XycraftCore` across hooks.
#[derive(Default)]
pub struct XycraftCore {
    pub state: Arc<Mutex<CoreState>>,
}

impl XycraftCore {
    fn lock_state(&self) -> std::sync::MutexGuard<'_, CoreState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Execute a parsed `/xycraft ...` invocation, returning `Some(feedback)` when handled.
    pub fn dispatch_command(&self, command: &CommandInvocation) -> Option<String> {
        let lits: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if lits.first().copied() != Some("xycraft") {
            return None;
        }
        let mut st = self.lock_state();
        st.commands_run += 1;

        match lits.as_slice() {
            ["xycraft", "info"] => Some(st.format_info()),

            ["xycraft", "stage", "unlock", "all"] => {
                let Some(CommandArgumentValue::Players(targets)) = command.argument("targets")
                else {
                    return Some("[xycraft_core] Missing target players.".into());
                };
                let mut total = 0usize;
                for p in targets {
                    total += st.stages.unlock_all(p.uuid());
                }
                Some(format!(
                    "[xycraft_core] Unlocked all stages for {} player(s) ({} newly unlocked).",
                    targets.len(),
                    total
                ))
            }

            ["xycraft", "stage", "lock", "all"] => {
                let Some(CommandArgumentValue::Players(targets)) = command.argument("targets")
                else {
                    return Some("[xycraft_core] Missing target players.".into());
                };
                let mut total = 0usize;
                for p in targets {
                    total += st.stages.lock_all(p.uuid());
                }
                Some(format!(
                    "[xycraft_core] Locked all stages for {} player(s) ({} removed).",
                    targets.len(),
                    total
                ))
            }

            ["xycraft", "stage", "unlock"] => {
                let (Some(stage), Some(CommandArgumentValue::Players(targets))) =
                    (id_argument(command, "stage"), command.argument("targets"))
                else {
                    return Some("[xycraft_core] Missing stage id or targets.".into());
                };
                if !rules::is_valid_id(&stage) {
                    return Some(format!("[xycraft_core] Invalid stage id: {stage}"));
                }
                let canonical = rules::canonicalize_id(rules::MOD_ID, &stage);
                let mut changed = 0usize;
                for p in targets {
                    if st.stages.unlock(p.uuid(), &canonical) {
                        changed += 1;
                    }
                }
                Some(format!(
                    "[xycraft_core] Unlocked stage {canonical} for {changed}/{} player(s).",
                    targets.len()
                ))
            }

            ["xycraft", "stage", "lock"] => {
                let (Some(stage), Some(CommandArgumentValue::Players(targets))) =
                    (id_argument(command, "stage"), command.argument("targets"))
                else {
                    return Some("[xycraft_core] Missing stage id or targets.".into());
                };
                if !rules::is_valid_id(&stage) {
                    return Some(format!("[xycraft_core] Invalid stage id: {stage}"));
                }
                let canonical = rules::canonicalize_id(rules::MOD_ID, &stage);
                let mut changed = 0usize;
                for p in targets {
                    if st.stages.lock(p.uuid(), &canonical) {
                        changed += 1;
                    }
                }
                Some(format!(
                    "[xycraft_core] Locked stage {canonical} for {changed}/{} player(s).",
                    targets.len()
                ))
            }

            ["xycraft", "stage", "list"] => {
                let Some(CommandArgumentValue::Player(target)) = command.argument("target") else {
                    return Some("[xycraft_core] Missing target player.".into());
                };
                let list = st.stages.list(target.uuid());
                if list.is_empty() {
                    Some("[xycraft_core] Stages: (none)".into())
                } else {
                    Some(format!("[xycraft_core] Stages: {}", list.join(", ")))
                }
            }

            ["xycraft", "systems", "enabled"] => {
                let Some(system) = id_argument(command, "system") else {
                    return Some("[xycraft_core] Missing system id.".into());
                };
                let canonical = rules::canonicalize_id(rules::MOD_ID, &system);
                if let Some(CommandArgumentValue::Boolean(enabled)) = command.argument("enabled") {
                    match st.systems.set_enabled(&canonical, *enabled) {
                        Some(state) => Some(format!(
                            "[xycraft_core] System {canonical} is now {}.",
                            if state { "enabled" } else { "disabled" }
                        )),
                        None => Some(format!("[xycraft_core] Unknown system: {canonical}")),
                    }
                } else {
                    match st.systems.get(&canonical) {
                        Some(sys) => Some(format!(
                            "[xycraft_core] System {canonical} is {}.",
                            if sys.enabled { "enabled" } else { "disabled" }
                        )),
                        None => Some(format!("[xycraft_core] Unknown system: {canonical}")),
                    }
                }
            }

            ["xycraft", "systems", "frequency"] => {
                let Some(system) = id_argument(command, "system") else {
                    return Some("[xycraft_core] Missing system id.".into());
                };
                let canonical = rules::canonicalize_id(rules::MOD_ID, &system);
                if let Some(CommandArgumentValue::Integer(freq)) = command.argument("frequency") {
                    if *freq <= 0 {
                        return Some("[xycraft_core] Frequency must be >= 1 tick.".into());
                    }
                    match st.systems.set_frequency(&canonical, *freq as u32) {
                        Some(ticks) => Some(format!(
                            "[xycraft_core] System {canonical} frequency set to {}.",
                            rules::format_frequency(ticks)
                        )),
                        None => Some(format!("[xycraft_core] Unknown system: {canonical}")),
                    }
                } else {
                    match st.systems.get(&canonical) {
                        Some(sys) => Some(format!(
                            "[xycraft_core] System {canonical} frequency is {}.",
                            rules::format_frequency(sys.frequency_ticks)
                        )),
                        None => Some(format!("[xycraft_core] Unknown system: {canonical}")),
                    }
                }
            }

            ["xycraft", "color", "get"] => {
                let Some(CommandArgumentValue::Player(target)) = command.argument("target") else {
                    return Some("[xycraft_core] Missing target player.".into());
                };
                let argb = st.favored_color(target.uuid());
                Some(format!(
                    "[xycraft_core] Favored color: {}",
                    rules::format_color(argb)
                ))
            }

            ["xycraft", "color", "set"] => {
                let (Some(CommandArgumentValue::Player(target)), Some(CommandArgumentValue::String(raw))) =
                    (command.argument("target"), command.argument("color"))
                else {
                    return Some("[xycraft_core] Missing target player or color.".into());
                };
                let Some(argb) = rules::parse_color(raw) else {
                    return Some(format!(
                        "[xycraft_core] Unknown color '{raw}'. Use blue/green/red/dark/light/creative/input/output or #RRGGBB."
                    ));
                };
                st.set_favored_color(target.uuid(), argb);
                Some(format!(
                    "[xycraft_core] Favored color set to {}.",
                    rules::format_color(argb)
                ))
            }

            ["xycraft", "config", "paradigm"] => {
                if let Some(CommandArgumentValue::String(raw)) = command.argument("paradigm") {
                    let Some(paradigm) = rules::EnergyParadigm::parse(raw) else {
                        return Some(format!(
                            "[xycraft_core] Unknown energy paradigm '{raw}'. Expected Xynergy or Neo."
                        ));
                    };
                    st.server_config.energy_paradigm = paradigm;
                    Some(format!(
                        "[xycraft_core] Energy paradigm set to {}.",
                        paradigm.name()
                    ))
                } else {
                    Some(format!(
                        "[xycraft_core] Energy paradigm is {}.",
                        st.server_config.energy_paradigm.name()
                    ))
                }
            }

            _ => None,
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for XycraftCore {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match self.dispatch_command(event.command) {
            None => Flow::Continue,
            Some(line) => {
                game::feedback(host, line);
                Flow::Cancel
            }
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            let mut st = self.lock_state();
            let _ = st.on_server_tick_end();
        }
    }

    fn player_logged_in(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let mut st = self.lock_state();
        st.on_player_login(event.player);
    }

    fn block_changed_by(&self, _host: &dyn LevelHost, event: &mut BlockChangedByEvent<'_>) {
        let mut st = self.lock_state();
        st.on_block_changed([event.pos.x, event.pos.y, event.pos.z]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("xycraft_core", Box::new(XycraftCore::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert!(rules::is_valid_id(rules::ITEM_ERRORED));
            assert!(rules::is_valid_id(rules::FLUID_ERRORED));
        });
    }

    #[test]
    fn all_command_usages_use_valid_typed_tokens() {
        for usage in COMMANDS {
            let cmd = Command::new(usage);
            assert!(
                cmd.usage.starts_with("xycraft "),
                "unexpected command root: {}",
                cmd.usage
            );
            // No bare <name> or <name:int> tokens
            assert!(!usage.contains(":int>"), "use :integer in {usage}");
            assert!(!usage.contains(":bool>"), "use :boolean in {usage}");
        }
    }

    fn mk_cmd(literals: &[&str], arguments: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            arguments,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn info_and_systems_commands_dispatch_properly() {
        let core = XycraftCore::default();

        let info_cmd = mk_cmd(&["xycraft", "info"], vec![]);
        let info_out = core.dispatch_command(&info_cmd).expect("handled");
        assert!(info_out.contains("paradigm=Xynergy"));
        assert!(info_out.contains("xycraft_core:janitor(enabled, 1s)"));

        let disable_cmd = mk_cmd(
            &["xycraft", "systems", "enabled"],
            vec![
                CommandArgument::new(
                    "system".into(),
                    CommandArgumentValue::String("xycraft_core:janitor".into()),
                ),
                CommandArgument::new("enabled".into(), CommandArgumentValue::Boolean(false)),
            ],
        );
        let out = core.dispatch_command(&disable_cmd).expect("handled");
        assert!(out.contains("disabled"));

        let freq_cmd = mk_cmd(
            &["xycraft", "systems", "frequency"],
            vec![
                CommandArgument::new(
                    "system".into(),
                    CommandArgumentValue::String("xycraft_core:janitor".into()),
                ),
                CommandArgument::new("frequency".into(), CommandArgumentValue::Integer(5)),
            ],
        );
        let out = core.dispatch_command(&freq_cmd).expect("handled");
        assert!(out.contains("5t"));

        let foreign_cmd = mk_cmd(&["other", "cmd"], vec![]);
        assert!(core.dispatch_command(&foreign_cmd).is_none());
    }

    #[test]
    fn server_tick_drains_cleanup_queue_on_interval() {
        let core = XycraftCore::default();
        {
            let mut st = core.lock_state();
            st.on_block_changed([10, 64, -5]);
            st.on_block_changed([11, 64, -5]);
            assert_eq!(st.block_changes, 2);
            assert_eq!(
                st.systems.get(rules::SYSTEM_CLEANUP).unwrap().queue.len(),
                2
            );
            for _ in 0..19 {
                assert!(st.on_server_tick_end().is_empty());
            }
            let ran = st.on_server_tick_end();
            assert_eq!(ran.len(), 2);
            assert_eq!(st.last_system_drain_count, 2);
            assert!(st.systems.get(rules::SYSTEM_CLEANUP).unwrap().queue.is_empty());
        }
    }

    #[test]
    fn config_paradigm_command_updates_state() {
        let core = XycraftCore::default();
        let set_cmd = mk_cmd(
            &["xycraft", "config", "paradigm"],
            vec![CommandArgument::new(
                "paradigm".into(),
                CommandArgumentValue::String("Neo".into()),
            )],
        );
        let out = core.dispatch_command(&set_cmd).expect("handled");
        assert!(out.contains("Neo"));

        let get_cmd = mk_cmd(&["xycraft", "config", "paradigm"], vec![]);
        let out = core.dispatch_command(&get_cmd).expect("handled");
        assert!(out.contains("Neo"));
    }

    #[test]
    fn id_argument_accepts_id_and_string_variants() {
        let by_string = mk_cmd(
            &["xycraft", "systems", "enabled"],
            vec![CommandArgument::new(
                "system".into(),
                CommandArgumentValue::String("xycraft_core:janitor".into()),
            )],
        );
        assert_eq!(
            id_argument(&by_string, "system").as_deref(),
            Some("xycraft_core:janitor")
        );
        let by_id = mk_cmd(
            &["xycraft", "systems", "enabled"],
            vec![CommandArgument::new(
                "system".into(),
                CommandArgumentValue::Id(Identifier::parse("xycraft_core:janitor").unwrap()),
            )],
        );
        assert_eq!(
            id_argument(&by_id, "system").as_deref(),
            Some("xycraft_core:janitor")
        );
        // Bare names parse into the `minecraft` namespace and are re-homed to this mod.
        let bare = mk_cmd(
            &["xycraft", "systems", "enabled"],
            vec![CommandArgument::new(
                "system".into(),
                CommandArgumentValue::Id(Identifier::parse("janitor").unwrap()),
            )],
        );
        assert_eq!(
            id_argument(&bare, "system").as_deref(),
            Some("xycraft_core:janitor")
        );
        assert!(id_argument(&bare, "missing").is_none());
    }

    #[test]
    fn systems_commands_accept_id_variant_and_report_unknown() {
        let core = XycraftCore::default();
        let q = mk_cmd(
            &["xycraft", "systems", "enabled"],
            vec![CommandArgument::new(
                "system".into(),
                CommandArgumentValue::Id(Identifier::parse("xycraft_core:cleanup_capability").unwrap()),
            )],
        );
        let out = core.dispatch_command(&q).expect("handled");
        assert!(out.contains("xycraft_core:cleanup_capability is enabled"), "{out}");

        let bogus = mk_cmd(
            &["xycraft", "systems", "frequency"],
            vec![CommandArgument::new(
                "system".into(),
                CommandArgumentValue::Id(Identifier::parse("xycraft_core:bogus").unwrap()),
            )],
        );
        let out = core.dispatch_command(&bogus).expect("handled");
        assert!(out.contains("Unknown system: xycraft_core:bogus"), "{out}");

        let bad_freq = mk_cmd(
            &["xycraft", "systems", "frequency"],
            vec![
                CommandArgument::new(
                    "system".into(),
                    CommandArgumentValue::Id(Identifier::parse("xycraft_core:janitor").unwrap()),
                ),
                CommandArgument::new("frequency".into(), CommandArgumentValue::Integer(0)),
            ],
        );
        let out = core.dispatch_command(&bad_freq).expect("handled");
        assert!(out.contains(">= 1 tick"), "{out}");
    }

    #[test]
    fn config_rejects_unknown_paradigm_and_missing_args_are_reported() {
        let core = XycraftCore::default();
        let bad = mk_cmd(
            &["xycraft", "config", "paradigm"],
            vec![CommandArgument::new(
                "paradigm".into(),
                CommandArgumentValue::String("Fusion".into()),
            )],
        );
        let out = core.dispatch_command(&bad).expect("handled");
        assert!(out.contains("Unknown energy paradigm"), "{out}");
        let missing = mk_cmd(&["xycraft", "stage", "unlock"], vec![]);
        let out = core.dispatch_command(&missing).expect("handled");
        assert!(out.contains("Missing stage id"), "{out}");
        let missing_sys = mk_cmd(&["xycraft", "systems", "enabled"], vec![]);
        assert!(core
            .dispatch_command(&missing_sys)
            .expect("handled")
            .contains("Missing system id"));
    }

    #[test]
    fn favored_color_defaults_blue_and_persists() {
        let mut st = CoreState::default();
        let p = 0xABCDu128;
        assert_eq!(st.favored_color(p), rules::XyCraftColor::Blue.argb());
        st.set_favored_color(p, 0xFFFF00FF);
        st.on_player_login(p);
        assert_eq!(st.favored_color(p), 0xFFFF00FF);
        assert!(st.format_info().contains("block_changes=0"));
    }

    #[test]
    fn disabled_cleanup_system_does_not_queue_block_changes() {
        let mut st = CoreState::default();
        st.systems.set_enabled(rules::SYSTEM_CLEANUP, false);
        st.on_block_changed([1, 100, 1]);
        assert_eq!(st.block_changes, 1);
        assert!(st.systems.get(rules::SYSTEM_CLEANUP).unwrap().queue.is_empty());
    }

    #[test]
    fn command_usages_are_unique_and_placeholders_typed() {
        let mut seen = std::collections::BTreeSet::new();
        for usage in COMMANDS {
            assert!(seen.insert(*usage), "duplicate usage {usage}");
            for tok in usage.split_whitespace() {
                if tok.starts_with('<') {
                    assert!(tok.ends_with('>') && tok.contains(':'), "untyped {tok} in {usage}");
                }
            }
        }
        assert!(COMMANDS.iter().any(|u| u.contains("<system:id>")));
        assert!(COMMANDS.iter().any(|u| u.contains("<stage:id>")));
    }
}
