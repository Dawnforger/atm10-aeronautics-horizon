//! Thin helpers bridging Structurize's pure rules and Horizon's host traits.

use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex, recovering cleanly from poison.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain text message to a player if they are online.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Return the namespaced block id at `pos`, if loaded.
pub fn block_id_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    level.block(host, pos).map(|key| key.id(host))
}

/// Set a block state by id at `pos`, returning the previous block id if replaced.
pub fn set_block(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    name: &str,
) -> Option<String> {
    let old = block_id_at(&*host, level, pos);
    let state = host.block_state_id(name)?;
    let ok = level
        .set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false);
    ok.then(|| old.unwrap_or_else(|| "minecraft:air".to_string()))
}

/// Read the tag-anchor encoded string from a block entity's compound NBT.
pub fn read_tag_nbt(nbt: &Compound) -> String {
    match nbt.get(&"structurize_tags".into()) {
        Some(Tag::String(s)) => s.to_string_lossy(),
        _ => String::new(),
    }
}

/// Write the tag-anchor encoded string into a compound NBT.
pub fn write_tag_nbt(nbt: &mut Compound, encoded: &str) {
    nbt.insert("structurize_tags".into(), Tag::String(encoded.into()));
}

/// Load a text resource from ServerData packs if available.
pub fn read_data_text(host: &dyn Host, path: &str) -> Option<String> {
    let id = Identifier::parse(path).ok()?;
    let bytes = host.resource(PackType::ServerData, &id)?;
    String::from_utf8(bytes).ok()
}

/// Check whether a player is currently sneaking.
pub fn is_sneaking(host: &dyn Host, player: u128) -> bool {
    host.player(player)
        .and_then(|p| p.entity().is_shift_key_down(host))
        == Some(true)
}

/// Resolve a `DimensionKey` to its string id (falling back to `host.dimension()`).
/// Note: Horizon 0342a42 `FakeHost` does not implement `Backend::dimension_key_id`.
pub fn dimension_id(host: &dyn Host, dim: DimensionKey) -> String {
    #[cfg(test)]
    {
        let _ = (host, dim);
        "minecraft:overworld".to_string()
    }
    #[cfg(not(test))]
    {
        dim.id(host).unwrap_or_else(|| host.dimension().to_string())
    }
}
