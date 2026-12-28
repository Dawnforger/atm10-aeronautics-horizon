//! Thin helpers bridging pure rules and Horizon host traits.

use mod_api::*;

/// Find an `ItemKey` by canonical id string (e.g. `"reliquified_artifacts:mimi_dust"`).
pub fn find_item(host: &dyn Host, id: &str) -> Option<ItemKey> {
    host.item_keys().into_iter().find(|k| k.id(host) == id)
}

/// Return true if an entity type id is registered in the host.
pub fn has_entity_type(host: &dyn Host, id: &str) -> bool {
    host.entity_type_keys().into_iter().any(|k| k.id(host) == id)
}

/// Return the canonical block id string at `pos` in `level`, if loaded.
pub fn block_id(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let key = level.block(host, pos)?;
    Some(key.id(host))
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Set a block state by id at `pos`.
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else { return false };
    level
        .set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

/// Give `count` of item `id` to `player` via the `ENTITY_ITEMS` capability.
/// Returns `true` if the item exists and at least one item was inserted.
pub fn give_item(host: &mut dyn ServerHost, player: u128, id: &str, count: u32) -> bool {
    let Some(key) = find_item(host, id) else { return false };
    let Some(stack) = ItemStack::new(key, count) else { return false };
    let Some(entity) = host.player(player).map(PlayerRef::entity) else { return false };
    let Some(items) = entity.capability(host, &ENTITY_ITEMS, ()) else { return false };
    let resource = ItemResource::of(&stack);
    let inserted = host
        .transaction(|host, tx| Ok::<u32, ()>(items.insert_any(host, tx, &resource, count)))
        .unwrap_or(0);
    inserted > 0
}

/// Play a sound at `at` in `level`.
pub fn play_sound(
    host: &mut dyn ServerHost,
    level: LevelRef,
    sound: &str,
    at: [f64; 3],
    source: SoundSource,
    volume: f32,
    pitch: f32,
) {
    let _ = level.play_sound(host, sound, at, source, volume, pitch);
}

/// Spawn a clean-room burst of purple-magenta dust particles at `at`.
pub fn spawn_mimi_particles(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dust_key: Option<ParticleKey>,
    at: [f64; 3],
    rgb: [u8; 3],
) {
    let Some(key) = dust_key else { return };
    let color = [rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0];
    let opts = ParticleOptions::dust(key, color, 1.0);
    let _ = level.send_particles(host, &opts, None, at, [0.3, 0.3, 0.3], 0.015, 50);
}

/// Summon `kind` at `at` in `dimension` with optional NBT.
pub fn summon(
    host: &mut dyn ServerHost,
    dimension: &str,
    kind: &str,
    at: [f64; 3],
    nbt: Compound,
) -> Option<u32> {
    host.summon(dimension, kind, at, nbt)
}

/// Return the living handle for a player UUID.
pub fn living_player(host: &dyn ServerHost, player: u128) -> Option<LivingRef> {
    host.player(player).and_then(|p| host.living(p.entity()))
}

/// Convert a `Hand` to its corresponding `EquipmentSlot`.
pub fn hand_slot(hand: Hand) -> EquipmentSlot {
    match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    }
}
