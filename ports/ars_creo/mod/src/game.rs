//! Thin helpers bridging `rules.rs` and Horizon host traits.

use crate::rules::Facing;
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex, recovering cleanly from poisoning.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Convert a Horizon `Direction` into pure-domain `Facing`.
pub const fn from_direction(dir: Direction) -> Facing {
    match dir {
        Direction::North => Facing::North,
        Direction::South => Facing::South,
        Direction::East => Facing::East,
        Direction::West => Facing::West,
        Direction::Up => Facing::Up,
        Direction::Down => Facing::Down,
    }
}

/// Read the `facing` block state property on a `LevelHost`, defaulting to `North`.
pub fn read_facing_level(level: &dyn LevelHost, state: BlockState) -> Facing {
    level
        .state_property(state, "facing")
        .and_then(Facing::parse)
        .unwrap_or(Facing::North)
}

/// Read a float tag value from an NBT compound (stored as IEEE-754 bits in `Tag::Float`).
pub fn nbt_float(nbt: &Compound, key: &str) -> Option<f32> {
    match nbt.get(&key.into()) {
        Some(Tag::Float(bits)) => Some(f32::from_bits(*bits)),
        Some(Tag::Int(v)) => Some(*v as f32),
        _ => None,
    }
}

/// Read a double tag value from an NBT compound (stored as IEEE-754 bits in `Tag::Double`).
pub fn nbt_double(nbt: &Compound, key: &str) -> Option<f64> {
    match nbt.get(&key.into()) {
        Some(Tag::Double(bits)) => Some(f64::from_bits(*bits)),
        Some(Tag::Float(bits)) => Some(f64::from(f32::from_bits(*bits))),
        Some(Tag::Int(v)) => Some(*v as f64),
        _ => None,
    }
}

/// Read a boolean tag value from NBT compound.
pub fn nbt_bool(nbt: &Compound, key: &str) -> Option<bool> {
    match nbt.get(&key.into()) {
        Some(Tag::Byte(v)) => Some(*v != 0),
        _ => None,
    }
}
