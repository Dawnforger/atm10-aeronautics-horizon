//! Thin helpers bridging pure `rules` and Horizon host traits.

use crate::rules::{
    self, CardConfig, CardKind, FuzzyMode, COMP_BLOCK_PICKER_AMOUNT, COMP_FILTER_CONFIG,
    COMP_SELECTED_CURIO_SLOTS, COMP_SELECTED_INVENTORY_SLOTS, SELECTED_INVENTORY_SLOT_COUNT,
};
use mod_api::*;

/// NBT component wrapper matching Occultism's pattern for mod-owned `DataComponentType`s.
pub struct Nbt(pub &'static str);

impl Component for Nbt {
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

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Return the namespaced item ID for a stack (e.g. `"ae2importexportcard:import_card"`).
pub fn stack_item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Look up an [`ItemKey`] by namespaced ID.
pub fn item_key(host: &dyn Host, id: &str) -> Option<ItemKey> {
    let ident = Identifier::parse(id).ok()?;
    host.item_key(&ident)
}

/// Construct a plain `ItemStack` by namespaced ID and count.
pub fn make_stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let key = item_key(host, id)?;
    ItemStack::new(key, count)
}

/// Compute a deterministic signature of stack components (excluding durability/count) for filter matching.
pub fn stack_filter_key(host: &dyn Host, stack: &ItemStack) -> rules::FilterKey {
    let sig = stack
        .components()
        .map(|c| format!("{:?}", c.as_nbt()))
        .unwrap_or_default();
    rules::FilterKey {
        item_id: stack_item_id(host, stack),
        damage: stack.damage() as i32,
        max_damage: host.max_damage(stack.item()).unwrap_or(0) as i32,
        components_sig: sig,
    }
}

/// Read a [`CardConfig`] from the four mod-owned data components on `stack`.
pub fn read_card_config(stack: &ItemStack) -> CardConfig {
    let mut cfg = CardConfig::default();

    if let Some(Tag::Compound(tag)) = stack.get(&Nbt(COMP_FILTER_CONFIG)) {
        if let Some(Tag::String(s)) = tag.get(&"filters".into()) {
            cfg.filters = CardConfig::decode_filters(&s.to_string_lossy());
        }
        if let Some(Tag::String(s)) = tag.get(&"upgrades".into()) {
            cfg.upgrades = rules::CardUpgrades::decode(&s.to_string_lossy());
        }
        if let Some(Tag::String(s)) = tag.get(&"fuzzy_mode".into()) {
            if let Some(fm) = FuzzyMode::parse(&s.to_string_lossy()) {
                cfg.fuzzy_mode = fm;
            }
        }
    }

    if let Some(Tag::String(s)) = stack.get(&Nbt(COMP_SELECTED_INVENTORY_SLOTS)) {
        for (i, part) in s.to_string_lossy().split(',').enumerate() {
            if i >= SELECTED_INVENTORY_SLOT_COUNT {
                break;
            }
            if let Ok(v) = part.trim().parse::<i32>() {
                cfg.selected_inventory_slots[i] = v.clamp(0, rules::BLOCK_PICKER_MAX_AMOUNT);
            }
        }
    }

    if let Some(Tag::String(s)) = stack.get(&Nbt(COMP_SELECTED_CURIO_SLOTS)) {
        cfg.selected_curio_slots = CardConfig::decode_curio_slots(&s.to_string_lossy());
    }

    if let Some(Tag::Int(n)) = stack.get(&Nbt(COMP_BLOCK_PICKER_AMOUNT)) {
        cfg.block_picker_amount = rules::clamp_block_picker_amount(n);
    }

    cfg
}

/// Write a [`CardConfig`] onto `stack` using the four upstream data component IDs.
pub fn write_card_config(stack: &mut ItemStack, cfg: &CardConfig) {
    let mut filter_tag = Compound::new();
    filter_tag.insert("filters".into(), Tag::String(cfg.encode_filters().as_str().into()));
    filter_tag.insert("upgrades".into(), Tag::String(cfg.upgrades.encode().as_str().into()));
    filter_tag.insert("fuzzy_mode".into(), Tag::String(cfg.fuzzy_mode.as_str().into()));
    let _ = stack.set(&Nbt(COMP_FILTER_CONFIG), Tag::Compound(filter_tag));

    let slots_encoded = cfg
        .selected_inventory_slots
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let _ = stack.set(&Nbt(COMP_SELECTED_INVENTORY_SLOTS), Tag::String(slots_encoded.as_str().into()));

    let curio_encoded = cfg.encode_curio_slots();
    // Always write (even when empty) so clearing the last curio slot overwrites stale data.
    let _ = stack.set(
        &Nbt(COMP_SELECTED_CURIO_SLOTS),
        Tag::String(curio_encoded.as_str().into()),
    );

    let _ = stack.set(
        &Nbt(COMP_BLOCK_PICKER_AMOUNT),
        Tag::Int(rules::clamp_block_picker_amount(cfg.block_picker_amount)),
    );
}

/// Find the first slot holding a card of `wanted` (if `Some`) or any card (if `None`),
/// preferring the player's selected hotbar slot, then offhand (40), then ascending slot order.
pub fn find_card_slot(host: &dyn Host, player: PlayerRef, wanted: Option<CardKind>) -> Option<(u32, CardKind, ItemStack)> {
    let slots = player.inventory_slots(host)?;
    let selected = player.selected_slot(host).map(|s| s as u32);

    let matches = |stack: &ItemStack| -> Option<CardKind> {
        let id = stack_item_id(host, stack);
        let kind = CardKind::from_item_id(&id)?;
        match wanted {
            None => Some(kind),
            Some(w) if w == kind => Some(kind),
            Some(_) => None,
        }
    };

    if let Some(sel) = selected {
        if let Some((_, st)) = slots.iter().find(|(idx, _)| *idx == sel) {
            if let Some(kind) = matches(st) {
                return Some((sel, kind, st.clone()));
            }
        }
    }
    if let Some((_, st)) = slots.iter().find(|(idx, _)| *idx == 40) {
        if let Some(kind) = matches(st) {
            return Some((40, kind, st.clone()));
        }
    }
    for (idx, st) in &slots {
        if let Some(kind) = matches(st) {
            return Some((*idx, kind, st.clone()));
        }
    }
    None
}

/// Find the first empty main-inventory slot (`0..36`).
pub fn find_free_main_slot(slots: &[(u32, ItemStack)]) -> Option<u32> {
    (0..rules::PLAYER_MAIN_SLOT_COUNT as u32).find(|i| !slots.iter().any(|(idx, _)| idx == i))
}

/// Check whether `item_id` already exists anywhere in the player's inventory (mirrors upstream
/// `BlockPickerHandler.contains`, scanning all slots including armor and offhand).
pub fn inventory_contains_item(host: &dyn Host, slots: &[(u32, ItemStack)], item_id: &str) -> bool {
    slots
        .iter()
        .any(|(_, st)| stack_item_id(host, st) == item_id)
}
