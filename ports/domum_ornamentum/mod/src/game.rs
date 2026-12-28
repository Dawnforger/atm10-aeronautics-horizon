//! Thin helpers bridging pure rules and Horizon host traits.

use crate::rules::{TEXTURE_DATA_KEY, VARIANT_DATA_KEY};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// Acquire a mutex guard even if a previous holder panicked.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Cached bidirectional registry name map (valid for the lifetime of the game process).
struct Names {
    items: HashMap<ItemKey, &'static str>,
    item_keys: HashMap<&'static str, ItemKey>,
    #[allow(dead_code)]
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

/// Look up an item's canonical id string.
pub fn item_name(host: &dyn Host, item: ItemKey) -> &'static str {
    names(host).items.get(&item).copied().unwrap_or("")
}

/// Look up an item's id from a stack.
pub fn stack_item_id(host: &dyn Host, stack: &ItemStack) -> &'static str {
    item_name(host, stack.item())
}

/// Look up an item key by canonical id string.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    names(host).item_keys.get(id).copied()
}

/// Create an item stack of `count` plain items by canonical id.
pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    ItemStack::new(item_key(host, id)?, count)
}

/// Typed NBT component wrapper for `domum_ornamentum:texture_data` and `domum_ornamentum:variant`.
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

/// Attach encoded texture data and optional variant name to an item stack.
pub fn apply_do_components(stack: &mut ItemStack, texture_encoded: &str, variant: Option<&str>) {
    if !texture_encoded.is_empty() {
        let _ = stack.set(
            &NbtComponent(TEXTURE_DATA_KEY),
            Tag::String(texture_encoded.into()),
        );
    }
    if let Some(v) = variant {
        let _ = stack.set(&NbtComponent(VARIANT_DATA_KEY), Tag::String(v.into()));
    }
}

/// Read encoded texture data from an item stack, if present.
pub fn read_texture_data(stack: &ItemStack) -> Option<String> {
    match stack.get(&NbtComponent(TEXTURE_DATA_KEY))? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Read variant string from an item stack, if present.
pub fn read_variant(stack: &ItemStack) -> Option<String> {
    match stack.get(&NbtComponent(VARIANT_DATA_KEY))? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Give `stack` to a player via `ENTITY_ITEMS` transaction. Returns leftover items that didn't fit.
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

/// Count how many items matching `item_id` a player carries across inventory slots.
pub fn count_item(host: &mut dyn ServerHost, player: u128, item_id: &str) -> u32 {
    let Some(target) = item_key(host, item_id) else {
        return 0;
    };
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return 0;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return 0;
    };
    let mut total = 0u32;
    let size = items.size(host);
    for slot in 0..size {
        if let Some(res) = items.resource(host, slot)
            && res.item() == target
        {
            total = total.saturating_add(items.amount(host, slot));
        }
    }
    total
}

/// Extract up to `count` of `item_id` from a player's inventory in one transaction.
/// Returns `true` if the full amount was removed (or skipped in creative mode).
pub fn take_item(host: &mut dyn ServerHost, player: u128, item_id: &str, count: u32) -> bool {
    if host.player(player).and_then(|p| p.is_creative(host)) == Some(true) {
        return true;
    }
    if count == 0 {
        return true;
    }
    let Some(target) = item_key(host, item_id) else {
        return false;
    };
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return false;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return false;
    };
    let size = items.size(host);
    let result = host.transaction(|host, tx| {
        let mut remaining = count;
        for slot in 0..size {
            if remaining == 0 {
                break;
            }
            if let Some(res) = items.resource(host, slot)
                && res.item() == target
            {
                let got = items.extract(host, tx, slot, &res, remaining);
                remaining = remaining.saturating_sub(got);
            }
        }
        if remaining == 0 {
            Ok(())
        } else {
            Err(())
        }
    });
    result.is_ok()
}

/// Return the canonical item id held in `hand` by `player`, if non-empty.
pub fn held_item_id(host: &dyn ServerHost, player: u128, hand: Hand) -> Option<&'static str> {
    let entity = host.player(player)?.entity();
    let living = host.living(entity)?;
    let stack = living.hand_item(host, hand)?;
    let id = stack_item_id(host, &stack);
    (!id.is_empty()).then_some(id)
}

/// Check whether a block id exists in the host registry.
pub fn block_exists(host: &dyn Host, block_id: &str) -> bool {
    host.block_state_id(block_id).is_some()
}

/// Check whether `block_id` belongs to block tag `tag` (returns `None` when tag tables are unavailable).
pub fn block_in_tag(host: &dyn Host, block_id: &str, tag: &str) -> Option<bool> {
    let entry = host.registry_entry("minecraft:block", block_id)?;
    host.registry_entry_in_tag(&entry, tag)
}
