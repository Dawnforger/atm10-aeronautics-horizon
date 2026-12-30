//! Thin helpers bridging Shrink's pure `rules` and Horizon host traits.

use crate::rules;
use mod_api::*;

/// NBT data component wrapper for Horizon's `ItemStack::get`/`set`/`remove`.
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

/// Send a translatable message to a player.
pub fn tell_tr(host: &mut dyn ServerHost, player: u128, key: &str) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::translate(key, Vec::new()));
    }
}

/// Canonical string id of an item stack.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Read an NBT component from a stack.
pub fn get_tag(stack: &ItemStack, key: &'static str) -> Option<Tag> {
    stack.get(&Nbt(key))
}

/// Read the device's configured scale modifier (`shrink:shrinking_device`, default `0.0`).
pub fn device_scale(stack: &ItemStack, cfg: rules::ShrinkConfig) -> f64 {
    let raw = match get_tag(stack, rules::COMPONENT_SCALE) {
        Some(Tag::Double(bits)) => f64::from_bits(bits),
        Some(Tag::Float(bits)) => f64::from(f32::from_bits(bits)),
        Some(Tag::Int(v)) => f64::from(v),
        Some(Tag::Long(v)) => v as f64,
        _ => 0.0,
    };
    cfg.clamp_scale(raw)
}

/// Write the device's configured scale modifier (`shrink:shrinking_device`).
pub fn set_device_scale(stack: &mut ItemStack, scale: f64, cfg: rules::ShrinkConfig) {
    let clamped = cfg.clamp_scale(scale);
    let _ = stack.set(&Nbt(rules::COMPONENT_SCALE), Tag::Double(clamped.to_bits()));
}

/// Read the device's stored energy in RF (`shrink:energy`, default `0`).
pub fn device_energy(stack: &ItemStack, cfg: rules::ShrinkConfig) -> i64 {
    let raw = match get_tag(stack, rules::COMPONENT_ENERGY) {
        Some(Tag::Long(v)) => v,
        Some(Tag::Int(v)) => i64::from(v),
        Some(Tag::Double(bits)) => f64::from_bits(bits) as i64,
        _ => 0,
    };
    cfg.clamp_energy(raw)
}

/// Write the device's stored energy in RF (`shrink:energy`).
pub fn set_device_energy(stack: &mut ItemStack, energy: i64, cfg: rules::ShrinkConfig) {
    let clamped = cfg.clamp_energy(energy);
    let _ = stack.set(&Nbt(rules::COMPONENT_ENERGY), Tag::Long(clamped));
}

/// Read captured entity data `(entity_type_id, stripped_nbt)` from a shrink bottle stack.
pub fn bottle_entity(stack: &ItemStack) -> Option<(String, Compound)> {
    let Tag::Compound(data) = get_tag(stack, rules::COMPONENT_ENTITY_DATA)? else {
        return None;
    };
    let kind = match data.get(&"id".into())? {
        Tag::String(s) => s.to_string_lossy(),
        _ => return None,
    };
    Some((kind, data))
}

/// Read optional custom name stored on a filled shrink bottle (`shrink:entity_name`).
pub fn bottle_custom_name(stack: &ItemStack) -> Option<String> {
    match get_tag(stack, rules::COMPONENT_ENTITY_NAME)? {
        Tag::String(s) => {
            let text = s.to_string_lossy();
            if text.is_empty() { None } else { Some(text) }
        }
        Tag::Compound(map) => match map.get(&"text".into())? {
            Tag::String(s) => {
                let text = s.to_string_lossy();
                if text.is_empty() { None } else { Some(text) }
            }
            _ => None,
        },
        _ => None,
    }
}

/// Strip ignored entity tags per `ShrinkComponentUtils.IGNORED_ENTITY_TAGS`.
pub fn strip_entity_tags(data: &mut Compound) {
    for &key in rules::IGNORED_ENTITY_TAGS {
        data.remove(&key.into());
    }
}

/// Resolve a `PlayerRef`'s `LivingRef`.
pub fn player_living(host: &dyn Host, player: PlayerRef) -> Option<LivingRef> {
    host.living(player.entity())
}

/// Whether `living` has the `minecraft:scale` attribute.
pub fn has_scale_attribute(host: &dyn Host, living: LivingRef) -> bool {
    living.attribute_base(host, rules::SCALE_ATTRIBUTE_ID).is_some()
}

