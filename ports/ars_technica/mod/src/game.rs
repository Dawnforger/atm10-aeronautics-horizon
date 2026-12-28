//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules;
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex, recovering cleanly from poisoning.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Return the namespaced id of an `ItemStack`.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Return the namespaced id of the item held in `player`'s `hand`.
pub fn held_item_id(host: &dyn Host, player: PlayerRef, hand: Hand) -> String {
    host.living(player.entity())
        .and_then(|l| l.hand_item(host, hand))
        .map(|s| item_id(host, &s))
        .unwrap_or_default()
}

/// Return whether `player` is currently holding sneak (`isSecondaryUseActive`).
pub fn is_sneaking(host: &dyn Host, player: PlayerRef) -> bool {
    player.entity().is_shift_key_down(host).unwrap_or(false)
}

/// Count how many Ars Technica armor pieces appear in a player's 41-slot inventory snapshot
/// (`player_inventory_changed` armor slots `36..40`: feet, legs, chest, head).
pub fn count_armor_in_slots(host: &dyn Host, stacks: &[Option<ItemStack>]) -> usize {
    let Some(armor_slots) = stacks.get(36..40) else {
        return 0;
    };
    armor_slots
        .iter()
        .flatten()
        .filter(|stack| stack.count() > 0 && rules::is_technica_armor(&item_id(host, stack)))
        .count()
}

/// Count how many Ars Technica armor pieces a living entity is currently wearing.
#[allow(dead_code)]
pub fn count_worn_technica_armor(host: &dyn Host, entity: EntityRef) -> usize {
    let Some(living) = host.living(entity) else {
        return 0;
    };
    const SLOTS: [EquipmentSlot; 4] = [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
    ];
    let mut count = 0usize;
    for slot in SLOTS {
        if let Some(stack) = living.equipment(host, slot)
            && stack.count() > 0
            && rules::is_technica_armor(&item_id(host, &stack))
        {
            count += 1;
        }
    }
    count
}

/// Consume 1 item from `player`'s `hand` if not in creative mode.
pub fn consume_one(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: &ItemStack) {
    if player.is_creative(host).unwrap_or(false) {
        return;
    }
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let _ = living.set_hand_item(host, hand, stack.clone().shrink(1));
}
