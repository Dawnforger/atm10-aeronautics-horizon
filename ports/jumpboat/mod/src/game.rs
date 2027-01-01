//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules::{
    BoatJumpState, BoatStatus, CONFIG_FILE_NAME, DEFAULT_JUMP_COOLDOWN_TICKS, JumpConfig,
    JumpOutcome, MAX_TRACKED_BOATS, SPLASH_SOUND, fluid_covers_top, fluid_overlaps_body,
    infer_boat_status_detailed, is_boat_entity_id, is_water_fluid_id, motion_body,
    sample_above_points_for_boat, sample_points_for_boat,
};
use crate::JumpboatState;
use mod_api::*;
use std::sync::MutexGuard;

/// Lock a mutex recovering from poisoning so a panicked hook never cascades.
pub fn lock<T>(m: &std::sync::Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
#[allow(dead_code)]
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// True if `entity` is a vanilla or modded boat/raft entity.
pub fn is_boat(host: &dyn Host, entity: EntityRef) -> bool {
    let Some(kind) = entity.kind(host) else {
        return false;
    };
    is_boat_entity_id(&kind.id(host))
}

/// Return the boat `player` is currently steering (first passenger), if any.
pub fn player_controlling_boat(host: &dyn Host, player: PlayerRef) -> Option<EntityRef> {
    let player_entity = player.entity();
    let vehicle = player_entity.vehicle(host)?;
    if !is_boat(host, vehicle) {
        return None;
    }
    let passengers = vehicle.passengers(host)?;
    (passengers.first().copied() == Some(player_entity)).then_some(vehicle)
}

/// Infer a boat's `BoatStatus` from level fluid states and `EntityRef::on_ground`.
///
/// Horizon 0342a42 returns `None` from `EntityRef::is_in_water` for boats (`Body::Other`)
/// and does not expose `Boat::status` directly, so immersion is derived from the boat's
/// bounding box and `LevelRef::fluid_state`.
pub fn infer_entity_boat_status(host: &dyn ServerHost, boat: EntityRef) -> Option<BoatStatus> {
    let level = boat.level(host)?;
    let (min, max) = match boat.bounding_box(host) {
        Some([lo, hi]) => (lo, hi),
        None => {
            let p = boat.position(host)?;
            ([p[0] - 0.6875, p[1], p[2] - 0.6875], [p[0] + 0.6875, p[1] + 0.5625, p[2] + 0.6875])
        }
    };
    let on_ground = boat.on_ground(host).unwrap_or(false);

    let mut water_body = false;
    for pos in sample_points_for_boat(min, max) {
        if let Some(fs) = level.fluid_state(host, pos)
            && !fs.is_empty()
            && is_water_fluid_id(&fs.fluid.id(host))
            && fluid_overlaps_body(pos[1], fs.amount, fs.falling, min[1])
        {
            water_body = true;
            break;
        }
    }

    let mut water_above = false;
    let mut above_is_flowing = false;
    if water_body {
        for pos in sample_above_points_for_boat(min, max) {
            if let Some(fs) = level.fluid_state(host, pos)
                && !fs.is_empty()
                && is_water_fluid_id(&fs.fluid.id(host))
                && fluid_covers_top(pos[1], fs.amount, fs.falling, max[1])
            {
                water_above = true;
                above_is_flowing = fs.falling || !fs.source || fs.amount < 8;
                break;
            }
        }
    }

    Some(infer_boat_status_detailed(
        water_body,
        water_above,
        above_is_flowing,
        on_ground,
    ))
}

/// Outcome of attempting to execute a jump on a player's steered boat.
#[derive(Clone, Debug, PartialEq)]
pub enum JumpAttempt {
    /// Player is not steering a boat.
    NotControllingBoat,
    /// Boat jump request was rate-limited by cooldown.
    OnCooldown,
    /// Boat entity could not be inspected for position/level.
    Unavailable,
    /// Jump calculation ran and (when eligible) applied to the boat entity.
    Executed {
        outcome: JumpOutcome,
        velocity_applied: bool,
        splash_played: bool,
    },
}

/// Authoritatively execute a boat jump for `player` using current server config and state.
/// `motion` is the boat's velocity as the player's client has it: the server doesn't know it.
pub fn execute_boat_jump(
    host: &mut dyn ServerHost,
    state: &JumpboatState,
    player: PlayerRef,
    boost_level: i32,
    motion: [f64; 3],
    current_tick: u64,
    enforce_cooldown: bool,
) -> JumpAttempt {
    let Some(boat) = player_controlling_boat(host, player) else {
        return JumpAttempt::NotControllingBoat;
    };
    let boat_id = boat.id();
    let config = *lock(&state.config);

    {
        let mut boats = lock(&state.boats);
        if enforce_cooldown {
            if let Some(entry) = boats.get(&boat_id)
                && !entry.can_trigger_at_tick(current_tick, DEFAULT_JUMP_COOLDOWN_TICKS)
            {
                return JumpAttempt::OnCooldown;
            }
        }
        if boats.len() >= MAX_TRACKED_BOATS && !boats.contains_key(&boat_id) {
            boats.retain(|_, s| current_tick.saturating_sub(s.last_jump_tick.unwrap_or(0)) < 200);
        }
    }

    let Some(status) = infer_entity_boat_status(host, boat) else {
        return JumpAttempt::Unavailable;
    };
    let velocity = motion.map(|v| if v.is_finite() { v.clamp(-4.0, 4.0) } else { 0.0 });

    let outcome = {
        let mut boats = lock(&state.boats);
        let entry: &mut BoatJumpState = boats.entry(boat_id).or_default();
        let out = entry.trigger_jump(&config, status, velocity, boost_level);
        if out.delta_y > 0.0 {
            entry.record_jump_tick(current_tick);
        }
        out
    };

    // The player's client moves a boat they steer, and the server holds its own copy at rest: a
    // velocity set there was gone with the next tick and the boat never left the ground. So their
    // client is told the new velocity. (`add_entity_motion` would need no `motion` from the client,
    // but Horizon leaves boats out of it.)
    let velocity_applied = outcome.delta_y > 0.0
        && Identifier::parse("minecraft:set_entity_motion").is_ok_and(|id| {
            let body = motion_body(boat_id, outcome.new_velocity);
            host.player_send_packet(player, ClientboundPlayPacket::new(id, body)).is_ok()
        });
    let splash_played = if outcome.play_splash {
        boat.play_sound(host, SPLASH_SOUND, outcome.splash_volume, outcome.splash_pitch)
    } else {
        false
    };

    JumpAttempt::Executed {
        outcome,
        velocity_applied,
        splash_played,
    }
}

/// Load `config/jumpboat-server.toml` via `ConfigHost::config_files()`, falling back to defaults.
pub fn load_config(host: &dyn ServerHost) -> JumpConfig {
    let Ok(path) = ConfigPath::new(CONFIG_FILE_NAME) else {
        return JumpConfig::default();
    };
    let files = host.config_files();
    match files.read(&path) {
        Ok(bytes) => match core::str::from_utf8(&bytes) {
            Ok(text) => JumpConfig::parse_toml(text).unwrap_or_default(),
            Err(_) => JumpConfig::default(),
        },
        Err(_) => JumpConfig::default(),
    }
}

/// Persist `config` to `config/jumpboat-server.toml`. Returns true on write success.
pub fn save_config(host: &dyn ServerHost, config: &JumpConfig) -> bool {
    let Ok(path) = ConfigPath::new(CONFIG_FILE_NAME) else {
        return false;
    };
    host.config_files()
        .write(&path, config.to_toml().as_bytes())
        .is_ok()
}
