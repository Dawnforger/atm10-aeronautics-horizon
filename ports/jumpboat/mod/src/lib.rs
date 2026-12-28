//! Horizon port of Jumpy Boats (`jumpboat`).
//!
//! Clean-room Rust rewrite matching `jumpboat-1.21.0-1.0.5` (`cy.jdkdigital.jumpboat`).
//! Pure domain rules live in [`rules`] (zero Horizon types); Horizon host glue lives in `game`.

pub mod rules;
mod game;

use game::{execute_boat_jump, load_config, lock, player_controlling_boat, save_config, JumpAttempt};
use mod_api::*;
use rules::{
    BoatJumpState, JumpChargeState, JumpConfig, JUMP_PAYLOAD_CHANNEL, MAX_BOOST_LEVEL,
    MAX_JUMP_HEIGHT, MIN_BOOST_LEVEL, MIN_JUMP_HEIGHT, MOD_ID,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Serverbound play payload sent when a rider releases jump inside a boat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PayloadCodec)]
pub struct BoatJumpRequest {
    /// Riding jump boost percentage (`0..=100`).
    pub boost_level: VarInt,
}

/// Shared state across hooks and payload handlers.
#[derive(Default)]
pub struct JumpboatState {
    config: Mutex<JumpConfig>,
    config_loaded: AtomicBool,
    boats: Mutex<HashMap<u32, BoatJumpState>>,
    server_tick: AtomicU64,
    charge: Mutex<JumpChargeState>,
    jump_token: Mutex<Option<ToServer<BoatJumpRequest>>>,
}

/// Root mod entry point registered by `#[mod_api::horizon_mod]`.
#[derive(Default)]
pub struct Jumpboat {
    state: Arc<JumpboatState>,
}

const COMMANDS: [(&str, u8); 9] = [
    ("jumpboat", 0),
    ("jumpboat status", 0),
    ("jumpboat jump", 0),
    ("jumpboat jump <boost:integer>", 0),
    ("jumpboat config", 0),
    ("jumpboat config get", 0),
    ("jumpboat config water <value:number>", 2),
    ("jumpboat config land <value:number>", 2),
    ("jumpboat config reset", 2),
];

const RELOAD_COMMAND: (&str, u8) = ("jumpboat config reload", 2);

impl Jumpboat {
    fn ensure_config_loaded(&self, host: &dyn ServerHost) {
        if !self.state.config_loaded.swap(true, Ordering::AcqRel) {
            let loaded = load_config(host);
            *lock(&self.state.config) = loaded;
        }
    }

    fn handle_command(
        &self,
        host: &mut dyn ServerHost,
        source: &CommandSource,
        cmd: &CommandInvocation,
    ) -> Option<String> {
        let lits: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
        if lits.first().copied() != Some(MOD_ID) {
            return None;
        }
        self.ensure_config_loaded(host);
        let tick = self.state.server_tick.load(Ordering::Relaxed);

        match lits.as_slice() {
            ["jumpboat"] | ["jumpboat", "status"] => {
                let cfg = *lock(&self.state.config);
                let tracked = lock(&self.state.boats).len();
                Some(format!(
                    "jumpboat: jumpHeightInWater={} jumpHeightOnLand={} trackedBoats={tracked}",
                    cfg.jump_height_in_water, cfg.jump_height_on_land
                ))
            }
            ["jumpboat", "jump"] => {
                let boost = match cmd.argument("boost") {
                    None => MAX_BOOST_LEVEL,
                    Some(CommandArgumentValue::Integer(n)) => *n,
                    Some(_) => {
                        return Some("jumpboat: invalid boost argument (expected 0..=100)".into());
                    }
                };
                if !(MIN_BOOST_LEVEL..=MAX_BOOST_LEVEL).contains(&boost) {
                    return Some(format!(
                        "jumpboat: boost {boost} out of range ({MIN_BOOST_LEVEL}..={MAX_BOOST_LEVEL})"
                    ));
                }
                Some(self.run_jump_command(host, source, cmd, boost, tick))
            }
            ["jumpboat", "config"] | ["jumpboat", "config", "get"] => {
                let cfg = *lock(&self.state.config);
                Some(format!(
                    "jumpboat config: jumpHeightInWater={} jumpHeightOnLand={}",
                    cfg.jump_height_in_water, cfg.jump_height_on_land
                ))
            }
            ["jumpboat", "config", "water"] => {
                let val = match cmd.argument("value") {
                    Some(CommandArgumentValue::Number(v)) => *v,
                    _ => return Some("jumpboat: invalid water height value".into()),
                };
                let next = match (*lock(&self.state.config)).with_water(val) {
                    Ok(c) => c,
                    Err(e) => return Some(format!("jumpboat: {e}")),
                };
                *lock(&self.state.config) = next;
                let saved = save_config(host, &next);
                Some(format!(
                    "jumpboat config: jumpHeightInWater={} (saved={saved})",
                    next.jump_height_in_water
                ))
            }
            ["jumpboat", "config", "land"] => {
                let val = match cmd.argument("value") {
                    Some(CommandArgumentValue::Number(v)) => *v,
                    _ => return Some("jumpboat: invalid land height value".into()),
                };
                let next = match (*lock(&self.state.config)).with_land(val) {
                    Ok(c) => c,
                    Err(e) => return Some(format!("jumpboat: {e}")),
                };
                *lock(&self.state.config) = next;
                let saved = save_config(host, &next);
                Some(format!(
                    "jumpboat config: jumpHeightOnLand={} (saved={saved})",
                    next.jump_height_on_land
                ))
            }
            ["jumpboat", "config", "reset"] => {
                let next = JumpConfig::default();
                *lock(&self.state.config) = next;
                let saved = save_config(host, &next);
                Some(format!(
                    "jumpboat config reset: jumpHeightInWater={} jumpHeightOnLand={} (saved={saved})",
                    next.jump_height_in_water, next.jump_height_on_land
                ))
            }
            ["jumpboat", "config", "reload"] => {
                let loaded = load_config(host);
                *lock(&self.state.config) = loaded;
                Some(format!(
                    "jumpboat config reloaded: jumpHeightInWater={} jumpHeightOnLand={}",
                    loaded.jump_height_in_water, loaded.jump_height_on_land
                ))
            }
            _ => None,
        }
    }

