//! Thin helpers bridging Tempad rules and Horizon host traits.

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Acquire a mutex guard even if a previous holder panicked.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached mapping between Horizon keys and string ids.
struct Names {
    items: HashMap<ItemKey, String>,
    blocks: HashMap<BlockKey, String>,
}

static NAMES: OnceLock<Names> = OnceLock::new();

fn names(host: &dyn Host) -> &Names {
    NAMES.get_or_init(|| {
        let items: HashMap<ItemKey, String> = host
            .item_keys()
            .into_iter()
            .map(|k| (k, k.id(host)))
            .collect();
        let blocks: HashMap<BlockKey, String> = host
            .block_keys()
            .into_iter()
            .map(|k| (k, k.id(host)))
            .collect();
        Names { items, blocks }
    })
}

/// Item id string for `key` (`tempad:tempad`), or empty string if unknown.
pub fn item_name(host: &dyn Host, key: ItemKey) -> String {
    names(host)
        .items
        .get(&key)
        .cloned()
        .unwrap_or_else(|| key.id(host))
}

/// Block id string for `key`, or empty string if unknown.
pub fn block_name(host: &dyn Host, key: BlockKey) -> String {
    names(host)
        .blocks
        .get(&key)
        .cloned()
        .unwrap_or_else(|| key.id(host))
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Return player's current dimension, position, yaw, and pitch.
pub fn player_pose(host: &dyn ServerHost, player: u128) -> Option<(String, [f64; 3], f32, f32)> {
    let p = host.player(player)?;
    let dim = p
        .dimension(host)
        .map(|id| id.to_string())
        .unwrap_or_else(|| host.dimension().to_string());
    let e = p.entity();
    let pos = e.position(host)?;
    let rot = e.rotation(host).unwrap_or([0.0, 0.0]);
    Some((dim, pos, rot[0], rot[1]))
}

/// Returns true if the player is currently crouching/sneaking.
pub fn is_sneaking(host: &dyn Host, player: u128) -> bool {
    host.player(player)
        .and_then(|p| p.entity().is_crouching(host))
        .unwrap_or(false)
}

/// Teleport a player to `(dimension, pos, yaw, pitch)`.
pub fn teleport_player(
    host: &mut dyn ServerHost,
    player: u128,
    dimension: &str,
    pos: [f64; 3],
    yaw: f32,
    pitch: f32,
) -> bool {
    let Some(p) = host.player(player) else {
        return false;
    };
    let cur_dim = p
        .dimension(host)
        .map(|id| id.to_string())
        .unwrap_or_else(|| host.dimension().to_string());
    let e = p.entity();
    if cur_dim == dimension {
        e.teleport_to(host, pos, Some([yaw, pitch]))
    } else {
        e.teleport_to_level(host, dimension, pos, Some([yaw, pitch]))
    }
}

/// Play a sound at `pos` in `dimension`.
pub fn play_sound_at(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: [f64; 3],
    sound: &str,
    volume: f32,
    pitch: f32,
) {
    if let Some(level) = host.level(dimension) {
        let _ = level.play_sound(host, sound, pos, SoundSource::Blocks, volume, pitch);
    }
}

/// Spawn particles around `pos` in `dimension`.
pub fn spawn_particles(
    host: &mut dyn ServerHost,
    dimension: &str,
    particle_key: Option<ParticleKey>,
    pos: [f64; 3],
    spread: [f64; 3],
    speed: f64,
    count: i32,
) {
    let Some(ty) = particle_key else { return };
    let Some(level) = host.level(dimension) else {
        return;
    };
    let opts = ParticleOptions::simple(ty);
    let _ = level.send_particles(host, &opts, None, pos, spread, speed, count);
}

/// Spawn a clean ring of portal particles centered at `pos`.
pub fn spawn_portal_ring(
    host: &mut dyn ServerHost,
    dimension: &str,
    particle_key: Option<ParticleKey>,
    pos: [f64; 3],
    ticks_left: i32,
) {
    let Some(ty) = particle_key else { return };
    let Some(level) = host.level(dimension) else {
        return;
    };
    let opts = ParticleOptions::simple(ty);
    let angle_base = (ticks_left as f64) * 0.25;
    let mut positions = Vec::with_capacity(8);
    for i in 0..8 {
        let theta = angle_base + (i as f64) * (std::f64::consts::TAU / 8.0);
        positions.push([
            pos[0] + theta.cos() * 0.9,
            pos[1] + 1.0 + theta.sin() * 1.15,
            pos[2],
        ]);
    }
    let _ = level.send_particles_at(host, &opts, None, &positions, [0.05, 0.05, 0.05], 0.02, 1);
}

/// Read a string command argument by name.
pub fn arg_string(cmd: &CommandInvocation, name: &str) -> Option<String> {
    cmd.arguments.iter().find_map(|a| {
        if a.name != name {
            return None;
        }
        match &a.value {
            CommandArgumentValue::String(s) => Some(s.clone()),
            CommandArgumentValue::Id(id) => Some(id.to_string()),
            _ => None,
        }
    })
}

/// Read an integer command argument by name.
pub fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find_map(|a| {
        if a.name != name {
            return None;
        }
        match a.value {
            CommandArgumentValue::Integer(v) => Some(v),
            _ => None,
        }
    })
}

/// Update a block state property at `pos` in the active level.
pub fn set_block_prop(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    key: &str,
    value: &str,
) -> bool {
    if host.dimension() == dimension {
        return host.set_block_property(pos, key, value);
    }
    false
}
