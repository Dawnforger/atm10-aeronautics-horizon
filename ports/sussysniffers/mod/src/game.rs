//! Thin Horizon host bridge helpers for Sussy Sniffers.

use crate::rules::{
    self, BiomeFlags, SNIFFER_ENTITY_ID, SnifferData, SnifferVariant, SCALE_ATTRIBUTE_ID,
    TAME_ITEM_TAG, VARIANT_SCALE_MODIFIER_ID,
};
use mod_api::*;

/// Off-hand inventory slot index in player inventory (`PlayerInventory::OFFHAND_SLOT`).
pub const OFFHAND_SLOT: u32 = 40;

/// Inventory slot index corresponding to `hand` for `player`.
pub fn hand_slot(host: &dyn Host, player: PlayerRef, hand: Hand) -> Option<u32> {
    match hand {
        Hand::Main => player.selected_slot(host).map(|s| s as u32),
        Hand::Off => Some(OFFHAND_SLOT),
    }
}

/// Resolve a block's string id at `pos` in `level`.
pub fn block_id_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    let full = host.block_state_string(state)?;
    Some(full.split('[').next().unwrap_or(&full).to_owned())
}

/// Query biome id and upstream biome tag flags (`#c:is_lush`, `#minecraft:is_nether`, `#minecraft:is_end`).
pub fn biome_and_flags(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> (String, BiomeFlags) {
    let biome = level
        .biome_at(host, pos)
        .unwrap_or_else(|| "minecraft:plains".to_string());
    let flags = BiomeFlags {
        is_lush: level.biome_in_tag(host, &biome, "c:is_lush").unwrap_or(false),
        is_nether: level
            .biome_in_tag(host, &biome, "minecraft:is_nether")
            .unwrap_or(false),
        is_end: level
            .biome_in_tag(host, &biome, "minecraft:is_end")
            .unwrap_or(false),
    };
    (biome, flags)
}

/// Check whether `stack` is in `#sussysniffers:sniffer_tame` (with clean-room default fallback).
pub fn is_tame_item_stack(host: &dyn Host, stack: &ItemStack) -> bool {
    let item_id = stack.item().id(host);
    if let Ok(tag_ident) = Identifier::parse(TAME_ITEM_TAG)
        && let Some(tag_key) = host.tags().key(&tag_ident)
        && let Some(in_tag) = host.tags().is_in_tag(stack.item(), tag_key)
    {
        return in_tag;
    }
    rules::is_default_tame_item(&item_id)
}

/// Read persisted `SnifferData` from an entity's tags.
pub fn read_sniffer_data(host: &dyn Host, entity: EntityRef) -> (SnifferData, bool) {
    let tags = entity.tags(host).unwrap_or_default();
    SnifferData::from_tags(&tags)
}

/// Persist `SnifferData` tags onto `entity`, replacing any prior variant/owner tags.
pub fn write_sniffer_data(host: &mut dyn ServerHost, entity: EntityRef, data: SnifferData) {
    let existing = entity.tags(host).unwrap_or_default();
    for tag in &existing {
        if tag.starts_with(rules::TAG_VARIANT_PREFIX)
            || tag.starts_with(rules::TAG_OWNER_PREFIX)
            || tag == rules::TAG_SADDLED
        {
            let _ = entity.remove_tag(host, tag);
        }
    }
    for tag in data.to_tags() {
        let _ = entity.add_tag(host, &tag);
    }

    // Mirror upstream MixinSniffer NBT keys (`variant`, `owner`, `isSaddled`) on the entity
    // for compatibility with save inspection and debugging tools.
    let mut nbt = Compound::new();
    nbt.insert(
        "sussysniffers_variant".into(),
        Tag::String(data.variant.id().into()),
    );
    nbt.insert("sussysniffers_saddled".into(), Tag::Byte(i8::from(data.saddled)));
    if let Some(owner) = data.owner {
        let hex = format!("{owner:032x}");
        nbt.insert("sussysniffers_owner".into(), Tag::String(hex.as_str().into()));
    }
    let _ = entity.merge_nbt(host, nbt);
}

/// Returns true if `entity` already carries the `sussysniffers:variant_scale` modifier
/// on `minecraft:scale`, avoiding double-scaling in `entity_size`.
pub fn has_variant_scale_modifier(host: &dyn Host, entity: EntityRef) -> bool {
    let Some(living) = host.living(entity) else {
        return false;
    };
    let Some(mods) = living.attribute_modifiers(host, SCALE_ATTRIBUTE_ID) else {
        return false;
    };
    let ids: Vec<String> = mods.iter().map(|m| m.id.to_string()).collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    rules::has_variant_scale_modifier(&refs)
}

/// Apply the variant's `minecraft:scale` permanent attribute modifier to a living sniffer.
pub fn apply_variant_scale_modifier(
    host: &mut dyn ServerHost,
    living: LivingRef,
    variant: SnifferVariant,
) {
    let Ok(mod_id) = Identifier::parse(VARIANT_SCALE_MODIFIER_ID) else {
        return;
    };
    let amount = variant.scale_modifier_amount();
    if amount.abs() < 1e-6 {
        let _ = living.remove_attribute_modifier(host, SCALE_ATTRIBUTE_ID, &mod_id);
        return;
    }
    let modifier = AttributeModifier::new(mod_id, amount, AttributeOperation::AddMultipliedBase);
    let _ = living.replace_attribute_modifier(
        host,
        SCALE_ATTRIBUTE_ID,
        modifier,
        ModifierLifetime::Permanent,
    );
}

/// Apply the variant's `minecraft:scale` modifier and tag to an unspawned mob during `finalize_spawn`.
pub fn apply_variant_to_unspawned(
    mob: UnspawnedMobRef,
    edits: &dyn UnspawnedMobEdits,
    variant: SnifferVariant,
) {
    let tag = format!("{}{}", rules::TAG_VARIANT_PREFIX, variant.short_name());
    let _ = edits.add_tag(mob, &tag);
    let amount = variant.scale_modifier_amount();
    if amount.abs() >= 1e-6
        && let (Ok(attr_id), Ok(mod_id)) = (
            Identifier::parse(SCALE_ATTRIBUTE_ID),
            Identifier::parse(VARIANT_SCALE_MODIFIER_ID),
        )
    {
        let modifier = AttributeModifier::new(mod_id, amount, AttributeOperation::AddMultipliedBase);
        let _ = edits.add_attribute_modifier(mob, &attr_id, modifier);
    }
}

/// Consume `1` item from `player`'s `hand` slot.
pub fn consume_one_from_hand(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let Some(slot) = hand_slot(host, player, hand) else {
        return;
    };
    let Some(inv) = player.inventory(host) else {
        return;
    };
    let Some(stack) = inv.get(slot as usize).cloned() else {
        return;
    };
    if stack.count() <= 1 {
        let _ = player.set_inventory_slot(host, slot, None);
    } else if let Some(next) = ItemStack::new(stack.item(), stack.count() - 1) {
        let _ = player.update_inventory_slot(host, slot, next);
    }
}

/// Apply 1 durability damage to shears in `player`'s `hand` slot.
pub fn damage_shears_in_hand(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let Some(slot) = hand_slot(host, player, hand) else {
        return;
    };
    let Some(inv) = player.inventory(host) else {
        return;
    };
    let Some(mut stack) = inv.get(slot as usize).cloned() else {
        return;
    };
    // Vanilla shears durability is 238 (`rules::SHEARS_MAX_DAMAGE`).
    let next_damage = stack.damage().saturating_add(1);
    if next_damage >= rules::SHEARS_MAX_DAMAGE {
        let _ = player.set_inventory_slot(host, slot, None);
    } else {
        stack.set_damage(next_damage);
        let _ = player.update_inventory_slot(host, slot, stack);
    }
}

/// Spawn a single `minecraft:saddle` item at `pos`.
pub fn drop_saddle_at(host: &mut dyn ServerHost, level: LevelRef, pos: [f64; 3]) {
    let Ok(saddle_ident) = Identifier::parse(rules::SADDLE_ITEM_ID) else {
        return;
    };
    let Some(saddle_key) = host.item_key(&saddle_ident) else {
        return;
    };
    let Some(stack) = ItemStack::new(saddle_key, 1) else {
        return;
    };
    let _ = level.spawn_item(host, pos[0], pos[1] + 0.5, pos[2], stack, 10);
}

/// Spawn `TAMING_PARTICLE_COUNT` heart or smoke particles above a sniffer.
pub fn emit_taming_particles(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [f64; 3],
    particle_key: ParticleKey,
) {
    let options = ParticleOptions::simple(particle_key);
    let _ = level.send_particles(
        host,
        &options,
        None,
        [pos[0], pos[1] + 0.8, pos[2]],
        [0.65, 0.5, 0.65],
        0.02,
        rules::TAMING_PARTICLE_COUNT as i32,
    );
}

/// Extract a non-empty `ItemStack` stored in a `BrushableBlockEntity`'s NBT (`item` or legacy `Item`).
fn extract_brushable_item(host: &dyn Host, be: BlockEntityRef) -> Option<ItemStack> {
    let data = be.data(host)?;
    let item_tag = data
        .get(&"item".into())
        .or_else(|| data.get(&"Item".into()))?;
    let Tag::Compound(item_nbt) = item_tag else {
        return None;
    };
    let stack = ItemStack::from_nbt(host, item_nbt)?;
    (stack.count() > 0 && stack.item().id(host) != "minecraft:air").then_some(stack)
}

/// Attempt to unpack and pop loot from a suspicious `BrushableBlockEntity` at `target_pos`
/// and turn it back into its base block (`sand`, `gravel`, etc.).
///
/// Returns `true` if a suspicious brushable block was successfully unearthed.
pub fn excavate_suspicious_block(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target_pos: [i32; 3],
) -> bool {
    let Some(block_id) = block_id_at(host, level, target_pos) else {
        return false;
    };
    let Some(turns_into) = rules::suspicious_turns_into(&block_id) else {
        return false;
    };
    let Some(be) = host.block_entity(level, target_pos) else {
        return false;
    };
    let _ = be.unpack_loot_table(host);
    let mut item = extract_brushable_item(host, be);
    if item.is_none() {
        // Fallback: `BlockEntityRef::unpack_loot_table` targets RandomizableContainer;
        // a single `brush_block` stroke reliably unpacks a BrushableBlockEntity's loot table
        // without requiring a brush item. If it returns true (stroke 10), Horizon already
        // popped the item and turned the block into its base material.
        if level.brush_block(host, target_pos, Direction::Up, None, None) {
            return true;
        }
        item = extract_brushable_item(host, be);
    }
    if let Some(stack) = item {
        let _ = level.pop_resource(host, [target_pos[0], target_pos[1] + 1, target_pos[2]], stack);
    }
    if let Some(new_state) = host.block_state_id(turns_into) {
        let _ = level.set_block(
            host,
            target_pos,
            new_state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
    true
}

/// True if `kind` refers to a vanilla sniffer.
pub fn is_sniffer_kind(kind: &str) -> bool {
    kind == SNIFFER_ENTITY_ID || kind == "sniffer"
}
