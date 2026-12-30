//! Thin helpers bridging `rules.rs` and Horizon's `ServerHost` traits.

use crate::rules::{
    self, FtbeConfig, Kit, KitItem, TeleportPos, WorldData,
};
use mod_api::*;
use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

/// Current wall-clock time in milliseconds since UNIX epoch.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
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
    let (min_y, max_y) = level.height(host).unwrap_or((-64, 320));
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

fn find_surface_y(
    host: &dyn ServerHost,
    level: LevelRef,
    x: i32,
    z: i32,
    min_y: i32,
    max_y: i32,
) -> Option<i32> {
    let top = (max_y - 3).max(min_y);
    let mut air_above = 0u32;
    for y in (min_y..=top).rev() {
        let Some(state) = level.block_state(host, [x, y, z]) else {
            return None;
        };
        let raw = host.block_state_string(state).unwrap_or_default();
        let block_id = raw.split('[').next().unwrap_or(raw.as_str()).to_owned();
        if matches!(
            block_id.as_str(),
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
        ) {
            air_above += 1;
            continue;
        }
        if air_above >= 2 && !rules::is_rtp_unsafe_block(&block_id) {
            return Some(y);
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

/// Load persisted world data from `world_data_files()`.
pub fn load_world_data(host: &dyn ServerHost) -> WorldData {
    let Ok(path) = ConfigPath::new(STATE_FILE) else {
        return WorldData::default();
    };
    let Ok(bytes) = host.world_data_files().read(&path) else {
        return WorldData::default();
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return WorldData::default();
    };
    rules::decode_world_data(text)
}

/// Persist world data into `world_data_files()`.
pub fn save_world_data(host: &dyn ServerHost, data: &WorldData) {
    let Ok(path) = ConfigPath::new(STATE_FILE) else {
        return;
    };
    let encoded = rules::encode_world_data(data);
    let _ = host.world_data_files().write(&path, encoded.as_bytes());
}

/// Load runtime configuration from `world_data_files()`, returning `(config, loaded_from_disk)`.
pub fn load_config(host: &dyn ServerHost) -> (FtbeConfig, bool) {
    let Ok(path) = ConfigPath::new(CONFIG_FILE) else {
        return (FtbeConfig::default(), false);
    };
    let Ok(bytes) = host.world_data_files().read(&path) else {
        return (FtbeConfig::default(), false);
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return (FtbeConfig::default(), false);
    };
    (rules::decode_config(text), true)
}

/// Persist runtime configuration defaults into `world_data_files()`.
pub fn save_config(host: &dyn ServerHost, cfg: &FtbeConfig) {
    let Ok(path) = ConfigPath::new(CONFIG_FILE) else {
        return;
    };
    let encoded = rules::encode_config(cfg);
    let _ = host.world_data_files().write(&path, encoded.as_bytes());
}
