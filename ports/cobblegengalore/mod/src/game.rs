//! Thin Horizon host glue bridging `rules` and Horizon's world, container, fluid, and player APIs.

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Per-instance registry ID cache (avoids global `OnceLock` leaks across tests and refreshes on miss).
#[derive(Default)]
pub struct RegistryCache {
    items: HashMap<ItemKey, String>,
    item_keys: HashMap<String, ItemKey>,
    blocks: HashMap<BlockKey, String>,
    initialized: bool,
}

impl RegistryCache {
    fn ensure_populated(&mut self, host: &dyn Host) {
        if self.initialized {
            return;
        }
        self.refresh(host);
    }

    fn refresh(&mut self, host: &dyn Host) {
        self.items.clear();
        self.item_keys.clear();
        self.blocks.clear();
        for k in host.item_keys() {
            let id = k.id(host);
            self.item_keys.insert(id.clone(), k);
            self.items.insert(k, id);
        }
        for k in host.block_keys() {
            self.blocks.insert(k, k.id(host));
        }
        self.initialized = true;
    }

    /// Resolve an `ItemKey` to its namespaced ID string.
    pub fn item_name(&mut self, host: &dyn Host, item: ItemKey) -> String {
        self.ensure_populated(host);
        if let Some(id) = self.items.get(&item) {
            return id.clone();
        }
        let id = item.id(host);
        if !id.is_empty() {
            self.item_keys.insert(id.clone(), item);
            self.items.insert(item, id.clone());
        }
        id
    }

    /// Resolve a namespaced ID string to an `ItemKey`.
    pub fn item_key(&mut self, host: &dyn Host, id: &str) -> Option<ItemKey> {
        self.ensure_populated(host);
        if let Some(k) = self.item_keys.get(id).copied() {
            return Some(k);
        }
        self.refresh(host);
        self.item_keys.get(id).copied()
    }

    /// Resolve a `BlockKey` to its namespaced ID string.
    pub fn block_name(&mut self, host: &dyn Host, block: BlockKey) -> String {
        self.ensure_populated(host);
        if let Some(id) = self.blocks.get(&block) {
            return id.clone();
        }
        let id = block.id(host);
        if !id.is_empty() {
            self.blocks.insert(block, id.clone());
        }
        id
    }
}

/// Read the block ID at `pos` (checking a `FLUIDS` capability tank first if present).
///
/// Mirrors Cobblegen Galore's `RecipeHelper.getStateAtPos`: if the neighbor exposes a fluid
/// handler with at least one tank, its slot-0 fluid ID is returned (or `minecraft:air` if the
/// tank is empty), matching `fluid.defaultFluidState().createLegacyBlock()`.
pub fn state_id_at(
    host: &mut dyn ServerHost,
    cache: &Mutex<RegistryCache>,
    level: LevelRef,
    pos: [i32; 3],
    side_towards_gen: Direction,
) -> String {
    if let Some(fluids) = level.capability(host, &FLUIDS, pos, Some(side_towards_gen)) {
        if fluids.size(host) > 0 {
            let amount = fluids.amount(host, 0);
            if amount > 0 {
                if let Some(resource) = fluids.resource(host, 0) {
                    if let Some(fk) = resource.fluid().key() {
                        let fid = fk.id(host);
                        if !fid.is_empty() && fid != "minecraft:empty" {
                            return fid;
                        }
                    }
                }
            }
            return "minecraft:air".to_string();
        }
    }
    let Some(state) = level.block_state(host, pos) else {
        return "minecraft:air".to_string();
    };
    let bname = lock(cache).block_name(host, state.block());
    if bname.is_empty() {
        "minecraft:air".to_string()
    } else {
        bname
    }
}

/// Determine how many buckets of `expected` can be consumed from `pos`.
///
/// For fluid-capability blocks, returns `floor(amount / 1000)` capped at `max_buckets`.
/// For plain in-world blocks/fluids, returns `1` if `max_buckets > 0`.
pub fn available_to_consume(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    side_towards_gen: Direction,
    max_buckets: u32,
) -> u32 {
    if max_buckets == 0 {
        return 0;
    }
    if let Some(fluids) = level.capability(host, &FLUIDS, pos, Some(side_towards_gen)) {
        if fluids.size(host) > 0 {
            let mb = fluids.amount(host, 0);
            let buckets = mb / 1000;
            return buckets.min(max_buckets);
        }
    }
    1
}

/// Consume `buckets` of fluid from a tank or remove an in-world block at `pos`.
///
/// Mirrors `RecipeHelper.consumeFluid`: drains `buckets * 1000` mB from tank 0 when a fluid
/// handler is present; otherwise replaces the neighbor block with `minecraft:air`.
pub fn consume_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    side_towards_gen: Direction,
    buckets: u32,
) -> u32 {
    if buckets == 0 {
        return 0;
    }
    if let Some(fluids) = level.capability(host, &FLUIDS, pos, Some(side_towards_gen)) {
        if fluids.size(host) > 0 {
            let Some(resource) = fluids.resource(host, 0) else {
                return 0;
            };
            let mb = buckets.saturating_mul(1000);
            let drained = host
                .transaction(|host, tx| {
                    Ok::<u32, ()>(fluids.extract(host, tx, 0, &resource, mb))
                })
                .unwrap_or(0);
            return drained / 1000;
        }
    }
    if set_block(host, level, pos, "minecraft:air") {
        1
    } else {
        0
    }
}

/// Push `stack` upward into the block above `gen_pos` via the `ITEMS` capability.
/// Returns whatever did not fit (or `Some(stack)` if there is no container above).
pub fn push_up(
    host: &mut dyn ServerHost,
    level: LevelRef,
    gen_pos: [i32; 3],
    stack: ItemStack,
) -> Option<ItemStack> {
    let above = [gen_pos[0], gen_pos[1] + 1, gen_pos[2]];
    let Some(items) = level.capability(host, &ITEMS, above, Some(Direction::Down)) else {
        return Some(stack);
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let inserted = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    let leftover = count.saturating_sub(inserted.min(count));
    resource.to_stack(leftover)
}

/// Create a plain `ItemStack` of `count` items for `item_id`.
pub fn make_stack(
    host: &dyn Host,
    cache: &Mutex<RegistryCache>,
    item_id: &str,
    count: u32,
) -> Option<ItemStack> {
    if count == 0 {
        return None;
    }
    ItemStack::new(lock(cache).item_key(host, item_id)?, count)
}

/// Read a string tag from a `Compound`.
pub fn nbt_string(nbt: &Compound, key: &str) -> Option<String> {
    match nbt.get(&key.into()) {
        Some(Tag::String(s)) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Read a long tag from a `Compound`.
pub fn nbt_long(nbt: &Compound, key: &str) -> Option<i64> {
    match nbt.get(&key.into()) {
        Some(Tag::Long(v)) => Some(*v),
        Some(Tag::Int(v)) => Some(i64::from(*v)),
        _ => None,
    }
}

/// Convert an outward offset `[dx, 0, dz]` to the opposite `Direction` facing back into the generator.
pub fn opposite_direction(offset: [i32; 3]) -> Direction {
    match offset {
        [0, 0, -1] => Direction::South,
        [0, 0, 1] => Direction::North,
        [1, 0, 0] => Direction::West,
        [-1, 0, 0] => Direction::East,
        [0, -1, 0] => Direction::Up,
        _ => Direction::Down,
    }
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