/// Whether `living` currently has any modifier on `minecraft:scale` (matches `ShrinkAPI.isEntityShrunk`).
pub fn is_entity_shrunk(host: &dyn Host, living: LivingRef) -> bool {
    living
        .attribute_modifiers(host, rules::SCALE_ATTRIBUTE_ID)
        .is_some_and(|mods| !mods.is_empty())
}

/// Apply the Shrink permanent `ADD_VALUE` modifier to `living`'s `minecraft:scale`.
pub fn apply_scale_modifier(host: &mut dyn ServerHost, living: LivingRef, scale: f64) -> bool {
    let Ok(id) = Identifier::parse(rules::SCALE_MODIFIER_ID) else {
        return false;
    };
    let modifier = AttributeModifier::new(id, scale, AttributeOperation::AddValue);
    let ok = living.replace_attribute_modifier(
        host,
        rules::SCALE_ATTRIBUTE_ID,
        modifier,
        ModifierLifetime::Permanent,
    );
    if ok {
        living.entity().refresh_dimensions(host);
    }
    ok
}

/// Remove the Shrink modifier from `living`'s `minecraft:scale`.
pub fn remove_scale_modifier(host: &mut dyn ServerHost, living: LivingRef) -> bool {
    let Ok(id) = Identifier::parse(rules::SCALE_MODIFIER_ID) else {
        return false;
    };
    let ok = living.remove_attribute_modifier(host, rules::SCALE_ATTRIBUTE_ID, &id);
    if ok {
        living.entity().refresh_dimensions(host);
    }
    ok
}

/// Outcome of toggling a living entity's `minecraft:scale` modifier with the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleOutcome {
    /// Applied the Shrink modifier and consumed energy (if not creative).
    Applied,
    /// Removed the Shrink modifier and consumed energy (if not creative).
    Removed,
    /// Entity has a `minecraft:scale` modifier, but it is not Shrink's modifier.
    NotOwnedModifier,
    /// Player lacks enough energy to toggle in survival mode.
    NoPower,
    /// Attribute operation failed on the host.
    Failed,
}

/// Toggle `living`'s scale modifier and deduct energy from `stack` if not creative.
pub fn toggle_device_on_living(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    target: LivingRef,
    cfg: rules::ShrinkConfig,
) -> ToggleOutcome {
    let is_creative = player.is_creative(&*host).unwrap_or(false);
    let energy = device_energy(stack, cfg);
    if !cfg.has_power(is_creative, energy) {
        return ToggleOutcome::NoPower;
    }
    let shrunk = is_entity_shrunk(&*host, target);
    let outcome = if shrunk {
        if remove_scale_modifier(host, target) {
            ToggleOutcome::Removed
        } else {
            return ToggleOutcome::NotOwnedModifier;
        }
    } else {
        let scale = device_scale(stack, cfg);
        if apply_scale_modifier(host, target, scale) {
            ToggleOutcome::Applied
        } else {
            return ToggleOutcome::Failed;
        }
    };
    if !is_creative {
        let mut updated = stack.clone();
        let next_energy = cfg.consume_power(false, energy);
        set_device_energy(&mut updated, next_energy, cfg);
        if let Some(p_living) = player_living(&*host, player) {
            let _ = p_living.set_hand_item(host, hand, Some(updated));
        }
    }
    outcome
}

/// Give a stack to a player's inventory, dropping any remainder at their feet.
pub fn give_or_drop(host: &mut dyn ServerHost, player: PlayerRef, stack: ItemStack) {
    let Some(items) = player.entity().capability(host, &ENTITY_ITEMS, ()) else {
        if let Some(living) = player_living(&*host, player) {
            let _ = living.drop(host, stack, false, false);
        }
        return;
    };
    let resource = ItemResource::of(&stack);
    let count = stack.count();
    let went = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    if let Some(leftover) = resource.to_stack(count - went.min(count))
        && let Some(living) = player_living(&*host, player)
    {
        let _ = living.drop(host, leftover, false, false);
    }
}

