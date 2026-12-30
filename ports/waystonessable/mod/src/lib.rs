//! Horizon port of WaystonesSable (`waystonessable`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue lives here and in `game.rs`.
//!
//! Note on API gaps in Horizon 0342a42:
//! - Upstream Waystones (`waystones`) and Sable (`sable`) native mod services, Balm events,
//!   and Mixin bytecode hooks are not yet available in Horizon 0342a42.
//! - This port ships the full pure-Rust domain layer, both custom `play_to_client` payload
//!   channels (`waystonessable:sable_teleport` and `waystonessable:sublevel_guard`), persistent
//!   world-scoped snapshot storage, teleport guard tracking, and `/waystonessable` commands.

pub mod rules;
mod game;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use mod_api::*;

use crate::rules::{
    ClientTeleportGuard, PlotGrid, SableTeleportPayloadData, SableWaystoneGroup,
    SubLevelGuardPayloadData, Vec3d, WaystonePositionSnapshotStore, DEFAULT_GUARD_DURATION_MS,
    INVALID_PLOT_COORDINATE,
};

/// Shared runtime state across hooks and payload handlers.
pub struct State {
    pub snapshots: Mutex<WaystonePositionSnapshotStore>,
    pub client_guard: Mutex<ClientTeleportGuard>,
    pub server_guards: Mutex<BTreeMap<u128, ClientTeleportGuard>>,
    pub last_teleport_sync: Mutex<Option<SableTeleportPayloadData>>,
    pub last_guard_plot_coord: Mutex<Option<i64>>,
    pub plot_grid: Mutex<PlotGrid>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            snapshots: Mutex::new(WaystonePositionSnapshotStore::new()),
            client_guard: Mutex::new(ClientTeleportGuard::new()),
            server_guards: Mutex::new(BTreeMap::new()),
            last_teleport_sync: Mutex::new(None),
            last_guard_plot_coord: Mutex::new(None),
            // Default Sable-like plot grid origin matching standard positive-far plot region
            // until a Sable mod publishes its live container geometry.
            plot_grid: Mutex::new(PlotGrid::new(0, 0, 4, 0, 0)),
        }
    }
}

impl State {
    /// Decode and apply a `waystonessable:sable_teleport` payload.
    pub fn apply_sable_teleport(&self, bytes: &[u8]) -> Result<SableTeleportPayloadData, PayloadHandleError> {
        let Some(payload) = SableTeleportPayloadData::decode(bytes) else {
            return Err(PayloadHandleError::Failed(
                "invalid waystonessable:sable_teleport payload".into(),
            ));
        };
        if let Ok(mut last) = self.last_teleport_sync.lock() {
            *last = Some(payload);
        }
        Ok(payload)
    }

    /// Decode and apply a `waystonessable:sublevel_guard` payload (default 5000 ms window).
    pub fn apply_sublevel_guard(
        &self,
        bytes: &[u8],
        now_ms: u64,
    ) -> Result<SubLevelGuardPayloadData, PayloadHandleError> {
        let Some(payload) = SubLevelGuardPayloadData::decode(bytes) else {
            return Err(PayloadHandleError::Failed(
                "invalid waystonessable:sublevel_guard payload".into(),
            ));
        };
        if let Ok(mut guard) = self.client_guard.lock() {
            guard.protect_default(now_ms);
        }
        if let Ok(mut coord) = self.last_guard_plot_coord.lock() {
            *coord = Some(payload.protected_plot_coordinate);
        }
        Ok(payload)
    }
}

/// Client handler for `waystonessable:sable_teleport` (`SableTeleportPayload`).
struct SableTeleportHandler(Arc<State>);

impl IPayloadHandler for SableTeleportHandler {
    fn handle(
        &self,
        bytes: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        self.0.apply_sable_teleport(&bytes.0).map(|_| ())
    }
}

/// Client handler for `waystonessable:sublevel_guard` (`SubLevelGuardPayload`).
struct SubLevelGuardHandler(Arc<State>);

