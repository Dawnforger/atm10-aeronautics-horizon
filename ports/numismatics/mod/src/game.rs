//! Thin helpers bridging rules and Horizon host traits.
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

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
        let blocks = host
            .block_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        Names {
            items,
            item_keys,
            blocks,
        }
    })
}

/// An item's registry id (`"numismatics:cog"`), or `""` if unknown.
pub fn item_name(host: &dyn Host, item: ItemKey) -> &'static str {
    names(host).items.get(&item).copied().unwrap_or("")
}

/// A stack's registry id.
pub fn stack_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

/// A block's registry id, or `""` for `None`.
pub fn block_name(host: &dyn Host, block: Option<BlockKey>) -> &'static str {
    block.and_then(|b| names(host).blocks.get(&b).copied()).unwrap_or("")
}

/// Construct a plain `ItemStack` by registry id.
pub fn stack(host: &dyn Host, item_id: &str, count: u32) -> Option<ItemStack> {
    if count == 0 {
        return None;
    }
    let key = names(host).item_keys.get(item_id).copied()?;
    ItemStack::new(key, count)
}

/// Opaque NBT component accessor for Numismatics' custom item data components.
pub struct NbtComponent(pub &'static str);

impl Component for NbtComponent {
    type Value = Tag;

    fn id(&self) -> &str {
        self.0
    }

    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// Read a string component from an `ItemStack`.
pub fn get_string_component(stack: &ItemStack, id: &'static str) -> Option<String> {
    match stack.get(&NbtComponent(id))? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Write a string component onto an `ItemStack`.
pub fn set_string_component(stack: &mut ItemStack, id: &'static str, value: impl AsRef<str>) {
    let _ = stack.set(&NbtComponent(id), Tag::String(value.as_ref().into()));
}

/// Remove a component from an `ItemStack`.
pub fn remove_component(stack: &mut ItemStack, id: &'static str) {
    let _ = stack.remove(&NbtComponent(id));
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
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

/// Give `stack` to `player`'s inventory via `ENTITY_ITEMS` transaction. Returns leftover stack.
pub fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> Option<ItemStack> {
    let entity = host.player(player).map(PlayerRef::entity)?;
    let items = entity.capability(host, &ENTITY_ITEMS, ())?;
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    resource.to_stack(count - went.min(count))
}

/// Remove up to `count` of `item_id` from `player`'s inventory. Returns how many were actually removed.
pub fn take(host: &mut dyn ServerHost, player: u128, item_id: &str, count: u32) -> u32 {
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return 0;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return 0;
    };
    let Some(sample) = stack(host, item_id, 1) else {
        return 0;
    };
    let resource = ItemResource::of(&sample);
    host.transaction(|host, tx| Ok::<u32, ()>(items.extract_any(host, tx, &resource, count)))
        .unwrap_or(0)
}

/// Count how many of `item_id` a player holds in their inventory.
pub fn count_item(host: &dyn Host, player: u128, item_id: &str) -> u32 {
    let Some(p) = host.player(player) else {
        return 0;
    };
    let Some(inv) = p.inventory(host) else {
        return 0;
    };
    inv.iter()
        .filter(|s| stack_id(host, s) == item_id)
        .map(ItemStack::count)
        .sum()
}

/// Consume `count` from the player's `hand` (unless in creative mode). Returns whether successful.
pub fn consume_hand(host: &mut dyn ServerHost, player: u128, hand: Hand, count: u32) -> bool {
    let Some(p) = host.player(player) else {
        return false;
    };
    let is_creative = p.is_creative(host) == Some(true);
    let Some(living) = host.living(p.entity()) else {
        return false;
    };
    let Some(held) = living.hand_item(host, hand) else {
        return false;
    };
    if held.count() < count {
        return false;
    }
    if is_creative {
        return true;
    }
    let left = held.shrink(count);
    living.set_hand_item(host, hand, left).is_ok()
}

/// Replace the stack in `player`'s `hand`.
pub fn set_hand(host: &mut dyn ServerHost, player: u128, hand: Hand, stack: Option<ItemStack>) -> bool {
    let Some(p) = host.player(player) else {
        return false;
    };
    let Some(living) = host.living(p.entity()) else {
        return false;
    };
    living.set_hand_item(host, hand, stack).is_ok()
}

/// Check if a player is currently sneaking.
pub fn is_sneaking(host: &dyn Host, player: u128) -> bool {
    host.player(player)
        .and_then(|p| p.entity().is_shift_key_down(host))
        == Some(true)
}