/// Capture a shrunken living entity into a new `shrink:shrink_bottle` stack.
pub fn capture_entity_into_bottle(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    held_stack: &ItemStack,
    entity_ref: EntityRef,
    kind: &str,
) -> Option<InteractionResult> {
    let living = host.living(entity_ref)?;
    let is_player = kind == "minecraft:player";
    let is_alive = living.alive(&*host).unwrap_or(false);
    let is_shrunk = is_entity_shrunk(&*host, living);
    let in_deny = host.entity_type_in_tag(kind, rules::CAPTURE_DENY_TAG);
    if !rules::can_capture_entity(is_player, is_alive, is_shrunk, in_deny) {
        return None;
    }

    let mut data = entity_ref.nbt(host)?;
    strip_entity_tags(&mut data);
    data.insert("id".into(), Tag::String(kind.into()));

    let custom_name = if entity_ref.custom_name_visible(&*host).unwrap_or(false) {
        entity_ref.custom_name(&*host).ok().flatten()
    } else {
        None
    };

    let bottle_id = Identifier::parse(rules::SHRINK_BOTTLE_ID).ok()?;
    let bottle_key = host.item_key(&bottle_id)?;
    let mut filled = ItemStack::new(bottle_key, 1)?;
    filled
        .set(&Nbt(rules::COMPONENT_ENTITY_DATA), Tag::Compound(data))
        .ok()?;
    filled
        .set(&Nbt(rules::COMPONENT_GLINT_OVERRIDE), Tag::Byte(1))
        .ok()?;
    if let Some(name) = custom_name {
        let plain = host.text_string(&name).unwrap_or_default();
        if !plain.is_empty() {
            let _ = filled.set(
                &Nbt(rules::COMPONENT_ENTITY_NAME),
                Tag::String(plain.as_str().into()),
            );
        }
    }

    let p_living = player_living(&*host, player)?;
    let is_creative = player.is_creative(&*host).unwrap_or(false);
    let old_count = held_stack.count();

    if old_count <= 1 || is_creative {
        if is_creative && old_count > 0 && item_id(&*host, held_stack) == rules::VANILLA_GLASS_BOTTLE_ID {
            give_or_drop(host, player, filled);
        } else if !p_living.set_hand_item(host, hand, Some(filled)).unwrap_or(false) {
            return Some(InteractionResult::Fail);
        }
    } else {
        let remainder = held_stack.clone().shrink(1);
        if !p_living.set_hand_item(host, hand, remainder).unwrap_or(false) {
            return Some(InteractionResult::Fail);
        }
        give_or_drop(host, player, filled);
    }

    if !entity_ref.remove(host, RemovalReason::Killed) {
        let _ = entity_ref.discard(host);
    }
    Some(InteractionResult::Success)
}

/// Release a captured entity from a filled `shrink:shrink_bottle` at `pos + face`.
pub fn release_bottle_entity(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    clicked_pos: [i32; 3],
    face: [i32; 3],
) -> Option<InteractionResult> {
    let (kind, mut data) = bottle_entity(stack)?;
    let target = [
        clicked_pos[0] + face[0],
        clicked_pos[1] + face[1],
        clicked_pos[2] + face[2],
    ];
    let spawn_pos = [
        f64::from(target[0]) + 0.5,
        f64::from(target[1]),
        f64::from(target[2]) + 0.5,
    ];
    for key in ["id", "UUID", "Pos", "Motion"] {
        data.remove(&key.into());
    }
    let dimension = host.dimension();
    let Some(spawned_id) = host.summon(dimension, &kind, spawn_pos, data) else {
        return Some(InteractionResult::Fail);
    };
    if let Some(ent) = host.entity(spawned_id) {
        ent.refresh_dimensions(host);
    }

    let is_creative = player.is_creative(&*host).unwrap_or(false);
    if !is_creative {
        let empty_id = Identifier::parse(rules::VANILLA_GLASS_BOTTLE_ID).ok()?;
        let empty_key = host.item_key(&empty_id)?;
        let empty = ItemStack::new(empty_key, 1)?;
        if let Some(p_living) = player_living(&*host, player) {
            let _ = p_living.set_hand_item(host, hand, Some(empty));
        }
    }
    Some(InteractionResult::Success)
}

/// Find which hand holds a `shrink:shrinking_device` (main hand preferred).
pub fn find_held_device(host: &dyn Host, player: PlayerRef) -> Option<(Hand, ItemStack)> {
    let living = player_living(host, player)?;
    for hand in [Hand::Main, Hand::Off] {
        if let Some(stack) = living.hand_item(host, hand)
            && item_id(host, &stack) == rules::SHRINKING_DEVICE_ID
        {
            return Some((hand, stack));
        }
    }
    None
}
