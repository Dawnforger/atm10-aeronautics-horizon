//! Thin helpers bridging pure-Rust Ars Additions rules and Horizon host traits.

use crate::charms::{CharmState, CharmType};
use mod_api::*;

/// Custom item data component storing charm charges / item state.
pub const CHARM_COMPONENT: &str = "ars_additions:charm_data";
pub const XP_JAR_COMPONENT: &str = "ars_additions:xp_jar_data";
pub const MEMORY_COMPONENT: &str = "ars_additions:memory_crystal_data";
pub const DOMINION_COMPONENT: &str = "ars_additions:advanced_dominion_data";
pub const WARP_BIND_COMPONENT: &str = "ars_additions:warp_bind_data";
pub const WAYFINDER_COMPONENT: &str = "ars_additions:wayfinder_data";
pub const RELIQUARY_COMPONENT: &str = "ars_additions:reliquary_data";
pub const HAVERSACK_COMPONENT: &str = "ars_additions:haversack_data";

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// NBT-backed custom data component handle.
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

/// Read an item stack's id string.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Check if a player is carrying a charged charm of `charm` type in their inventory/hands.
/// Returns `Some(slot_index)` if found and enabled (`charges > 0`).
pub fn find_enabled_charm(host: &mut dyn ServerHost, player_uuid: u128, charm: CharmType) -> Option<usize> {
    let entity = host.player(player_uuid)?.entity();
    let items = entity.capability(host, &ENTITY_ITEMS, ())?;
    let target_id = charm.item_id();
    let len = items.size(host);
    for slot in 0..len {
        let Some(res) = items.resource(host, slot) else { continue };
        let Some(stack) = res.to_stack(1) else { continue };
        if item_id(&*host, &stack) != target_id {
            continue;
        }
        let state = read_charm_state(&stack, charm);
        if state.is_enabled() {
            return Some(slot);
        }
    }
    None
}

/// Scan all enabled charms carried by `player_uuid` in one pass.
pub fn scan_enabled_charms(host: &mut dyn ServerHost, player_uuid: u128) -> Vec<CharmType> {
    let mut found = Vec::new();
    let Some(entity) = host.player(player_uuid).map(PlayerRef::entity) else { return found };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else { return found };
    let len = items.size(host);
    for slot in 0..len {
        let Some(res) = items.resource(host, slot) else { continue };
        let Some(stack) = res.to_stack(1) else { continue };
        let id = item_id(&*host, &stack);
        let Some(charm) = CharmType::from_item_id(&id) else { continue };
        if !found.contains(&charm) && read_charm_state(&stack, charm).is_enabled() {
            found.push(charm);
        }
    }
    found
}

/// Read `CharmState` from a stack using custom component or durability damage as source of truth.
pub fn read_charm_state(stack: &ItemStack, charm: CharmType) -> CharmState {
    if let Some(Tag::Compound(c)) = stack.get(&Nbt(CHARM_COMPONENT)) {
        if let Some(Tag::Int(charges)) = c.get(&"charges".into()) {
            return CharmState::with_charges(charm, (*charges).max(0) as u32);
        }
    }
    CharmState::from_damage(charm, stack.damage())
}

/// Write `CharmState` into a stack's custom component and durability damage.
pub fn write_charm_state(stack: &mut ItemStack, state: CharmState) {
    let mut c = Compound::new();
    c.insert("charges".into(), Tag::Int(state.charges as i32));
    c.insert("max_charges".into(), Tag::Int(state.charm.max_charges() as i32));
    let _ = stack.set(&Nbt(CHARM_COMPONENT), Tag::Compound(c));
    let _ = stack.set_damage(state.to_damage());
}

/// Consume 1 charge from the first enabled `charm` carried by `player_uuid`.
/// Returns `true` if a charge was consumed.
pub fn consume_charm(host: &mut dyn ServerHost, player_uuid: u128, charm: CharmType) -> bool {
    let Some(slot) = find_enabled_charm(host, player_uuid, charm) else { return false };
    let Some(entity) = host.player(player_uuid).map(PlayerRef::entity) else { return false };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else { return false };
    let Some(res) = items.resource(host, slot) else { return false };
    let Some(stack) = res.to_stack(1) else { return false };
    let mut state = read_charm_state(&stack, charm);
    if !state.use_charges(1) {
        return false;
    }
    let _ = host.transaction(|host, tx| {
        let mut updated = stack.clone();
        write_charm_state(&mut updated, state);
        let new_res = ItemResource::of(&updated);
        let _ = items.extract(host, tx, slot, &res, 1);
        let _ = items.insert(host, tx, slot, &new_res, 1);
        Ok::<(), ()>(())
    });
    true
}

/// Check if a player is carrying any `xp_jar` item.
pub fn player_has_xp_jar(host: &mut dyn ServerHost, player_uuid: u128) -> Option<(usize, ItemStack)> {
    let entity = host.player(player_uuid)?.entity();
    let items = entity.capability(host, &ENTITY_ITEMS, ())?;
    let len = items.size(host);
    for slot in 0..len {
        let Some(res) = items.resource(host, slot) else { continue };
        let Some(stack) = res.to_stack(1) else { continue };
        if item_id(&*host, &stack) == "ars_additions:xp_jar" {
            return Some((slot, stack));
        }
    }
    None
}

/// Read whether an XP Jar is enabled (defaults to `false` until sneak-toggled).
pub fn xp_jar_enabled(stack: &ItemStack) -> bool {
    match stack.get(&Nbt(XP_JAR_COMPONENT)) {
        Some(Tag::Compound(c)) => matches!(c.get(&"enabled".into()), Some(Tag::Byte(1))),
        _ => false,
    }
}

/// Read an XP Jar's configured filter list.
pub fn xp_jar_filters(stack: &ItemStack) -> Vec<String> {
    match stack.get(&Nbt(XP_JAR_COMPONENT)) {
        Some(Tag::Compound(c)) => match c.get(&"filters".into()) {
            Some(Tag::List(items)) => items
                .iter()
                .filter_map(|t| match t {
                    Tag::String(s) => Some(s.to_string_lossy()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}
