//! Thin helpers bridging pure `rules` and Horizon `ServerHost` traits.

use crate::rules::{GlobalPos, WaystoneKind, WaystoneRecord, WaystoneRegistry, format_distance};
use mod_api::*;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Current unix timestamp in seconds (used for wall-clock cooldowns matching Waystones).
pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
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

/// Path to the persistent waystone registry file inside the active world directory.
pub fn save_path(host: &dyn ServerHost) -> Option<PathBuf> {
    Some(host.world_dir()?.join("waystones").join("registry.tsv"))
}

/// Atomically persist the registry to disk.
pub fn save_registry(host: &dyn ServerHost, reg: &WaystoneRegistry) -> bool {
    let Some(path) = save_path(host) else {
        return false;
    };
    if let Some(parent) = path.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    let tmp = path.with_extension("tsv.tmp");
    if std::fs::write(&tmp, reg.to_save_string()).is_err() {
        return false;
    }
    std::fs::rename(&tmp, &path).is_ok()
}

/// Load the registry from disk if a save file exists.
pub fn load_registry(host: &dyn ServerHost) -> Option<WaystoneRegistry> {
    let path = save_path(host)?;
    let raw = std::fs::read_to_string(path).ok()?;
    Some(WaystoneRegistry::from_save_string(&raw))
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
