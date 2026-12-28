//! Thin helpers bridging Create Propulsion rules and Horizon host traits.
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex, recovering cleanly from poison.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Convert a `LevelDimension` handle into its canonical namespaced dimension ID string.
pub fn dim_id(dim: LevelDimension) -> String {
    String::from(&dim.key())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Set a block state by id at `pos`.
#[allow(dead_code)]
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else {
        return false;
    };
    level
        .set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false)
}

/// Resolve a block's string ID at `pos` in `level`, returning `None` if unloaded.
pub fn block_id_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let key = level.block(host, pos)?;
    let bs = host.block_states();
    let name = bs.name(key).ok()?;
    Some(name.to_owned())
}

/// Read the strongest redstone signal reaching `pos` in `level` (clamped `0..=15`).
pub fn best_signal_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<u8> {
    level
        .best_neighbor_signal(host, pos)
        .map(|s| s.clamp(0, 15) as u8)
}

/// Resolve a block state's `"facing"` property to an exhaust direction vector `(dx, dy, dz)`
/// pointing opposite to the nozzle facing (or south `+Z` by default when facing north).
pub fn exhaust_dir_from_state(host: &dyn ServerHost, state: BlockState) -> [i32; 3] {
    let bs = host.block_states();
    let facing = state.property(&bs, "facing").ok().flatten().unwrap_or("");
    match facing {
        "north" => [0, 0, 1],
        "south" => [0, 0, -1],
        "east" => [-1, 0, 0],
        "west" => [1, 0, 0],
        "up" => [0, -1, 0],
        "down" => [0, 1, 0],
        _ => [0, 0, 1],
    }
}

/// Read the ID of an `ItemStack` if present.
pub fn stack_item_id(host: &dyn Host, stack: Option<&ItemStack>) -> Option<String> {
    Some(stack?.item().id(host))
}