    fn run_jump_command(
        &self,
        host: &mut dyn ServerHost,
        source: &CommandSource,
        cmd: &CommandInvocation,
        boost: i32,
        tick: u64,
    ) -> String {
        let player = match source {
            CommandSource::Player { player, .. } => Some(*player),
            _ => cmd.player(),
        };
        let Some(player) = player else {
            return "jumpboat: must be run as a player steering a boat".into();
        };
        match execute_boat_jump(host, &self.state, player, boost, tick, false) {
            JumpAttempt::NotControllingBoat => {
                "jumpboat: you must be steering a boat to jump".into()
            }
            JumpAttempt::OnCooldown => "jumpboat: jump is on cooldown".into(),
            JumpAttempt::Unavailable => "jumpboat: boat state unavailable".into(),
            JumpAttempt::Executed {
                outcome,
                velocity_applied,
                splash_played,
            } => format!(
                "jumpboat: jumped status={} boost={} dy={:.4} applied={} splash={}",
                outcome.status.as_str(),
                outcome.boost_level,
                outcome.delta_y,
                velocity_applied,
                splash_played
            ),
        }
    }
    fn on_server_tick_phase(&self, phase: ServerTickPhase) {
        if matches!(phase, ServerTickPhase::ServerTickEnd { world_running: true }) {
            self.state.server_tick.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn on_key_mapping(&self, mapping: &str, pressed: bool, riding_boat: bool) -> Option<i32> {
        if mapping != "key.jump" {
            return None;
        }
        if pressed {
            if riding_boat {
                lock(&self.state.charge).begin();
            } else {
                lock(&self.state.charge).cancel();
            }
            None
        } else {
            let boost = lock(&self.state.charge).finish()?;
            riding_boat.then_some(boost)
        }
    }

    fn on_client_tick(&self, riding_boat: bool) {
        let mut charge = lock(&self.state.charge);
        if riding_boat {
            charge.tick();
        } else {
            charge.cancel();
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Jumpboat {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let state = self.state.clone();
        let token = r
            .payload_handlers()
            .registrar("1")
            .optional()
            .play_to_server_typed::<BoatJumpRequest>(
                PayloadId(JUMP_PAYLOAD_CHANNEL.into()),
                move |req, ctx| {
                    let player = ctx.player().map_err(|e| format!("{e:?}"))?;
                    let host = ctx.server_host().map_err(|e| format!("{e:?}"))?;
                    let tick = state.server_tick.load(Ordering::Relaxed);
                    let _ = execute_boat_jump(host, &state, player, req.boost_level.0, tick, true);
                    Ok(())
                },
            );
        *lock(&self.state.jump_token) = Some(token);

        let _ = r.register_setting(SettingSpec::range(
            "jumpHeightInWater",
            "jumpboat.config.jump_height_in_water",
            MIN_JUMP_HEIGHT,
            MAX_JUMP_HEIGHT,
            0.05,
            rules::DEFAULT_JUMP_HEIGHT_IN_WATER,
        ));
        let _ = r.categorize_setting("jumpHeightInWater", "Common");
        let _ = r.register_setting(SettingSpec::range(
            "jumpHeightOnLand",
            "jumpboat.config.jump_height_on_land",
            MIN_JUMP_HEIGHT,
            MAX_JUMP_HEIGHT,
            0.05,
            rules::DEFAULT_JUMP_HEIGHT_ON_LAND,
        ));
        let _ = r.categorize_setting("jumpHeightOnLand", "Common");
    }

    fn server_starting(&self, host: &mut dyn ServerHost, _event: &mut ServerStartingEvent) {
        self.state.config_loaded.store(false, Ordering::Release);
        self.ensure_config_loaded(host);
        lock(&self.state.boats).clear();
        self.state.server_tick.store(0, Ordering::Relaxed);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !host.on(MOD_ID) {
            return;
        }
        self.on_server_tick_phase(event.phase);
    }

    fn entity_mount(&self, _host: &mut dyn ServerHost, event: &mut EntityMountEvent<'_>) -> Flow {
        if !event.mounting && rules::is_boat_entity_id(event.vehicle_kind) {
            lock(&self.state.boats).remove(&event.vehicle);
        }
        Flow::Continue
    }

    fn key_mapping_pre(
        &self,
        host: &mut dyn ClientHost,
        event: &mut KeyMappingPreEvent<'_>,
    ) -> Flow {
        if !host.on(MOD_ID) {
            return Flow::Continue;
        }
        let riding_boat = host
            .local_player()
            .and_then(|p| player_controlling_boat(host, p))
            .is_some();

        if let Some(boost) = self.on_key_mapping(event.mapping, event.pressed, riding_boat)
            && let Some(token) = lock(&self.state.jump_token).clone()
        {
            let _ = token.send(
                host,
                &BoatJumpRequest {
                    boost_level: VarInt(boost),
                },
            );
        }
        Flow::Continue
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        if !host.on(MOD_ID) {
            return;
        }
        let riding_boat = host
            .local_player()
            .and_then(|p| player_controlling_boat(host, p))
            .is_some();
        self.on_client_tick(riding_boat);
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for (usage, level) in COMMANDS.into_iter().chain(core::iter::once(RELOAD_COMMAND)) {
            if level == 0 {
                event.commands.push(Command::new(usage));
            } else {
                event.commands.push(Command::op(usage, level));
            }
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match self.handle_command(host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::__private::{ModPhase, PhaseOwner};
    use mod_api::testing::{self, FakeHost};

    fn with_world_phase<R>(f: impl FnOnce() -> R) -> R {
        let _world = PhaseOwner::scope(ModPhase::World);
        f()
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Jumpboat::default()))];
        testing::with_mods(entries.into(), || {
            with_world_phase(|| {
                let _host = FakeHost::new();
                assert!(rules::is_valid_id(MOD_ID));
                assert!(rules::is_valid_id(JUMP_PAYLOAD_CHANNEL));
            });
        });
    }

    #[test]
    fn commands_register_and_report_status_and_config() {
        let mod_impl = Jumpboat::default();
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Jumpboat::default()))];
        testing::with_mods(entries.into(), || {
            with_world_phase(|| {
                let mut host = FakeHost::new();
                let mut commands = Vec::new();
                let mut reg_event = RegisterCommandsEvent {
                    commands: &mut commands,
                };
                mod_impl.register_commands(&mut host, &mut reg_event);
                assert!(commands.iter().any(|c| c.usage == "jumpboat"));
                assert!(commands.iter().any(|c| c.usage == "jumpboat jump <boost:integer>"));
                assert!(commands.iter().any(|c| c.usage == "jumpboat config water <value:number>"));
                assert!(commands.iter().any(|c| c.usage == "jumpboat config land <value:number>"));
                assert!(commands.iter().any(|c| c.usage == "jumpboat config reload"));

                // Skip disk config load in FakeHost (FakeHost has no ConfigFiles backend).
                mod_impl.state.config_loaded.store(true, Ordering::Release);

                let dim = DimensionKey::OVERWORLD;
                let source = CommandSource::Console {
                    permission: PermissionLevel::Owners,
                };

                let status_cmd = CommandInvocation::new(vec!["jumpboat".into()], vec![], dim, [0.0; 3]);
                let status_reply = mod_impl.handle_command(&mut host, &source, &status_cmd).unwrap();
                assert!(status_reply.contains("jumpHeightInWater=0.4"));
                assert!(status_reply.contains("jumpHeightOnLand=0.3"));

                let bad_boost = CommandInvocation::new(
                    vec!["jumpboat".into(), "jump".into()],
                    vec![CommandArgument::new("boost".into(), CommandArgumentValue::Integer(150))],
                    dim,
                    [0.0; 3],
                );
                let bad_reply = mod_impl.handle_command(&mut host, &source, &bad_boost).unwrap();
                assert!(bad_reply.contains("out of range"));

                let set_water = CommandInvocation::new(
                    vec!["jumpboat".into(), "config".into(), "water".into()],
                    vec![CommandArgument::new("value".into(), CommandArgumentValue::Number(0.75))],
                    dim,
                    [0.0; 3],
                );
                // Note: save_config uses host.config_files() which is unimplemented on FakeHost,
                // so validate config update via pure rules helper and status reporting.
                let next = (*lock(&mod_impl.state.config)).with_water(0.75).unwrap();
                *lock(&mod_impl.state.config) = next;
                let _ = set_water;
                let after = mod_impl.handle_command(&mut host, &source, &status_cmd).unwrap();
                assert!(after.contains("jumpHeightInWater=0.75"));

                let set_land_neg = CommandInvocation::new(
                    vec!["jumpboat".into(), "config".into(), "land".into()],
                    vec![CommandArgument::new("value".into(), CommandArgumentValue::Number(-1.0))],
                    dim,
                    [0.0; 3],
                );
                let neg_reply = mod_impl.handle_command(&mut host, &source, &set_land_neg).unwrap();
                assert!(neg_reply.contains("within"));
            });
        });
    }

    #[test]
    fn jump_command_without_player_or_boat_fails_honestly() {
        let mod_impl = Jumpboat::default();
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Jumpboat::default()))];
        testing::with_mods(entries.into(), || {
            with_world_phase(|| {
                let mut host = FakeHost::new();
                mod_impl.state.config_loaded.store(true, Ordering::Release);
                let dim = DimensionKey::OVERWORLD;
                let console = CommandSource::Console {
                    permission: PermissionLevel::Owners,
                };
                let cmd = CommandInvocation::new(
                    vec!["jumpboat".into(), "jump".into()],
                    vec![],
                    dim,
                    [0.0; 3],
                );
                let reply = mod_impl.handle_command(&mut host, &console, &cmd).unwrap();
                assert!(reply.contains("player steering a boat"));
            });
        });
    }

    #[test]
    fn entity_mount_dismount_clears_tracked_boat_state() {
        let mod_impl = Jumpboat::default();
        lock(&mod_impl.state.boats).insert(
            42,
            BoatJumpState {
                has_jumped_from_water: true,
                last_jump_tick: Some(10),
            },
        );
        let mut host = FakeHost::new();
        let mut event = EntityMountEvent {
            dimension: "minecraft:overworld",
            entity: 1,
            kind: "minecraft:player",
            vehicle: 42,
            vehicle_kind: "minecraft:oak_boat",
            mounting: false,
            cancelled: false,
        };
        assert_eq!(mod_impl.entity_mount(&mut host, &mut event), Flow::Continue);
        assert!(!lock(&mod_impl.state.boats).contains_key(&42));
    }

    #[test]
    fn key_charge_and_release_dispatches_vanilla_boost() {
        let mod_impl = Jumpboat::default();
        assert_eq!(mod_impl.on_key_mapping("key.forward", true, true), None);
        assert!(!lock(&mod_impl.state.charge).charging);

        assert_eq!(mod_impl.on_key_mapping("key.jump", true, false), None);
        assert!(!lock(&mod_impl.state.charge).charging);

        assert_eq!(mod_impl.on_key_mapping("key.jump", true, true), None);
        assert!(lock(&mod_impl.state.charge).charging);
        for _ in 0..10 {
            mod_impl.on_client_tick(true);
        }
        assert_eq!(mod_impl.on_key_mapping("key.jump", false, true), Some(100));
        assert!(!lock(&mod_impl.state.charge).charging);

        // Dismounting cancels pending charge cleanly.
        assert_eq!(mod_impl.on_key_mapping("key.jump", true, true), None);
        mod_impl.on_client_tick(false);
        assert_eq!(mod_impl.on_key_mapping("key.jump", false, true), None);
    }

    #[test]
    fn server_tick_increments_only_on_running_tick_end() {
        let mod_impl = Jumpboat::default();
        mod_impl.on_server_tick_phase(ServerTickPhase::ServerTickStart { world_running: true });
        assert_eq!(mod_impl.state.server_tick.load(Ordering::Relaxed), 0);

        mod_impl.on_server_tick_phase(ServerTickPhase::ServerTickEnd { world_running: false });
        assert_eq!(mod_impl.state.server_tick.load(Ordering::Relaxed), 0);

        mod_impl.on_server_tick_phase(ServerTickPhase::ServerTickEnd { world_running: true });
        assert_eq!(mod_impl.state.server_tick.load(Ordering::Relaxed), 1);
    }
}
