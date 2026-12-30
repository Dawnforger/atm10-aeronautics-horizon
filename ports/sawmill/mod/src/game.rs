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

/// Atomically exchange `take_count` of `input_id` for `give_count` of `output_id` in one
/// transaction so partial inventory overflow rolls back BOTH extraction and insertion (no dupes).
pub fn swap_player_item(
    host: &mut dyn ServerHost,
    player: u128,
    input_id: &str,
    take_count: u32,
    output_id: &str,
    give_count: u32,
) -> Result<(), String> {
    if take_count == 0 || give_count == 0 {
        return Err("Invalid craft counts".to_string());
    }
    let Some(entity) = host.player(player).map(PlayerRef::entity) else {
        return Err("Player not found".to_string());
    };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else {
        return Err("Inventory unavailable".to_string());
    };
    let Some(in_key) = item_key(host, input_id) else {
        return Err(format!("Unknown item {input_id}"));
    };
    let Some(out_key) = item_key(host, output_id) else {
        return Err(format!("Unknown item {output_id}"));
    };
    let Some(in_sample) = ItemStack::new(in_key, 1) else {
        return Err(format!("Invalid item {input_id}"));
    };
    let Some(out_sample) = ItemStack::new(out_key, 1) else {
        return Err(format!("Invalid item {output_id}"));
    };
    let in_res = ItemResource::of(&in_sample);
    let out_res = ItemResource::of(&out_sample);

    host.transaction(|host, tx| {
        let mut remaining = take_count;
        let len = items.size(host);
        for slot in 0..len {
            if remaining == 0 {
                break;
            }
            if let Some(cur) = items.resource(host, slot) {
                if cur.item() == in_key {
                    let took = items.extract(host, tx, slot, &in_res, remaining);
                    remaining = remaining.saturating_sub(took);
                }
            }
        }
        if remaining != 0 {
            return Err(format!("Could not consume {take_count}x {input_id}"));
        }
        let inserted = items.insert_any(host, tx, &out_res, give_count);
        if inserted < give_count {
            return Err("Not enough inventory space".to_string());
        }
        Ok(())
    })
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
