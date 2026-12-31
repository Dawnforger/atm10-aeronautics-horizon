//! Thin helpers bridging pure `rules` and Horizon `ServerHost` traits.

use crate::rules::{GlobalPos, WaystoneKind, WaystoneRecord, WaystoneRegistry, format_distance};
use mod_api::*;

/// The world's age in seconds, which cooldowns count: a wasm mod has no system clock, and a
/// cooldown doesn't run out while the world is closed.
pub fn now_secs(host: &dyn ServerHost) -> i64 {
    world_age(host) / 20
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
    0
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Send a plain action-bar message to a player.
pub fn action_bar(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.action_bar(host, Text::literal(text.into()));
    }
}

/// Play a vanilla sound event directly to a player.
pub fn play_sound(host: &mut dyn ServerHost, player: u128, sound: &str, volume: f32, pitch: f32) {
    if let Some(p) = host.player(player) {
        let _ = p.play_sound(host, sound, SoundSource::Players, volume, pitch);
    }
}

/// Read a player's current dimension ID string.
pub fn player_dimension(host: &dyn ServerHost, player: u128) -> String {
    host.player(player)
        .and_then(|p| p.dimension(host))
        .map(|id| id.to_string())
        .unwrap_or_else(|| host.dimension().to_owned())
}

/// Read a player's current block position and dimension.
pub fn player_global_pos(host: &dyn ServerHost, player: u128) -> Option<GlobalPos> {
    let p = host.player(player)?;
    let dim = p
        .dimension(host)
        .map(|id| id.to_string())
        .unwrap_or_else(|| host.dimension().to_owned());
    let fpos = p.entity().position(host)?;
    Some(GlobalPos::new(
        dim,
        [fpos[0].floor() as i32, fpos[1].floor() as i32, fpos[2].floor() as i32],
    ))
}

/// Set a block state by id at `pos` on `level`.
pub fn set_block(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = host.block_state_id(name) else {
        return false;
    };
    level
        .set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

/// Set a block state by id at `pos` in a specific dimension.
pub fn set_block_in_dim(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3], name: &str) -> bool {
    let Some(level) = host.level(dimension) else {
        return false;
    };
    set_block(host, level, pos, name)
}

/// Set a block state string (falling back to bare block ID if the host cannot parse properties).
pub fn set_block_state_fallback(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    state_str: &str,
    fallback_id: &str,
) -> bool {
    if set_block_in_dim(host, dimension, pos, state_str) {
        return true;
    }
    set_block_in_dim(host, dimension, pos, fallback_id)
}

/// Read a single block state property (`half`, `facing`, `status`) at `pos`.
pub fn block_property(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3], key: &str) -> Option<String> {
    level.block_property(host, pos, key)
}

/// Parse a serialized block state (`"waystones:waystone[facing=north,half=upper]"`) into `(block_id, is_upper)`.
pub fn parse_state_block_and_upper(state_str: &str) -> (&str, bool) {
    match state_str.split_once('[') {
        Some((block, rest)) => {
            let props = rest.trim_end_matches(']');
            let is_upper = props.split(',').any(|kv| kv.trim() == "half=upper");
            (block, is_upper)
        }
        None => (state_str, false),
    }
}

/// Normalize a two-block waystone/sharestone/portstone/portal click or break position to its `half=lower` base.
pub fn normalize_lower_pos(
    host: &dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    block_id: &str,
) -> (GlobalPos, bool) {
    if crate::rules::is_two_block(block_id)
        && let Some(level) = host.level(dimension)
        && block_property(host, level, pos, "half").as_deref() == Some("upper")
    {
        return (GlobalPos::new(dimension, [pos[0], pos[1] - 1, pos[2]]), true);
    }
    (GlobalPos::new(dimension, pos), false)
}

/// Place the companion `half=upper` block above a two-block block when air is available.
pub fn place_upper_half(
    host: &mut dyn ServerHost,
    dimension: &str,
    lower_pos: [i32; 3],
    block_id: &str,
    facing: &str,
) -> bool {
    if !crate::rules::is_two_block(block_id) {
        return false;
    }
    let upper_pos = [lower_pos[0], lower_pos[1] + 1, lower_pos[2]];
    let Some(level) = host.level(dimension) else {
        return false;
    };
    if !is_air_at(host, level, upper_pos) {
        return false;
    }
    let full_id = if block_id.contains(':') {
        block_id.to_owned()
    } else {
        format!("waystones:{block_id}")
    };
    let state_str = format!("{full_id}[facing={facing},half=upper]");
    set_block_state_fallback(host, dimension, upper_pos, &state_str, &full_id)
}

