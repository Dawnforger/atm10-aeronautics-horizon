//! Thin Horizon 0342a42 host helpers bridging pure Aether rules with `mod_api`.

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct RegistryCache {
    items_by_key: HashMap<ItemKey, &'static str>,
    items_by_id: HashMap<&'static str, ItemKey>,
    blocks_by_key: HashMap<BlockKey, &'static str>,
}

static CACHE: OnceLock<RegistryCache> = OnceLock::new();

fn cache(host: &dyn Host) -> &'static RegistryCache {
    CACHE.get_or_init(|| {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let items_by_key: HashMap<ItemKey, &'static str> = host
            .item_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        let items_by_id = items_by_key.iter().map(|(k, id)| (*id, *k)).collect();
        let blocks_by_key: HashMap<BlockKey, &'static str> = host
            .block_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        RegistryCache {
            items_by_key,
            items_by_id,
            blocks_by_key,
        }
    })
}

/// Resolve an item key to its namespaced id (`"aether:ambrosium_shard"`).
pub fn item_name(host: &dyn Host, key: ItemKey) -> &'static str {
    cache(host).items_by_key.get(&key).copied().unwrap_or("")
}

/// Resolve a stack's item id.
pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

/// Resolve a block key to its namespaced id.
pub fn block_name(host: &dyn Host, key: BlockKey) -> &'static str {
    cache(host).blocks_by_key.get(&key).copied().unwrap_or("")
}

/// Resolve a `BlockState` to its base block id (`"aether:holystone"`).
pub fn state_block_id(host: &dyn Host, state: BlockState) -> &'static str {
    block_name(host, state.block())
}

/// Return the namespaced id for a `LevelDimension`.
pub fn dim_id(dim: LevelDimension) -> &'static str {
    dim.key().id()
}

/// Build an item stack by id and count.
pub fn stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let key = cache(host).items_by_id.get(id).copied()?;
    ItemStack::new(key, count)
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Give `stack` into `player`'s inventory using Horizon's `ENTITY_ITEMS` transaction handler.
/// Returns whatever did not fit.
pub fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> Option<ItemStack> {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return Some(stack);
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return Some(stack);
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(count - went.min(count))
}

/// Set a block state by id at `pos`.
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

/// Read the base block id at `pos` in `level`, defaulting to `"minecraft:air"` when missing.
pub fn block_id_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> String {
    level
        .block_state(host, pos)
        .map(|s| block_name(host, s.block()).to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "minecraft:air".to_string())
}

/// Consume one item from a player's hand if possible (unless creative).
pub fn consume_hand_one(host: &mut dyn ServerHost, player: u128, hand: Hand) -> bool {
    let Some(p) = host.player(player) else {
        return false;
    };
    if p.is_creative(host).unwrap_or(false) {
        return true;
    }
    let Some(liv) = host.living(p.entity()) else {
        return false;
    };
    let Some(mut st) = liv.hand_item(host, hand) else {
        return false;
    };
    if st.count() == 0 {
        return false;
    }
    if st.count() == 1 {
        let _ = liv.set_hand_item(host, hand, None);
    } else {
        let _ = st.set_count(st.count() - 1);
        let _ = liv.set_hand_item(host, hand, Some(st));
    }
    true
}
