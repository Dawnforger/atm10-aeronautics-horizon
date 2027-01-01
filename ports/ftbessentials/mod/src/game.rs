//! Thin helpers bridging `rules.rs` and Horizon's `ServerHost` traits.

use crate::rules::{
    self, FtbeConfig, Kit, KitItem, TeleportPos, WorldData,
};
use mod_api::*;
use std::collections::BTreeSet;

/// The world's age in milliseconds, which cooldowns, warmups, requests and mutes count: a wasm
/// mod has no system clock. None of them runs on while the world is closed.
pub fn now_ms(host: &dyn ServerHost) -> u64 {
    u64::try_from(world_age(host)).unwrap_or(0) * 50
}

#[cfg(not(test))]
fn world_age(host: &dyn ServerHost) -> i64 {
    host.level("minecraft:overworld")
        .and_then(|level| level.game_time(host))
        .unwrap_or(0)
}

/// `FakeHost` has no game time.
#[cfg(test)]
fn world_age(_: &dyn ServerHost) -> i64 {
    20_000
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Broadcast a plain chat message to all online players.
pub fn broadcast(host: &mut dyn ServerHost, text: impl Into<String>) {
    let msg = text.into();
    let online = host.players().server_players();
    for p in online {
        let _ = p.tell(host, Text::literal(msg.clone()));
    }
}

/// Reply to the active mod command sender.
pub fn feedback(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Fail the active mod command sender with a message.
pub fn fail(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.mod_command_fail(Text::literal(text.into()));
}

/// Read a player's current position, dimension, and rotation as a [`TeleportPos`].
pub fn player_pos(host: &dyn ServerHost, player: PlayerRef) -> Option<TeleportPos> {
    let entity = EntityRef::from(player);
    let pos = entity.position(host)?;
    let rot = entity.rotation(host).unwrap_or([0.0, 0.0]);
    let dim = player
        .dimension(host)
        .map(|d| d.to_string())
        .unwrap_or_else(|| "minecraft:overworld".to_owned());
    Some(TeleportPos::new(dim, pos[0], pos[1], pos[2], rot[0], rot[1]))
}

/// Teleport a player to `target`, crossing dimensions when needed.
pub fn teleport_player(host: &mut dyn ServerHost, player: PlayerRef, target: &TeleportPos) -> bool {
    let cur_dim = player
        .dimension(host)
        .map(|d| d.to_string())
        .unwrap_or_else(|| "minecraft:overworld".to_owned());
    let entity = EntityRef::from(player);
    let pos = [target.x, target.y, target.z];
    let rot = Some([target.yaw, target.pitch]);
    if cur_dim == target.dimension {
        entity.teleport_to(host, pos, rot)
    } else {
        entity.teleport_to_level(host, &target.dimension, pos, rot)
    }
}

/// Get the UUID for a `PlayerRef`.
pub fn player_uuid(host: &mut dyn ServerHost, player: PlayerRef) -> Option<u128> {
    let entity = EntityRef::from(player);
    entity.known_uuid(host).or_else(|| entity.uuid(host))
}

/// Get a player's account name.
pub fn player_name(host: &dyn ServerHost, player: PlayerRef) -> String {
    player
        .name(host)
        .unwrap_or_else(|| "player".to_owned())
}

/// Convert a Horizon `ItemStack` to a `KitItem` storing id, count, and SNBT when available.
pub fn stack_to_kit_item(host: &dyn ServerHost, stack: &ItemStack) -> KitItem {
    let id = stack.item().id(host);
    let snbt = host.item_to_snbt(stack);
    KitItem {
        id,
        count: stack.count(),
        snbt,
    }
}

/// Reconstruct a Horizon `ItemStack` from a [`KitItem`].
pub fn kit_item_to_stack(host: &dyn ServerHost, item: &KitItem) -> Option<ItemStack> {
    if let Some(snbt) = &item.snbt
        && let Some(stack) = host.item_from_snbt(snbt)
    {
        return Some(stack);
    }
    let id = Identifier::parse(&item.id).ok()?;
    let key = host.item_key(&id)?;
    ItemStack::new(key, item.count.max(1))
}

/// Give every item in `kit` to `player`.
pub fn give_kit_items(host: &mut dyn ServerHost, player: PlayerRef, kit: &Kit) -> usize {
    let mut given = 0usize;
    for ki in &kit.items {
        if let Some(stack) = kit_item_to_stack(host, ki)
            && player.give_stack(host, stack).is_ok()
        {
            given += 1;
        }
    }
    given
}

/// Apply or clear the `ftbessentials:speed_boost` attribute modifier on `minecraft:movement_speed`.
pub fn apply_speed_modifier(host: &mut dyn ServerHost, player: PlayerRef, percent: i32) -> bool {
    let Ok(id) = Identifier::parse(rules::SPEED_MODIFIER_ID) else {
        return false;
    };
    let living = LivingRef::new(EntityRef::from(player));
    if percent == 0 {
        let _ = living.remove_attribute_modifier(host, "minecraft:movement_speed", &id);
        return true;
    }
    let Ok(amount) = rules::speed_percent_to_modifier(percent) else {
        return false;
    };
    let modifier = AttributeModifier::new(id, amount, AttributeOperation::AddMultipliedBase);
    living.replace_attribute_modifier(
        host,
        "minecraft:movement_speed",
        modifier,
        ModifierLifetime::Permanent,
    )
}

/// Apply or reset a player's nickname and tab list display name.
pub fn apply_nickname(host: &mut dyn ServerHost, player: PlayerRef, nick: &str) {
    if nick.is_empty() {
        let _ = player.set_nickname(host, None);
        let _ = player.set_list_name(host, None);
    } else {
        let _ = player.set_nickname(host, Some(nick));
        let _ = player.set_list_name(host, Some(Text::literal(nick.to_owned())));
    }
}

/// Apply flight ability matching `/fly`.
pub fn apply_fly(host: &mut dyn ServerHost, player: PlayerRef, enabled: bool) -> bool {
    let Some(mut abilities) = player.abilities(host) else {
        return false;
    };
    abilities.may_fly = enabled;
    if !enabled {
        abilities.flying = false;
    }
    player.set_abilities(host, abilities)
}

/// Apply invulnerability ability matching `/god`.
pub fn apply_god(host: &mut dyn ServerHost, player: PlayerRef, enabled: bool) -> bool {
    let Some(mut abilities) = player.abilities(host) else {
        return false;
    };
    abilities.invulnerable = enabled;
    player.set_abilities(host, abilities)
}

/// Open a vanilla workstation menu without a physical block.
///
/// Horizon's `open_station` checks `keep` in the player's inventory as `stillValid`,
/// so we pass all distinct `ItemKey`s currently held in the player's inventory as a
/// best-effort keep list (an empty inventory closes on the next tick).
pub fn open_virtual_station(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    menu_id: &str,
) -> Result<bool, String> {
    let key = host
        .menu_keys()
        .into_iter()
        .find(|k| k.id(host) == menu_id)
        .ok_or_else(|| format!("Station menu {menu_id} is unavailable."))?;

    let mut seen = BTreeSet::new();
    let mut keep = Vec::new();
    if let Some(inv) = player.inventory(host) {
        for stack in inv {
            let item = stack.item();
            let raw = item.id(host);
            if seen.insert(raw) {
                keep.push(item);
            }
        }
    }
    match player.open_station(host, key, Vec::new(), keep) {
        Ok(Some(_)) => Ok(true),
        Ok(None) => Ok(false),
        Err(e) => Err(format!("Could not open {menu_id}: {e:?}")),
    }
}

/// Search for a safe `/rtp` landing spot in loaded or generated terrain.
///
/// Returns `None` if no safe spot was found within `max_tries`.
pub fn find_safe_rtp_spot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    dim: &str,
    center_x: i32,
    center_z: i32,
    min_dist: i32,
    max_dist: i32,
    max_tries: u32,
    seed: u64,
) -> Option<TeleportPos> {
    // The lowest block and the number of blocks above it, not the highest block.
    let (min_y, height) = level.height(host).unwrap_or((-64, 384));
    let max_y = min_y + height;
    let mut rng = seed;
    for _ in 0..max_tries {
        let (x, z) = rules::pick_rtp_candidate(&mut rng, center_x, center_z, min_dist, max_dist);
        let probe = [x, min_y.max(64).min(max_y - 1), z];
        if !level.is_loaded(host, probe) {
            let _ = level.load_chunk(host, [x.div_euclid(16), z.div_euclid(16)]);
        }
        if !level.is_loaded(host, probe) {
            continue;
        }
        if let Some(biome) = level.biome_at(host, probe)
            && rules::is_rtp_ignored_biome(&biome)
        {
            continue;
        }
        if let Some(y) = find_surface_y(host, level, x, z, min_y, max_y) {
            return Some(TeleportPos::new(
                dim.to_owned(),
                f64::from(x) + 0.5,
                f64::from(y + 1),
                f64::from(z) + 0.5,
                0.0,
                0.0,
            ));
        }
    }
    None
}

/// The block to land on in a column: under the open sky the surface itself, so no cave below a
/// lake, and under a ceiling the highest floor beneath it.
fn find_surface_y(
    host: &dyn ServerHost,
    level: LevelRef,
    x: i32,
    z: i32,
    min_y: i32,
    max_y: i32,
) -> Option<i32> {
    let block = |y: i32| {
        let raw = host.block_state_string(level.block_state(host, [x, y, z])?)?;
        Some(raw.split('[').next().unwrap_or(&raw).to_owned())
    };
    let is_air = |id: &str| {
        matches!(id, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air")
    };
    if !level.dimension_shape(host)?.has_ceiling {
        let chunk = level.chunk_ref(host, [x.div_euclid(16), z.div_euclid(16)])?;
        let heights = chunk.heightmap(host, Heightmap::MotionBlockingNoLeaves)?;
        let column = (z.rem_euclid(16) * 16 + x.rem_euclid(16)) as usize;
        let y = i32::from(*heights.get(column)?) - 1;
        if y < min_y || rules::is_rtp_unsafe_block(&block(y)?) {
            return None;
        }
        let free = |id: String| is_air(&id) || !rules::is_rtp_unsafe_block(&id);
        return (free(block(y + 1)?) && free(block(y + 2)?)).then_some(y);
    }
    let mut air_above = 0u32;
    for y in (min_y..max_y - 2).rev() {
        let id = block(y)?;
        if is_air(&id) {
            air_above += 1;
            continue;
        }
        if air_above >= 2 {
            if !rules::is_rtp_unsafe_block(&id) {
                return Some(y);
            }
            // Only the roof is passed: nothing below a lava lake is a floor to land on.
            if id != "minecraft:bedrock" {
                return None;
            }
        }
        air_above = 0;
    }
    None
}

/// Read a player's current health if available.
pub fn player_health(host: &dyn ServerHost, player: PlayerRef) -> Option<f32> {
    LivingRef::new(EntityRef::from(player)).health(host)
}

/// Raycast for the block a player is looking at (within `max_dist` blocks).
pub fn focused_block(host: &dyn ServerHost, player: PlayerRef, max_dist: f64) -> Option<(LevelRef, [i32; 3])> {
    let entity = EntityRef::from(player);
    let hit = entity.pick(host, max_dist)?;
    if hit.miss {
        return None;
    }
    let level = player.level(host)?;
    Some((level, hit.block))
}

/// Read all non-empty item stacks from a block container via Horizon's `ITEMS` capability.
pub fn read_block_container_items(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> Result<Vec<KitItem>, &'static str> {
    let Some(cap) = level.capability(host, &ITEMS, pos, None) else {
        return Err("Target block does not expose a readable container inventory.");
    };
    let size = cap.size(host);
    let mut items = Vec::new();
    for slot in 0..size {
        let Some(resource) = cap.resource(host, slot) else {
            continue;
        };
        let amount = cap.amount(host, slot);
        if amount == 0 {
            continue;
        }
        let mut stack = resource.as_stack().clone();
        if stack.set_count(amount).is_ok() {
            items.push(stack_to_kit_item(host, &stack));
        }
    }
    Ok(items)
}

/// Insert all items of `kit` into the block container at `(level, pos)` inside a transaction
/// via Horizon's `STORAGE` capability.
///
/// Returns `(items_inserted, items_skipped)`.
pub fn put_kit_in_block_container(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    kit: &Kit,
) -> Result<(u64, u64), String> {
    let Some(storage) = level.capability(host, &STORAGE, pos, None) else {
        return Err("Target block does not expose a writable container inventory.".to_owned());
    };
    let mut stacks = Vec::new();
    for ki in &kit.items {
        if let Some(stack) = kit_item_to_stack(host, ki) {
            let count = u64::from(stack.count());
            stacks.push((ItemResource::of(&stack), count));
        }
    }
    run_transaction(host, |h, tx| {
        let mut inserted = 0u64;
        let mut skipped = 0u64;
        for (resource, count) in stacks {
            let put = storage.insert(h, tx, &resource, count);
            inserted += put;
            skipped += count.saturating_sub(put);
        }
        Ok((inserted, skipped))
    })
}

/// World-save file path inside `<world>/horizon-mod-data/ftbessentials/`.
const STATE_FILE: &str = "state.tsv";
/// Runtime config file path inside `<world>/horizon-mod-data/ftbessentials/`.
const CONFIG_FILE: &str = "config.toml";

/// One of the mod's files in the open world, none when the world has no such file yet. An error
/// means it is not known what the file holds: it must not be written over.
fn read_file(host: &dyn ServerHost, name: &str) -> Result<Option<String>, ConfigFileError> {
    match host.world_data_files().read(&ConfigPath::new(name)?) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(ConfigFileError::NotFound) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Load the open world's data, empty for a world that has none yet.
pub fn load_world_data(host: &dyn ServerHost) -> Result<WorldData, ConfigFileError> {
    Ok(read_file(host, STATE_FILE)?
        .map(|text| rules::decode_world_data(&text))
        .unwrap_or_default())
}

/// Persist world data into `world_data_files()`.
pub fn save_world_data(host: &dyn ServerHost, data: &WorldData) -> Result<(), ConfigFileError> {
    host.world_data_files().write(
        &ConfigPath::new(STATE_FILE)?,
        rules::encode_world_data(data).as_bytes(),
    )
}

/// Load the runtime configuration, writing the defaults for a world that has none yet.
/// The flag says whether the file was there.
pub fn load_config(host: &dyn ServerHost) -> Result<(FtbeConfig, bool), ConfigFileError> {
    if let Some(text) = read_file(host, CONFIG_FILE)? {
        return Ok((rules::decode_config(&text), true));
    }
    let cfg = FtbeConfig::default();
    host.world_data_files().write(
        &ConfigPath::new(CONFIG_FILE)?,
        rules::encode_config(&cfg).as_bytes(),
    )?;
    Ok((cfg, false))
}

/// Rows of the trash can's menu.
pub const TRASH_ROWS: u8 = 4;
/// Its own slots; the player's 36 follow them in the menu.
const TRASH_SLOTS: usize = TRASH_ROWS as usize * 9;

/// A click in an open trash can. Horizon moves nothing in a menu a mod opened, so the click is
/// carried out here: a plain one between the slot and the cursor, a shift click between the can
/// and the player's own slots.
pub fn click_trash(host: &mut dyn ServerHost, menu: MenuRef, event: &MenuClickedEvent) {
    let Ok(slot) = usize::try_from(event.slot) else {
        return;
    };
    let one_only = event.button == 1;
    match event.mode {
        0 => {
            let place = ItemPlace::MenuSlot { menu, slot };
            if let Some(carried) = menu.carried(&*host).flatten() {
                let count = if one_only { 1 } else { carried.count() };
                move_items(host, &menu.cursor(), &place, count);
            } else if let Some(held) = menu.slot(&*host, slot).flatten() {
                let count = if one_only { held.count().div_ceil(2) } else { held.count() };
                move_items(host, &place, &menu.cursor(), count);
            }
        }
        1 => {
            let to = if slot < TRASH_SLOTS {
                TRASH_SLOTS..TRASH_SLOTS + 36
            } else {
                0..TRASH_SLOTS
            };
            for target in to {
                let Some(held) = menu.slot(&*host, slot).flatten() else {
                    break;
                };
                let from = ItemPlace::MenuSlot { menu, slot };
                let target = ItemPlace::MenuSlot { menu, slot: target };
                move_items(host, &from, &target, held.count());
            }
        }
        _ => {}
    }
}

/// Moves up to `count` items; what does not fit stays where it was.
fn move_items(host: &mut dyn ServerHost, from: &ItemPlace, to: &ItemPlace, count: u32) {
    let Some(resource) = from.resource(host) else {
        return;
    };
    let _ = host.transaction(|host, tx| {
        let taken = from.extract(host, tx, &resource, count);
        let placed = to.insert(host, tx, &resource, taken);
        let back = from.insert(host, tx, &resource, taken - placed);
        // An incomplete move is rolled back, so no item is ever lost or made.
        if placed + back == taken { Ok(()) } else { Err(()) }
    });
}
