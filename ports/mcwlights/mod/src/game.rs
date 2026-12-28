//! Thin helpers bridging pure `rules` and Horizon host traits.

use mod_api::*;

use crate::rules::{Facing, ToggleSound, toggle_pitch};

/// Read the canonical string id of an [`ItemStack`].
pub fn stack_item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Convert yaw degrees (Minecraft convention: 0=south, 90=west, 180=north, -90/270=east) to [`Facing`].
pub fn facing_from_yaw(yaw: f32) -> Facing {
    let norm = ((yaw % 360.0) + 360.0) % 360.0;
    if !(45.0..315.0).contains(&norm) {
        Facing::South
    } else if norm < 135.0 {
        Facing::West
    } else if norm < 225.0 {
        Facing::North
    } else {
        Facing::East
    }
}

/// Convert a Horizon [`Direction`] to a lowercase face name.
pub fn direction_name(dir: Direction) -> &'static str {
    match dir {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

/// Play a toggle sound at the center of `pos` in `player`'s level.
pub fn play_toggle_sound(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], sound: ToggleSound) {
    let Some(event) = sound.sound_event() else {
        return;
    };
    let Some(level) = host.player(player).and_then(|p| p.level(host)) else {
        return;
    };
    let at = [pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5];
    // Deterministic slight pitch variation from block coordinates (matching 0.8..=0.9 range).
    let hash = (pos[0].wrapping_mul(31) ^ pos[1].wrapping_mul(17) ^ pos[2].wrapping_mul(13)) as u32;
    let roll = (hash % 100) as f32 / 100.0;
    let _ = level.play_sound(host, event, at, SoundSource::Blocks, 0.5, toggle_pitch(roll));
}

/// Check whether the block at `pos` belongs to the same block id as `expected_id`.
pub fn is_same_block(level: &dyn LevelHost, pos: [i32; 3], expected_id: &str) -> bool {
    let Some(state) = level.block_state(pos) else {
        return false;
    };
    level.state_block(state) == Some(expected_id)
}

/// Set a block state property at `pos` on an authoritative server host.
pub fn set_prop(host: &mut dyn ServerHost, pos: [i32; 3], key: &str, value: &str) -> bool {
    host.set_block_property(pos, key, value)
}

/// Read a block state property at `pos` from `player`'s level on an authoritative server host.
pub fn get_prop(host: &dyn ServerHost, player: u128, pos: [i32; 3], key: &str) -> Option<String> {
    let level = host.player(player)?.level(host)?;
    level.block_property(host, pos, key)
}

/// Consume one item from the player's active hand if not in creative mode.
pub fn consume_one_if_survival(host: &mut dyn ServerHost, player: u128, hand: Hand) {
    let Some(p) = host.player(player) else {
        return;
    };
    if p.has_infinite_materials(host).unwrap_or(false) {
        return;
    }
    let slot = match hand {
        Hand::Main => p.selected_slot(host).map(|s| s as u32),
        Hand::Off => Some(40),
    };
    let Some(slot) = slot else {
        return;
    };
    let Some(stack) = p
        .inventory_slots(host)
        .and_then(|slots| slots.into_iter().find(|(i, _)| *i == slot).map(|(_, s)| s))
    else {
        return;
    };
    let next = if stack.count() > 1 {
        ItemStack::new(stack.item(), stack.count() - 1)
    } else {
        None
    };
    let _ = p.set_inventory_slot(host, slot, next);
}