/// Clear the companion half (`half=upper` or `half=lower`) if it matches `block_id`.
pub fn clear_companion_half(
    host: &mut dyn ServerHost,
    dimension: &str,
    pos: [i32; 3],
    block_id: &str,
) {
    if !crate::rules::is_two_block(block_id) {
        return;
    }
    let Some(level) = host.level(dimension) else {
        return;
    };
    let full_id = if block_id.contains(':') {
        block_id.to_owned()
    } else {
        format!("waystones:{block_id}")
    };
    if level.block(host, pos).is_some_and(|k| k.id(host) == full_id) {
        let _ = set_block(host, level, pos, "minecraft:air");
    }
}

/// Update a `waystones:warp_plate` blockstate's `status` property (`empty`, `idle`, etc.).
pub fn set_warp_plate_status(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3], status: &str) {
    let state_str = format!("waystones:warp_plate[status={status}]");
    let _ = set_block_state_fallback(host, dimension, pos, &state_str, "waystones:warp_plate");
}

/// Check if a block at `pos` in `level` is air / replaceable for placing a fleeting memorial or portal.
pub fn is_air_at(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block(host, pos)
        .map(|k| k.id(host))
        .is_some_and(|name| matches!(name.as_str(), "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"))
}

/// Return true if player has creative mode / infinite materials.
pub fn is_creative(host: &dyn ServerHost, player: u128) -> bool {
    host.player(player)
        .and_then(|p| p.is_creative(host))
        .unwrap_or(false)
}

/// Whether a player may run operator commands.
pub fn is_op(host: &dyn ServerHost, player: u128) -> bool {
    host.player(player)
        .and_then(|p| p.permission_level(host))
        .unwrap_or(0)
        >= 2
}

/// Read player's current XP level.
pub fn player_levels(host: &dyn ServerHost, player: u128) -> i32 {
    host.player(player)
        .and_then(|p| p.experience(host))
        .map(|xp| xp.level)
        .unwrap_or(0)
}

/// Deduct `levels` XP levels from a player (no-op if creative or 0).
pub fn deduct_levels(host: &mut dyn ServerHost, player: u128, levels: i32) {
    if levels <= 0 || is_creative(host, player) {
        return;
    }
    if let Some(p) = host.player(player) {
        let _ = p.give_levels(host, -levels);
    }
}

/// Teleport a player to `target_pos` (supports same-dim and cross-dim!).
pub fn teleport_player(host: &mut dyn ServerHost, player: u128, target: &GlobalPos) -> bool {
    let Some(p) = host.player(player) else {
        return false;
    };
    let dest = [
        f64::from(target.pos[0]) + 0.5,
        f64::from(target.pos[1]) + 0.1,
        f64::from(target.pos[2]) + 0.5,
    ];
    let cur_dim = player_dimension(host, player);
    let ok = if cur_dim == target.dimension {
        p.entity().teleport_to(host, dest, None)
    } else {
        p.entity().teleport_to_level(host, &target.dimension, dest, None)
    };
    if ok {
        play_sound(host, player, "minecraft:entity.enderman.teleport", 0.7, 1.0);
    }
    ok
}

/// Check if player holds at least 1 item matching `item_id` anywhere in main inventory; returns slot + stack.
pub fn find_item_slot(host: &dyn ServerHost, player: u128, item_id: &str) -> Option<(u32, ItemStack)> {
    let slots = host.player(player)?.inventory_slots(host)?;
    slots
        .into_iter()
        .find(|(_, stack)| stack.item().id(host) == item_id && stack.count() > 0)
}

/// Consume 1 unit of `item_id` from the player's inventory (skipped in creative mode unless `force`).
pub fn consume_one_item(host: &mut dyn ServerHost, player: u128, item_id: &str, force: bool) -> bool {
    if !force && is_creative(host, player) {
        return true;
    }
    let Some((slot, stack)) = find_item_slot(host, player, item_id) else {
        return false;
    };
    let ok = host
        .server_take_inventory_stack(player, PlayerInventoryKind::Player, slot, &stack)
        .is_ok();
    if ok && stack.count() > 1
        && let Some(remainder) = stack.shrink(1)
    {
        let _ = host.server_give_inventory_stack(player, PlayerInventoryKind::Player, &remainder);
    }
    ok
}

/// Give `count` items of `item_id` to `player`.
pub fn give_item(host: &mut dyn ServerHost, player: u128, item_id: &str, count: u32) -> bool {
    let Ok(id) = Identifier::parse(item_id) else {
        return false;
    };
    let Some(key) = host.item_key(&id) else {
        return false;
    };
    let Some(stack) = ItemStack::new(key, count) else {
        return false;
    };
    host.server_give_inventory_stack(player, PlayerInventoryKind::Player, &stack)
        .is_ok()
}

/// The registry's file in the world's `horizon-mod-data/waystones/`, the same on native and wasm builds.
const SAVE_FILE: &str = "registry.tsv";

/// This mod's files in the open world.
#[cfg(not(test))]
fn world_files(host: &dyn ServerHost) -> &dyn ConfigFiles {
    host.world_data_files()
}

/// `FakeHost` has no files, so the tests' world is in memory.
#[cfg(test)]
fn world_files(_: &dyn ServerHost) -> &dyn ConfigFiles {
    &test_world::Files
}

