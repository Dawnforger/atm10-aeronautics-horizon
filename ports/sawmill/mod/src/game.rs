//! Thin helpers bridging pure `rules` and Horizon host traits.

use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex, recovering cleanly from poison.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Resolve a single `ItemKey` by namespaced id.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    host.item_keys().into_iter().find(|k| k.id(host) == id)
}

/// Create a plain `ItemStack` of `count` items if `id` exists in the host registries.
pub fn stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let key = item_key(host, id)?;
    ItemStack::new(key, count.max(1))
}

/// Create a display icon stack with a custom literal name (for menu buttons).
pub fn icon(host: &dyn Host, id: &str, count: u32, label: &str) -> Option<ItemStack> {
    let mut s = stack(host, id, count)?;
    let _ = s.set_display(host, Some(&Text::literal(label.to_string())), &[]);
    Some(s)
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Play a sound at `pos` (falls back gracefully if the sound event is missing).
pub fn play_sound(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    sound: &str,
    volume: f32,
    pitch: f32,
) {
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ];
    let dim = host.dimension().to_string();
    if let Some(level) = host.level(&dim) {
        let _ = level.play_sound(host, sound, at, SoundSource::Blocks, volume, pitch);
    }
}

/// Count how many items matching `item_id` a player holds in their inventory.
pub fn count_player_item(host: &dyn Host, player: u128, item_id: &str) -> usize {
    let Some(p) = host.player(player) else {
        return 0;
    };
    let Some(inv) = p.inventory(host) else {
        return 0;
    };
    inv.iter()
        .filter(|s| s.item().id(host) == item_id)
        .map(|s| s.count() as usize)
        .sum()
}

/// Consume exactly `amount` of `item_id` from `player`'s inventory using a transaction.
/// Returns `true` if the full amount was extracted, or `false` (leaving inventory unchanged).
pub fn take_player_item(
    host: &mut dyn ServerHost,
    player: u128,
    item_id: &str,
    amount: u32,
) -> bool {
    if amount == 0 {
        return true;
    }
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return false;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return false;
    };
    let Some(key) = item_key(host, item_id) else {
        return false;
    };
    let Some(sample) = ItemStack::new(key, 1) else {
        return false;
    };
    let resource = ItemResource::of(&sample);
    host.transaction(|host, tx| {
        let mut remaining = amount;
        let len = items.size(host);
        for slot in 0..len {
            if remaining == 0 {
                break;
            }
            if let Some(cur) = items.resource(host, slot) {
                if cur.item() == key {
                    let took = items.extract(host, tx, slot, &resource, remaining);
                    remaining = remaining.saturating_sub(took);
                }
            }
        }
        if remaining == 0 {
            Ok(())
        } else {
            Err(())
        }
    })
    .is_ok()
}

/// Give `item_id` x `count` to `player`'s inventory, returning the leftover count that did not fit.
pub fn give_player_item(
    host: &mut dyn ServerHost,
    player: u128,
    item_id: &str,
    count: u32,
) -> u32 {
    if count == 0 {
        return 0;
    }
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return count;
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return count;
    };
    let Some(sample) = stack(host, item_id, 1) else {
        return count;
    };
    let resource = ItemResource::of(&sample);
    let inserted = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    count.saturating_sub(inserted)
}

/// Check if a player's inventory contains any item matching a sawmill input recipe.
pub fn first_sawable_input<'a>(
    host: &dyn Host,
    player: u128,
    catalog: &'a [crate::rules::WoodcuttingRecipe],
) -> Option<String> {
    let p = host.player(player)?;
    let inv = p.inventory(host)?;
    for s in inv {
        let id = s.item().id(host);
        if catalog.iter().any(|r| r.input == id) {
            return Some(id);
        }
    }
    None
}