impl IPayloadHandler for SubLevelGuardHandler {
    fn handle(
        &self,
        bytes: PayloadBytes,
        _context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        self.0.apply_sublevel_guard(&bytes.0, game::now_ms()).map(|_| ())
    }
}

/// All `/waystonessable` command usages (level 0 vs op level 2).
fn command_specs() -> Vec<Command> {
    vec![
        Command::new("waystonessable status"),
        Command::op("waystonessable guard [seconds:integer]", 2),
        Command::new("waystonessable snapshot list"),
        Command::new("waystonessable snapshot get <key:word>"),
        Command::op(
            "waystonessable snapshot set <key:word> <x:number> <y:number> <z:number>",
            2,
        ),
        Command::op("waystonessable snapshot remove <key:word>", 2),
        Command::op("waystonessable snapshot clear", 2),
        Command::op("waystonessable activateall <targets:players>", 2),
        Command::new("waystonessable project <x:number> <y:number> <z:number>"),
    ]
}

fn get_str_arg(cmd: &CommandInvocation, name: &str) -> Option<String> {
    cmd.arguments.iter().find_map(|a| {
        if a.name == name {
            match &a.value {
                CommandArgumentValue::String(s) => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn get_int_arg(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find_map(|a| {
        if a.name == name {
            match &a.value {
                CommandArgumentValue::Integer(v) => Some(*v),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn get_num_arg(cmd: &CommandInvocation, name: &str) -> Option<f64> {
    cmd.arguments.iter().find_map(|a| {
        if a.name == name {
            match &a.value {
                CommandArgumentValue::Number(v) => Some(*v),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn get_players_arg(cmd: &CommandInvocation, name: &str) -> Option<Vec<PlayerRef>> {
    cmd.arguments.iter().find_map(|a| {
        if a.name == name {
            match &a.value {
                CommandArgumentValue::Players(ps) => Some(ps.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn execute_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["waystonessable", "status"] => {
            let group = SableWaystoneGroup::default_group();
            let snap_count = state.snapshots.lock().map(|s| s.len()).unwrap_or(0);
            let now = game::now_ms();
            let active_guards = state
                .server_guards
                .lock()
                .map(|mut map| {
                    map.retain(|_, g| g.should_ignore_stop(now));
                    map.len()
                })
                .unwrap_or(0);
            Some(format!(
                "[waystonessable] group={} snapshots={} active_guards={} guard_default_ms={} bridge=standalone (awaiting native waystones/sable APIs)",
                group.identifier, snap_count, active_guards, DEFAULT_GUARD_DURATION_MS
            ))
        }
        ["waystonessable", "guard"] => {
            let secs = get_int_arg(cmd, "seconds").unwrap_or(5).clamp(1, 300) as u64;
            let duration_ms = secs * 1_000;
            let now = game::now_ms();
            if let CommandSource::Player { player, .. } = source {
                game::arm_player_guard(
                    &state.server_guards,
                    host,
                    player.uuid(),
                    INVALID_PLOT_COORDINATE,
                    duration_ms,
                );
                Some(format!(
                    "[waystonessable] Armed teleport guard for {}s ({}ms)",
                    secs, duration_ms
                ))
            } else {
                if let Ok(mut guard) = state.client_guard.lock() {
                    guard.protect(now, duration_ms);
                }
                Some(format!(
                    "[waystonessable] Armed teleport guard for {}s ({}ms)",
                    secs, duration_ms
                ))
            }
        }
        ["waystonessable", "snapshot", "list"] => {
            let Ok(store) = state.snapshots.lock() else {
                return Some("[waystonessable] snapshot store unavailable".into());
            };
            if store.is_empty() {
                return Some("[waystonessable] snapshots: 0 entries".into());
            }
            let preview: Vec<String> = store
                .iter()
                .take(8)
                .map(|(uid, p)| {
                    format!(
                        "{}=({:.2},{:.2},{:.2})",
                        rules::format_uuid(uid),
                        p.x,
                        p.y,
                        p.z
                    )
                })
                .collect();
            Some(format!(
                "[waystonessable] snapshots ({}): {}",
                store.len(),
                preview.join(", ")
            ))
        }
        ["waystonessable", "snapshot", "get"] => {
            let key = get_str_arg(cmd, "key")?;
            let uid = game::parse_or_derive_uid(&key);
            let pos = state.snapshots.lock().ok()?.get(uid);
            match pos {
                Some(p) => Some(format!(
                    "[waystonessable] snapshot {} = ({:.3}, {:.3}, {:.3})",
                    rules::format_uuid(uid),
                    p.x,
                    p.y,
                    p.z
                )),
                None => Some(format!(
                    "[waystonessable] snapshot {} not found",
                    rules::format_uuid(uid)
                )),
            }
        }
        ["waystonessable", "snapshot", "set"] => {
            let key = get_str_arg(cmd, "key")?;
            let (x, y, z) = (
                get_num_arg(cmd, "x")?,
                get_num_arg(cmd, "y")?,
                get_num_arg(cmd, "z")?,
            );
            let pos = Vec3d::new(x, y, z);
            if !pos.is_finite() {
                return Some("[waystonessable] refused non-finite snapshot coordinates".into());
            }
            let uid = game::parse_or_derive_uid(&key);
            if let Ok(mut store) = state.snapshots.lock() {
                store.put(uid, pos);
                let _ = game::save_snapshots(&*host, &mut store);
            }
            Some(format!(
                "[waystonessable] saved snapshot {} = ({:.3}, {:.3}, {:.3})",
                rules::format_uuid(uid),
                x,
                y,
                z
            ))
        }
        ["waystonessable", "snapshot", "remove"] => {
            let key = get_str_arg(cmd, "key")?;
            let uid = game::parse_or_derive_uid(&key);
            let removed = state.snapshots.lock().ok().is_some_and(|mut s| {
                let r = s.remove(uid);
                if r {
                    let _ = game::save_snapshots(&*host, &mut s);
                }
                r
            });
            if removed {
                Some(format!(
                    "[waystonessable] removed snapshot {}",
                    rules::format_uuid(uid)
                ))
            } else {
                Some(format!(
                    "[waystonessable] snapshot {} not found",
                    rules::format_uuid(uid)
                ))
            }
        }
        ["waystonessable", "snapshot", "clear"] => {
            let count = state
                .snapshots
                .lock()
                .map(|mut s| {
                    let n = s.len();
                    s.clear();
                    let _ = game::save_snapshots(&*host, &mut s);
                    n
                })
                .unwrap_or(0);
            Some(format!("[waystonessable] cleared {} snapshot(s)", count))
        }
        ["waystonessable", "activateall"] => {
            let targets = get_players_arg(cmd, "targets").unwrap_or_default();
            let snap_count = state.snapshots.lock().map(|s| s.len()).unwrap_or(0);
            if targets.len() == 1 {
                Some(format!(
                    "[waystonessable] activateall: 0 waystones activated for 1 player (tracked_snapshots={}; native WaystonesAPI not present in Horizon 0342a42)",
                    snap_count
                ))
            } else {
                Some(format!(
                    "[waystonessable] activateall: 0 waystones activated for {} players (tracked_snapshots={}; native WaystonesAPI not present in Horizon 0342a42)",
                    targets.len(),
                    snap_count
                ))
            }
        }
        ["waystonessable", "project"] => {
            let (x, y, z) = (
                get_num_arg(cmd, "x")?,
                get_num_arg(cmd, "y")?,
                get_num_arg(cmd, "z")?,
            );
            let pos = Vec3d::new(x, y, z);
            let feet = pos.feet_storage_pos();
            let internal = state
                .plot_grid
                .lock()
                .map(|g| g.is_internal_plot_position(x, z))
                .unwrap_or(false);
            Some(format!(
                "[waystonessable] feet=({:.3}, {:.3}, {:.3}) internal_plot={}",
                feet.x, feet.y, feet.z, internal
            ))
        }
        _ => None,
    }
}

#[derive(Default)]
pub struct Waystonessable {
    pub state: Arc<State>,
}

#[mod_api::horizon_mod]
impl Hooks for Waystonessable {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = self.state.clone();
        r.payload_handlers().registrar("1").play_to_client(
            game::sable_teleport_channel(),
            Some(Arc::new(SableTeleportHandler(s.clone()))),
        );
        r.payload_handlers().registrar("1").play_to_client(
            game::sublevel_guard_channel(),
            Some(Arc::new(SubLevelGuardHandler(s))),
        );
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        let loaded = game::load_snapshots(&*host);
        if let Ok(mut store) = self.state.snapshots.lock() {
            *store = loaded;
        }
    }

    fn world_saved(&self, host: &mut dyn ServerHost, _event: &mut WorldSavedEvent) {
        if let Ok(mut store) = self.state.snapshots.lock() {
            let _ = game::save_snapshots(&*host, &mut store);
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        if let Ok(mut store) = self.state.snapshots.lock() {
            let _ = game::save_snapshots(&*host, &mut store);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for spec in command_specs() {
            event.commands.push(spec);
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match execute_command(&self.state, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn teleport_command(&self, _host: &mut dyn ServerHost, event: &mut TeleportCommandEvent<'_>) -> Flow {
        if game::should_send_guard_for_jump(event.from, *event.to) {
            if let Ok(mut guard) = self.state.client_guard.lock() {
                guard.protect_default(game::now_ms());
            }
        }
        Flow::Continue
    }

    fn player_teleported(&self, host: &mut dyn ServerHost, event: &mut PlayerTeleportedEvent<'_>) {
        if game::should_send_guard_for_jump(event.from, event.to) {
            let plot_coord = game::plot_coord_for_pos(&self.state.plot_grid, event.to);
            game::arm_player_guard(
                &self.state.server_guards,
                host,
                event.player,
                plot_coord,
                DEFAULT_GUARD_DURATION_MS,
            );
        }
    }

    fn player_teleport_cause(&self, host: &mut dyn ServerHost, event: &mut PlayerTeleportCauseEvent<'_>) {
        if game::should_send_guard_for_jump(event.from, event.to)
            || matches!(event.cause, "nether_portal" | "end_portal" | "end_gateway")
        {
            let plot_coord = game::plot_coord_for_pos(&self.state.plot_grid, event.to);
            game::arm_player_guard(
                &self.state.server_guards,
                host,
                event.player,
                plot_coord,
                DEFAULT_GUARD_DURATION_MS,
            );
        }
    }

    fn player_changed_dimension(&self, host: &mut dyn ServerHost, event: &mut PlayerChangedDimensionEvent<'_>) {
        if event.from != event.to {
            game::arm_player_guard(
                &self.state.server_guards,
                host,
                event.player,
                INVALID_PLOT_COORDINATE,
                DEFAULT_GUARD_DURATION_MS,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_cmd(literals: &[&str], arguments: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            arguments,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "waystonessable",
            Box::new(Waystonessable::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert!(rules::is_valid_id(rules::SABLE_GROUP_ID));
            assert!(rules::is_valid_id(rules::SABLE_TELEPORT_PAYLOAD_ID));
            assert!(rules::is_valid_id(rules::SUBLEVEL_GUARD_PAYLOAD_ID));
        });
    }

    #[test]
    fn command_specs_are_valid_and_complete() {
        let specs = command_specs();
        assert_eq!(specs.len(), 9);
        assert!(specs.iter().all(|c| c.usage.starts_with("waystonessable ")));
        let activate = specs
            .iter()
            .find(|c| c.usage.contains("activateall"))
            .expect("activateall command registered");
        assert_eq!(activate.level, 2);
        assert!(activate.usage.contains("<targets:players>"));
    }

    #[test]
    fn payload_handlers_apply_valid_and_reject_invalid_bytes() {
        let state = Arc::new(State::default());
        let tp = SableTeleportPayloadData {
            sub_level_id: Some(0x11223344_55667788_99aabbcc_ddeeff00),
            anchor: Vec3d::new(12.5, 70.0, -34.25),
        };
        assert_eq!(state.apply_sable_teleport(&tp.encode()), Ok(tp));
        assert_eq!(*state.last_teleport_sync.lock().unwrap(), Some(tp));
        assert!(state.apply_sable_teleport(&[1, 2, 3]).is_err());

        let plot = PlotGrid::pack_plot_coordinate(3, -5);
        let guard_payload = SubLevelGuardPayloadData {
            protected_plot_coordinate: plot,
        };
        assert_eq!(
            state.apply_sublevel_guard(&guard_payload.encode(), 1_000),
            Ok(guard_payload)
        );
        assert_eq!(*state.last_guard_plot_coord.lock().unwrap(), Some(plot));
        assert!(state.client_guard.lock().unwrap().should_ignore_stop(5_500));
        assert!(!state.client_guard.lock().unwrap().should_ignore_stop(6_001));
        assert!(state.apply_sublevel_guard(&[], 1_000).is_err());
    }

    #[test]
    fn teleport_and_dimension_hooks_arm_guards() {
        let entries = vec![ModEntry::new(
            "waystonessable",
            Box::new(Waystonessable::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_impl = Waystonessable::default();
            let p1 = 0xaaaa_u128;
            let p2 = 0xbbbb_u128;

            // Short jump (<16 blocks) does not arm guard.
            let mut short_tp = PlayerTeleportedEvent {
                player: p1,
                name: "Alice",
                from: [0.0, 64.0, 0.0],
                to: [5.0, 64.0, 0.0],
                dimension: "minecraft:overworld",
            };
            mod_impl.player_teleported(&mut host, &mut short_tp);
            assert!(mod_impl.state.server_guards.lock().unwrap().is_empty());

            // Long jump (>=16 blocks) arms guard.
            let mut long_tp = PlayerTeleportedEvent {
                player: p1,
                name: "Alice",
                from: [0.0, 64.0, 0.0],
                to: [64.0, 64.0, 0.0],
                dimension: "minecraft:overworld",
            };
            mod_impl.player_teleported(&mut host, &mut long_tp);
            let now = game::now_ms();
            assert!(mod_impl
                .state
                .server_guards
                .lock()
                .unwrap()
                .get_mut(&p1)
                .unwrap()
                .should_ignore_stop(now));

            // Portal teleport cause arms guard even for a short displacement.
            let mut portal_tp = PlayerTeleportCauseEvent {
                player: p2,
                name: "Bob",
                from: [0.0, 64.0, 0.0],
                to: [1.0, 64.0, 0.0],
                dimension: "minecraft:the_nether",
                cause: "nether_portal",
            };
            mod_impl.player_teleport_cause(&mut host, &mut portal_tp);
            assert!(mod_impl
                .state
                .server_guards
                .lock()
                .unwrap()
                .get_mut(&p2)
                .unwrap()
                .should_ignore_stop(now));

            // Dimension change arms guard.
            let p3 = 0xcccc_u128;
            let mut dim_change = PlayerChangedDimensionEvent {
                player: p3,
                name: "Carol",
                from: "minecraft:overworld",
                to: "minecraft:the_end",
            };
            mod_impl.player_changed_dimension(&mut host, &mut dim_change);
            assert!(mod_impl
                .state
                .server_guards
                .lock()
                .unwrap()
                .get_mut(&p3)
                .unwrap()
                .should_ignore_stop(now));

            // Expired server guards are pruned when arming a new player guard.
            let stale = 0xdddd_u128;
            mod_impl
                .state
                .server_guards
                .lock()
                .unwrap()
                .entry(stale)
                .or_default()
                .protect(1, 1);
            let p4 = 0xeeee_u128;
            game::arm_player_guard(
                &mod_impl.state.server_guards,
                &mut host,
                p4,
                INVALID_PLOT_COORDINATE,
                DEFAULT_GUARD_DURATION_MS,
            );
            assert!(!mod_impl.state.server_guards.lock().unwrap().contains_key(&stale));
            assert!(mod_impl.state.server_guards.lock().unwrap().contains_key(&p4));
        });
    }

    #[test]
    fn commands_execute_snapshot_guard_and_status_lifecycle() {
        let entries = vec![ModEntry::new(
            "waystonessable",
            Box::new(Waystonessable::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_impl = Waystonessable::default();
            let src = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let status_cmd = make_cmd(&["waystonessable", "status"], vec![]);
            let out = execute_command(&mod_impl.state, &mut host, &src, &status_cmd).unwrap();
            assert!(out.contains("waystonessable:sable"));
            assert!(out.contains("snapshots=0"));

            // Refuse non-finite coordinates.
            let nan_cmd = make_cmd(
                &["waystonessable", "snapshot", "set"],
                vec![
                    CommandArgument::new("key".into(), CommandArgumentValue::String("bad".into())),
                    CommandArgument::new("x".into(), CommandArgumentValue::Number(f64::NAN)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Number(64.0)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Number(0.0)),
                ],
            );
            let nan_out = execute_command(&mod_impl.state, &mut host, &src, &nan_cmd).unwrap();
            assert!(nan_out.contains("refused non-finite"));

            let set_cmd = make_cmd(
                &["waystonessable", "snapshot", "set"],
                vec![
                    CommandArgument::new(
                        "key".into(),
                        CommandArgumentValue::String("ship_alpha".into()),
                    ),
                    CommandArgument::new("x".into(), CommandArgumentValue::Number(10.5)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Number(64.0)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Number(-20.25)),
                ],
            );
            let set_out = execute_command(&mod_impl.state, &mut host, &src, &set_cmd).unwrap();
            assert!(set_out.contains("saved snapshot"));

            let list_cmd = make_cmd(&["waystonessable", "snapshot", "list"], vec![]);
            let list_out = execute_command(&mod_impl.state, &mut host, &src, &list_cmd).unwrap();
            assert!(list_out.contains("snapshots (1)"));

            let get_cmd = make_cmd(
                &["waystonessable", "snapshot", "get"],
                vec![CommandArgument::new(
                    "key".into(),
                    CommandArgumentValue::String("ship_alpha".into()),
                )],
            );
            let get_out = execute_command(&mod_impl.state, &mut host, &src, &get_cmd).unwrap();
            assert!(get_out.contains("10.500"));
            assert!(get_out.contains("64.000"));
            assert!(get_out.contains("-20.250"));

            let project_cmd = make_cmd(
                &["waystonessable", "project"],
                vec![
                    CommandArgument::new("x".into(), CommandArgumentValue::Number(0.0)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Number(64.0)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Number(0.0)),
                ],
            );
            let proj_out = execute_command(&mod_impl.state, &mut host, &src, &project_cmd).unwrap();
            assert!(proj_out.contains("63.500"));

            let guard_cmd = make_cmd(
                &["waystonessable", "guard"],
                vec![CommandArgument::new(
                    "seconds".into(),
                    CommandArgumentValue::Integer(8),
                )],
            );
            let guard_out = execute_command(&mod_impl.state, &mut host, &src, &guard_cmd).unwrap();
            assert!(guard_out.contains("Armed teleport guard for 8s (8000ms)"));
            assert!(mod_impl
                .state
                .client_guard
                .lock()
                .unwrap()
                .should_ignore_stop(game::now_ms()));

            let activate_cmd = make_cmd(&["waystonessable", "activateall"], vec![]);
            let act_out = execute_command(&mod_impl.state, &mut host, &src, &activate_cmd).unwrap();
            assert!(act_out.contains("0 waystones activated for 0 players"));

            let remove_cmd = make_cmd(
                &["waystonessable", "snapshot", "remove"],
                vec![CommandArgument::new(
                    "key".into(),
                    CommandArgumentValue::String("ship_alpha".into()),
                )],
            );
            let rem_out = execute_command(&mod_impl.state, &mut host, &src, &remove_cmd).unwrap();
            assert!(rem_out.contains("removed snapshot"));

            let clear_cmd = make_cmd(&["waystonessable", "snapshot", "clear"], vec![]);
            let clear_out = execute_command(&mod_impl.state, &mut host, &src, &clear_cmd).unwrap();
            assert!(clear_out.contains("cleared 0 snapshot(s)"));
        });
    }
}
