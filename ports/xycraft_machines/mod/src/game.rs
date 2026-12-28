//! Thin helpers bridging pure rules and Horizon host traits.
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached item key -> item id lookup table.
static ITEM_NAMES: OnceLock<HashMap<ItemKey, &'static str>> = OnceLock::new();

pub fn item_name(host: &dyn Host, key: ItemKey) -> &'static str {
    let map = ITEM_NAMES.get_or_init(|| {
        let mut out = HashMap::new();
        for k in host.item_keys() {
            let name = k.id(host);
            let leaked: &'static str = Box::leak(name.into_boxed_str());
            out.insert(k, leaked);
        }
        out
    });
    map.get(&key).copied().unwrap_or("")
}

/// Item id of a stack.
pub fn stack_item_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

/// Look up an `ItemKey` by string id (`ns:path`) on a `Host`.
pub fn lookup_item(host: &dyn Host, id: &str) -> Option<ItemKey> {
    let ident = Identifier::parse(id).ok()?;
    host.item_key(&ident)
}

/// Extract base block id (`ns:path`) from a `BlockState` via `Host::block_state_string`.
pub fn state_block_id(host: &dyn Host, state: BlockState) -> Option<String> {
    let s = host.block_state_string(state)?;
    let base = s.split('[').next().unwrap_or(&s);
    Some(base.to_string())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Set a block state by id at `pos`.
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else { return false };
    level
        .set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

/// Offset a block position by a unit face normal `[dx, dy, dz]`.
pub fn offset_face(pos: [i32; 3], face: [i32; 3]) -> [i32; 3] {
    [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]]
}
