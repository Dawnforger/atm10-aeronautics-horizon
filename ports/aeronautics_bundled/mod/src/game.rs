//! Thin helpers bridging pure-Rust rules and Horizon host traits.
use mod_api::*;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Cached registry id lookup tables populated once from the host's completed registries.
struct Names {
    items: HashMap<ItemKey, &'static str>,
    blocks: HashMap<BlockKey, &'static str>,
}

static NAMES: OnceLock<Names> = OnceLock::new();

fn names(host: &dyn Host) -> &'static Names {
    NAMES.get_or_init(|| {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let items = host
            .item_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        let blocks = host
            .block_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        Names { items, blocks }
    })
}

/// Lock a mutex safely without poisoning panics.
pub fn lock<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Return the canonical namespaced id of a block key, or empty string if absent.
pub fn block_name(host: &dyn Host, key: Option<BlockKey>) -> &'static str {
    key.and_then(|k| names(host).blocks.get(&k).copied()).unwrap_or("")
}

/// Return the canonical namespaced id of an item stack.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    names(host).items.get(&stack.item()).copied().unwrap_or("")
}

/// Set a block state by id at `pos`.
#[allow(dead_code)]
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else { return false };
    level
        .set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}