/// Persist the registry with the world; the host replaces the file at once.
pub fn save_registry(host: &dyn ServerHost, reg: &WaystoneRegistry) -> Result<(), ConfigFileError> {
    world_files(host)
        .write(&ConfigPath::new(SAVE_FILE)?, reg.to_save_string().as_bytes())
}

/// The open world's registry, an empty one when the world has none yet. An error means it is not
/// known what the world holds (no world is open yet, an unreadable file): ask again later, and
/// don't save over it.
pub fn load_registry(host: &dyn ServerHost) -> Result<WaystoneRegistry, ConfigFileError> {
    let parse = |bytes: Vec<u8>| WaystoneRegistry::from_save_string(&String::from_utf8_lossy(&bytes));
    match world_files(host).read(&ConfigPath::new(SAVE_FILE)?) {
        Err(ConfigFileError::NotFound) => {
            let mut reg = parse(legacy_save(host).unwrap_or_default());
            // Its cooldowns end at a unix time, not at an age of the world.
            reg.players.values_mut().for_each(|player| player.cooldowns.clear());
            Ok(reg)
        }
        read => Ok(parse(read?)),
    }
}

/// What 0.1.0-alpha.1 saved in `<world>/waystones/`; the next save writes it to the new place.
#[cfg(not(target_arch = "wasm32"))]
fn legacy_save(host: &dyn ServerHost) -> Option<Vec<u8>> {
    std::fs::read(host.world_dir()?.join("waystones").join(SAVE_FILE)).ok()
}

/// A wasm mod has no path in the game's file system, and no wasm build saved there.
#[cfg(target_arch = "wasm32")]
fn legacy_save(_: &dyn ServerHost) -> Option<Vec<u8>> {
    None
}

/// Format a human-readable list of destination waystones for chat selection.
pub fn format_waystone_list(
    from: &GlobalPos,
    targets: &[&WaystoneRecord],
    show_cost_fn: impl Fn(&WaystoneRecord) -> i32,
) -> Vec<String> {
    if targets.is_empty() {
        return vec!["No waystones available.".into()];
    }
    let mut lines = Vec::with_capacity(targets.len() + 1);
    lines.push(format!("Waystones ({}):", targets.len()));
    for w in targets {
        let tag = match w.kind {
            WaystoneKind::FleetingMemorial => " [Memorial]",
            WaystoneKind::Sharestone(_) => " [Share]",
            _ => match w.visibility {
                crate::rules::WaystoneVisibility::Global => " [Global]",
                crate::rules::WaystoneVisibility::Shared => " [Shared]",
                crate::rules::WaystoneVisibility::Activation => "",
            },
        };
        let cost = show_cost_fn(w);
        let cost_txt = if cost > 0 {
            format!(" ({cost} XP lvl)")
        } else {
            " (free)".into()
        };
        let dist = format_distance(from, &w.pos);
        lines.push(format!(
            "  #{} {}{} — {} [{}, {}, {}]{} -> /waystones teleport {}",
            w.id, w.name, tag, dist, w.pos.pos[0], w.pos.pos[1], w.pos.pos[2], cost_txt, w.id
        ));
    }
    lines
}

/// The open world of a test: its files by path, nothing while no world is open.
#[cfg(test)]
pub mod test_world {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    pub type Saved = BTreeMap<String, Vec<u8>>;

    thread_local! {
        static OPEN: RefCell<Option<Saved>> = const { RefCell::new(None) };
    }

    /// Opens `next` (none: no world) and hands back the files of the world before.
    pub fn open(next: Option<Saved>) -> Option<Saved> {
        OPEN.with(|world| world.replace(next))
    }

    pub struct Files;

    impl ConfigFiles for Files {
        fn read(&self, file: &ConfigPath) -> Result<Vec<u8>, ConfigFileError> {
            OPEN.with_borrow(|world| {
                let files = world.as_ref().ok_or(ConfigFileError::NoWorld)?;
                files.get(file.as_str()).cloned().ok_or(ConfigFileError::NotFound)
            })
        }

        fn write(&self, file: &ConfigPath, bytes: &[u8]) -> Result<(), ConfigFileError> {
            OPEN.with_borrow_mut(|world| {
                let files = world.as_mut().ok_or(ConfigFileError::NoWorld)?;
                files.insert(file.as_str().to_string(), bytes.to_vec());
                Ok(())
            })
        }

        fn list(&self, _: &ConfigPath, _: Option<&str>, _: u32) -> Result<Vec<ConfigEntry>, ConfigFileError> {
            unimplemented!("the registry lists no folder")
        }

        fn stat(&self, _: &ConfigPath) -> Result<Option<ConfigStat>, ConfigFileError> {
            unimplemented!("the registry asks for no file's state")
        }

        fn delete(&self, _: &ConfigPath) -> Result<(), ConfigFileError> {
            unimplemented!("the registry deletes no file")
        }
    }
}
