//! Thin helpers bridging `rules` and Horizon host traits.
use crate::rules::{
    EntityTagFlags, TAG_JAR_BLACKLIST, TAG_JAR_RELEASE_BLACKLIST, TAG_JAR_WHITELIST,
    TAG_SOUL_GEM_DENY_LIST, TAG_SOUL_GEM_DENY_LIST_HORIZON, TAG_TRINITY_GEM_DENY_LIST,
    TAG_TRINITY_GEM_DENY_LIST_HORIZON,
};
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex, recovering if a previous panic poisoned it.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Return the namespaced id of a block key, if known.
pub fn block_name(host: &dyn Host, key: Option<BlockKey>) -> Option<String> {
    key.map(|k| k.id(host))
}

/// Return the namespaced id of a block at `pos` in `level`, if loaded.
pub fn block_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, pos)?;
    block_name(host, Some(state.block()))
}

/// Return the namespaced id of an item stack.
pub fn item_name(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Read saved NBT data (without metadata) for the block entity at `pos` in `level`, if loaded.
pub fn block_entity_nbt(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Compound> {
    host.block_entity(level, pos)?.data(host)
}

/// Read an integer tag from an NBT compound.
pub fn nbt_i32(tag: &Compound, key: &str) -> Option<i32> {
    match tag.get(&key.into())? {
        Tag::Int(v) => Some(*v),
        Tag::Byte(v) => Some(i32::from(*v)),
        Tag::Short(v) => Some(i32::from(*v)),
        Tag::Long(v) => i32::try_from(*v).ok(),
        _ => None,
    }
}

/// Read a boolean tag from an NBT compound.
pub fn nbt_bool(tag: &Compound, key: &str) -> Option<bool> {
    match tag.get(&key.into())? {
        Tag::Byte(v) => Some(*v != 0),
        Tag::Int(v) => Some(*v != 0),
        _ => None,
    }
}

/// Read a string tag from an NBT compound.
pub fn nbt_str(tag: &Compound, key: &str) -> Option<String> {
    match tag.get(&key.into())? {
        Tag::String(v) => Some(v.to_string_lossy()),
        _ => None,
    }
}

/// Read an entity type ID stored in an item stack's `minecraft:entity_data` component, if any.
pub fn stack_entity_data_id(stack: &ItemStack) -> Option<String> {
    let data = stack
        .components()?
        .as_nbt()
        .get(&"minecraft:entity_data".into())?;
    match data {
        Tag::Compound(c) => nbt_str(c, "id"),
        _ => None,
    }
}

/// Read an entity type ID stored in a mod block entity's NBT (used for `ars_nouveau:mob_jar`).
pub fn jar_entity_id(nbt: &Compound) -> Option<String> {
    if let Some(Tag::Compound(entity_tag)) = nbt.get(&"entityTag".into())
        && let Some(id) = nbt_str(entity_tag, "id")
    {
        return Some(id);
    }
    nbt_str(nbt, "entity_id")
}

/// Check live entity-type tag membership for Soul Gem ↔ Containment Jar transfers.
/// Returns `false` for any tag whose parent mod or registry entry is absent.
pub fn entity_tag_flags(host: &dyn Host, entity_id: &str) -> EntityTagFlags {
    let Some(entry) = host.registry_entry("minecraft:entity_type", entity_id) else {
        return EntityTagFlags::default();
    };
    let in_tag = |tag: &str| host.registry_entry_in_tag(&entry, tag).unwrap_or(false);
    EntityTagFlags {
        jar_release_blacklist: in_tag(TAG_JAR_RELEASE_BLACKLIST),
        jar_blacklist: in_tag(TAG_JAR_BLACKLIST),
        jar_whitelist: in_tag(TAG_JAR_WHITELIST),
        soul_gem_deny_list: in_tag(TAG_SOUL_GEM_DENY_LIST)
            || in_tag(TAG_SOUL_GEM_DENY_LIST_HORIZON),
        trinity_gem_deny_list: in_tag(TAG_TRINITY_GEM_DENY_LIST)
            || in_tag(TAG_TRINITY_GEM_DENY_LIST_HORIZON),
    }
}
