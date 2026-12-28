//! Thin helpers bridging Advanced AE rules and Horizon host traits.

use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex, recovering cleanly from poison.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Resolve an `ItemStack`'s namespaced ID string.
pub fn item_stack_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Look up a block's namespaced ID at `pos` on the server's current level.
pub fn block_id_at(host: &dyn Host, pos: [i32; 3]) -> Option<String> {
    let level = host.level(host.dimension())?;
    let state = level.block_state(host, pos)?;
    Some(state.block().id(host))
}
