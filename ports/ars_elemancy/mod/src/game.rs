//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules::{self, ElemancyItem, EnvironmentalState, ItemKind};
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: PlayerRef, text: impl Into<String>) {
    let _ = player.tell(host, Text::literal(text.into()));
}

/// Give `count` of `item_id` to `player`. Returns true if the stack was accepted.
pub fn give_item(host: &mut dyn ServerHost, player: PlayerRef, item_id: &str, count: u32) -> bool {
    let Some(ident) = Identifier::parse_namespaced(item_id) else {
        return false;
    };
    let Some(key) = host.item_key(&ident) else {
        return false;
    };
    let Some(stack) = ItemStack::new(key, count) else {
        return false;
    };
    player.give_stack(host, stack).is_ok()
}

/// Look up the `ElemancyItem` for a stack using the `ItemKey -> ElemancyItem` table
/// populated during `Hooks::register`.
pub fn lookup_item(item_map: &HashMap<ItemKey, ElemancyItem>, stack: &ItemStack) -> Option<ElemancyItem> {
    item_map.get(&stack.item()).copied()
}

/// Read all worn Ars Elemancy armor pieces from a living entity's 4 armor slots.
pub fn read_worn_armor(
    host: &dyn Host,
    living: LivingRef,
    item_map: &HashMap<ItemKey, ElemancyItem>,
) -> Vec<ElemancyItem> {
    let slots = [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
    ];
    let mut out = Vec::with_capacity(4);
    for slot in slots {
        if let Some(stack) = living.equipment(host, slot) {
            if let Some(def) = lookup_item(item_map, &stack) {
                if matches!(def.kind, ItemKind::Armor { .. }) {
                    out.push(def);
                }
            }
        }
    }
    out
}

/// Read the active Elemancy focus carried in mainhand or offhand (Curios slot fallback).
pub fn read_active_focus(
    host: &dyn Host,
    living: LivingRef,
    item_map: &HashMap<ItemKey, ElemancyItem>,
) -> Option<ElemancyItem> {
    for slot in [EquipmentSlot::OffHand, EquipmentSlot::MainHand] {
        if let Some(stack) = living.equipment(host, slot) {
            if let Some(def) = lookup_item(item_map, &stack) {
                if matches!(def.kind, ItemKind::Focus) {
                    return Some(def);
                }
            }
        }
    }
    None
}

/// Sample the player's current environmental conditions for `focus_environmental_effects`.
pub fn sample_environment(host: &dyn Host, player: PlayerRef) -> EnvironmentalState {
    let ent = player.entity();
    let pos = ent.position(host).unwrap_or([0.0, 64.0, 0.0]);
    let block_pos = [
        pos[0].floor() as i32,
        pos[1].floor() as i32,
        pos[2].floor() as i32,
    ];
    let in_water = ent.is_in_water(host).unwrap_or(false);
    let under_water = ent.is_under_water(host).unwrap_or(false);
    let sprinting = ent.is_sprinting(host).unwrap_or(false);
    let raining_here = player
        .level(host)
        .and_then(|lvl| lvl.is_raining_at(host, block_pos))
        .unwrap_or(false);
    EnvironmentalState {
        on_fire: ent.is_on_fire(host).unwrap_or(false),
        in_lava: ent.is_in_lava(host).unwrap_or(false),
        in_water_or_rain: in_water || raining_here,
        is_swimming: under_water && sprinting,
        is_shocked: false,
        pos_y: pos[1],
    }
}

/// Apply a vanilla fallback `ActiveEffect` onto `living`.
pub fn apply_effect(
    host: &mut dyn ServerHost,
    living: LivingRef,
    effect_id: &str,
    duration_ticks: i32,
    amplifier: u32,
) -> bool {
    let Some(key) = host.effect_key(effect_id) else {
        return false;
    };
    let eff = ActiveEffect::new(key, duration_ticks, amplifier as i32, true, false, true);
    living.add_effect(host, &eff)
}

/// Format a concise summary of a player's worn elemental stats.
pub fn format_stats(stats: rules::ElementalStats, mana: &rules::PlayerManaState) -> String {
    let mut parts = Vec::with_capacity(4);
    for elem in rules::BaseElement::ALL {
        let d = stats.defense_for(elem);
        let p = stats.power_for(elem);
        parts.push(format!("{}: {:+.1} def / {:+.1} pwr", elem.id(), d, p));
    }
    format!(
        "Mana {:.0}/{:.0} (+{:.1}/s) | {}",
        mana.current,
        mana.max,
        mana.regen_per_second,
        parts.join(", ")
    )
}
