//! Thin helpers bridging `rules.rs` and Horizon 0342a42 host traits.

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached registry names for blocks and items (keys remain stable until restart).
struct Names {
    items: HashMap<ItemKey, &'static str>,
    item_keys: HashMap<&'static str, ItemKey>,
    blocks: HashMap<BlockKey, &'static str>,
}

static NAMES: OnceLock<Names> = OnceLock::new();

fn names(host: &dyn Host) -> &'static Names {
    NAMES.get_or_init(|| {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let items: HashMap<ItemKey, &'static str> = host
            .item_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        let item_keys = items.iter().map(|(k, n)| (*n, *k)).collect();
        let blocks: HashMap<BlockKey, &'static str> = host
            .block_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        Names { items, item_keys, blocks }
    })
}

/// Resolve an item key's namespaced id (`minecraft:bucket`), or `""`.
pub fn item_name(host: &dyn Host, item: ItemKey) -> &'static str {
    names(host).items.get(&item).copied().unwrap_or("")
}

/// Resolve an item stack's id.
pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

/// Resolve an item key by id.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    names(host).item_keys.get(id).copied()
}

/// Build a plain `ItemStack` by namespaced id.
pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(item_key(host, id)?, count)
}

/// Resolve a block key's namespaced id, or `""`.
pub fn block_name(host: &dyn Host, block: BlockKey) -> &'static str {
    names(host).blocks.get(&block).copied().unwrap_or("")
}

/// Check if an item carries a tag (O(1) via `Tags::key` + `Tags::is_in_tag`).
pub fn item_in_tag(host: &dyn Host, item: ItemKey, tag: &str) -> bool {
    let Ok(id) = Identifier::parse(tag) else {
        return false;
    };
    let Some(tk) = host.tags().key(&id) else {
        return false;
    };
    host.tags().is_in_tag(item, tk).unwrap_or(false)
}

/// Check if a block is in a block tag (uses `Host::block_in_tag`).
pub fn block_in_tag(host: &dyn Host, block: BlockKey, tag: &str) -> bool {
    host.block_in_tag(block, tag).unwrap_or(false)
}

/// Read the active level's block state at `pos`.
pub fn block_state_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<BlockState> {
    level.block_state(host, pos)
}

/// Read a blockstate string property from `state`.
pub fn state_prop(host: &dyn Host, state: BlockState, key: &str) -> Option<String> {
    host.block_state_string(state)
        .and_then(|s| parse_state_prop(&s, key).map(str::to_string))
}

/// Parse a property value from a serialized blockstate string (`mod:block[a=1,b=2]`).
pub fn parse_state_prop<'a>(state_str: &'a str, key: &str) -> Option<&'a str> {
    let inner = state_str.split_once('[')?.1.strip_suffix(']')?;
    for pair in inner.split(',') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(v);
        }
    }
    None
}

/// Set a block state by id string (`treetap:sap_collector[facing=north]` or `minecraft:air`).
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else {
        return false;
    };
    level
        .set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

/// Drop an item stack at the center of block `pos`, falling back to player inventory if none.
pub fn pop_item(host: &mut dyn ServerHost, pos: [i32; 3], stack: ItemStack) -> bool {
    let dimension = host.dimension().to_string();
    let at = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.5, f64::from(pos[2]) + 0.5];
    let Some(item_nbt) = stack.to_nbt(&*host) else {
        return false;
    };
    let mut nbt = Compound::new();
    nbt.insert("Item".into(), Tag::Compound(item_nbt));
    nbt.insert("PickupDelay".into(), Tag::Short(10));
    host.summon(&dimension, "minecraft:item", at, nbt).is_some()
}

/// Read an integer NBT field from a compound.
pub fn nbt_i32(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(v)) => *v,
        Some(Tag::Short(v)) => i32::from(*v),
        Some(Tag::Byte(v)) => i32::from(*v),
        _ => 0,
    }
}

/// Read a string NBT field from a compound.
pub fn nbt_str(nbt: &Compound, key: &str) -> String {
    match nbt.get(&key.into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    }
}

/// Check if a player is in creative mode.
pub fn is_creative(host: &dyn Host, player: u128) -> bool {
    host.player(player)
        .and_then(|p| p.is_creative(host))
        .unwrap_or(false)
}

/// Replace what `player` holds in `hand`.
pub fn set_hand_item(host: &mut dyn ServerHost, player: u128, hand: Hand, stack: Option<ItemStack>) -> bool {
    let Some(p) = host.player(player) else {
        return false;
    };
    let Some(living) = host.living(p.entity()) else {
        return false;
    };
    living.set_hand_item(host, hand, stack).is_ok_and(|changed| changed)
}

/// Shrink `player`'s held item in `hand` by 1 (no-op in creative).
pub fn consume_one_held(host: &mut dyn ServerHost, player: u128, hand: Hand) -> bool {
    if is_creative(host, player) {
        return true;
    }
    let Some(p) = host.player(player) else {
        return false;
    };
    let Some(living) = host.living(p.entity()) else {
        return false;
    };
    let Some(held) = living.hand_item(host, hand) else {
        return false;
    };
    let left = held.shrink(1);
    living.set_hand_item(host, hand, left).is_ok_and(|changed| changed)
}
