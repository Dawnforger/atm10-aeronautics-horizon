//! Thin helpers bridging `rules` and Horizon 0342a42 host traits.

use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock helper resilient to poisoned mutexes.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Return the namespaced id of a stack's item (`minecraft:stone`).
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Return the namespaced id of a block key (`livingthings:ostrich_nest`).
pub fn block_id(host: &dyn Host, block: BlockKey) -> String {
    block.id(host)
}

/// Build an `ItemStack` of `count` of `id`.
pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let parsed = Identifier::parse(id).ok()?;
    let key = host.item_key(&parsed)?;
    ItemStack::new(key, count)
}

/// Check whether `stack` has a positive level of `enchantment` (e.g. `"minecraft:silk_touch"`).
pub fn has_enchantment(stack: &ItemStack, enchantment: &str) -> bool {
    stack
        .enchantments()
        .iter()
        .any(|(id, lvl)| id == enchantment && *lvl > 0)
}

/// Give `stack` to `player` through `ENTITY_ITEMS`; drops anything that didn't fit at `fallback_pos`.
pub fn give_or_drop(host: &mut dyn ServerHost, player: u128, stack: ItemStack, fallback_pos: [i32; 3]) {
    let count = stack.count();
    let resource = ItemResource::of(&stack);
    let inserted = host
        .player(player)
        .map(PlayerRef::entity)
        .and_then(|entity| entity.capability(host, &ENTITY_ITEMS, ()))
        .and_then(|items| {
            host.transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
                .ok()
        })
        .unwrap_or(0);
    let left = count.saturating_sub(inserted);
    if left > 0
        && let Some(rem) = resource.to_stack(left)
    {
        let dimension = host.dimension();
        let at = [
            f64::from(fallback_pos[0]) + 0.5,
            f64::from(fallback_pos[1]) + 0.5,
            f64::from(fallback_pos[2]) + 0.5,
        ];
        spawn_item(host, dimension, &rem, at);
    }
}

/// Spawn a dropped item entity at `at` in `dimension`.
pub fn spawn_item(host: &mut dyn ServerHost, dimension: &str, stack: &ItemStack, at: [f64; 3]) -> Option<u32> {
    let item_nbt = stack.to_nbt(host)?;
    let mut nbt = Compound::new();
    nbt.insert("Item".into(), Tag::Compound(item_nbt));
    nbt.insert("PickupDelay".into(), Tag::Short(10));
    host.summon(dimension, "minecraft:item", at, nbt)
}

/// Summon an entity of `kind` at `at` in `dimension` with optional NBT.
pub fn summon(host: &mut dyn ServerHost, dimension: &str, kind: &str, at: [f64; 3], nbt: Compound) -> Option<u32> {
    host.summon(dimension, kind, at, nbt)
}

/// Consume 1 item from `player`'s `hand` (unless creative mode).
pub fn consume_one(host: &mut dyn ServerHost, player: u128, hand: Hand) -> bool {
    let Some(p) = host.player(player) else { return false };
    let Some(living) = host.living(p.entity()) else { return false };
    let Some(held) = living.hand_item(host, hand) else {
        return false;
    };
    if p.is_creative(host) == Some(true) {
        return true;
    }
    living.set_hand_item(host, hand, held.shrink(1)).is_ok()
}

/// Build an `ItemDrop` positioned at the center of `pos`.
pub fn block_item_drop(stack: ItemStack, pos: [i32; 3]) -> ItemDrop {
    ItemDrop::new(
        stack,
        [
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 0.5,
            f64::from(pos[2]) + 0.5,
        ],
        [0.0, 0.2, 0.0],
        10,
    )
}

/// Build a named, enchanted `ItemStack` using MC 26.4.1 component format.
pub fn build_named_enchanted_stack(
    host: &dyn Host,
    item_id: &str,
    custom_name: &str,
    enchantments: &[(&str, i32)],
) -> Option<ItemStack> {
    let mut stack = make_stack(host, item_id, 1)?;
    let mut patch = Compound::new();
    let mut name_comp = Compound::new();
    name_comp.insert("text".into(), Tag::String(custom_name.into()));
    patch.insert("minecraft:custom_name".into(), Tag::Compound(name_comp));
    if !enchantments.is_empty() {
        let mut ench_comp = Compound::new();
        for &(id, lvl) in enchantments {
            ench_comp.insert(id.into(), Tag::Int(lvl));
        }
        patch.insert("minecraft:enchantments".into(), Tag::Compound(ench_comp));
    }
    let _ = stack.apply_components(&patch);
    Some(stack)
}
