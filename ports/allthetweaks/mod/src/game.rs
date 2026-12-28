//! Thin helpers bridging `rules.rs` and Horizon host traits.
use mod_api::*;

use crate::rules;

/// Read the canonical item id held in the player's currently selected hotbar slot.
pub fn selected_item_id(host: &dyn Host, player: PlayerRef) -> Option<String> {
    let slot = player.selected_slot(host)?;
    let slots = player.inventory_slots(host)?;
    let (_, stack) = slots.into_iter().find(|(idx, _)| *idx as usize == slot)?;
    Some(stack.item().id(host))
}

/// Apply vanilla `minecraft:wither` (200 ticks, amplifier 0) matching `WitherCompass.inventoryTick`.
pub fn apply_wither_compass_effect(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let Some(wither) = host.effect_key(rules::WITHER_EFFECT_ID) else {
        return false;
    };
    let Some(living) = host.living(EntityRef::from(player)) else {
        return false;
    };
    let effect = ActiveEffect::new(
        wither,
        rules::WITHER_DURATION_TICKS,
        rules::WITHER_AMPLIFIER,
        false,
        true,
        true,
    );
    living.add_effect(host, &effect)
}
