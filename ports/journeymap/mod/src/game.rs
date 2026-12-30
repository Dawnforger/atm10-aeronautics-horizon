//! Thin helpers bridging pure `rules` and Horizon host traits.

use mod_api::*;

use crate::rules::{
    self, MinimapConfig, MinimapCorner, ServerPermissions, WaypointConfig, WaypointStore,
};

/// Filename used inside `host.world_data_files()` (`horizon-mod-data` / world data).
pub const WAYPOINTS_FILE: &str = "waypoints.jm";

/// Filename used inside `host.world_data_files()` for server admin permissions.
pub const PERMISSIONS_FILE: &str = "server_permissions.jm";

/// Setting keys registered under `journeymap`.
pub const SET_MINIMAP_ENABLED: &str = "minimap.enabled";
pub const SET_MINIMAP_CORNER: &str = "minimap.corner";
pub const SET_MINIMAP_ROUND: &str = "minimap.round";
pub const SET_MINIMAP_ROTATE: &str = "minimap.rotate";
pub const SET_MINIMAP_SIZE_PERCENT: &str = "minimap.size_percent";
pub const SET_MINIMAP_ZOOM_LEVEL: &str = "minimap.zoom_level";
pub const SET_WP_SHOW_MINIMAP: &str = "waypoint.show_on_minimap";
pub const SET_WP_CREATE_DEATH: &str = "waypoint.create_deathpoints";
pub const SET_WP_AUTO_REMOVE_DEATH: &str = "waypoint.auto_remove_deathpoints";
pub const SET_WP_AUTO_REMOVE_DEATH_DIST: &str = "waypoint.auto_remove_death_distance";
pub const SET_WP_AUTO_REMOVE_TEMP_DIST: &str = "waypoint.auto_remove_temp_distance";
pub const SET_WP_WHOLE_TP: &str = "waypoint.whole_number_teleport";
pub const SET_WP_MIN_DISTANCE: &str = "waypoint.min_distance";
pub const SET_WP_MAX_DISTANCE: &str = "waypoint.max_distance";

/// Key mapping IDs registered under `journeymap`.
pub const KEY_MINIMAP_TOGGLE: &str = "minimap_toggle";
pub const KEY_ZOOM_IN: &str = "zoom_in";
pub const KEY_ZOOM_OUT: &str = "zoom_out";
pub const KEY_TOGGLE_SHAPE: &str = "toggle_shape";
pub const KEY_CREATE_WP: &str = "create_waypoint";
pub const KEY_TOGGLE_WAYPOINTS: &str = "toggle_waypoints";
pub const KEY_TOGGLE_ROTATE: &str = "toggle_rotate";
pub const KEY_CYCLE_CORNER: &str = "cycle_corner";

/// Convert our pure corner enum to Horizon's `Corner`.
pub fn to_horizon_corner(corner: MinimapCorner) -> Corner {
    match corner {
        MinimapCorner::TopLeft => Corner::TopLeft,
        MinimapCorner::TopRight => Corner::TopRight,
        MinimapCorner::BottomLeft => Corner::BottomLeft,
        MinimapCorner::BottomRight => Corner::BottomRight,
    }
}

/// Read a boolean mod setting with a fallback default.
pub fn read_bool(host: &dyn Host, key: &str, default: bool) -> bool {
    match host.setting(rules::MOD_ID, key).as_deref() {
        Some("true" | "1") => true,
        Some("false" | "0") => false,
        _ => default,
    }
}

/// Read a numeric mod setting as `f64` with a fallback default.
pub fn read_f64(host: &dyn Host, key: &str, default: f64) -> f64 {
    host.setting(rules::MOD_ID, key)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(default)
}

/// Load `MinimapConfig` from Horizon settings.
pub fn load_minimap_config(host: &dyn Host) -> MinimapConfig {
    let mut cfg = MinimapConfig::default();
    cfg.enabled = read_bool(host, SET_MINIMAP_ENABLED, cfg.enabled);
    if let Some(raw) = host.setting(rules::MOD_ID, SET_MINIMAP_CORNER) {
        if let Some(corner) = MinimapCorner::from_name(&raw) {
            cfg.corner = corner;
        } else if let Ok(idx) = raw.trim().parse::<usize>() {
            cfg.corner = MinimapCorner::from_index(idx);
        }
    }
    cfg.round = read_bool(host, SET_MINIMAP_ROUND, cfg.round);
    cfg.rotate_with_player = read_bool(host, SET_MINIMAP_ROTATE, cfg.rotate_with_player);
    cfg.set_size_percent(read_f64(host, SET_MINIMAP_SIZE_PERCENT, cfg.size_percent as f64).round() as i32);
    cfg.set_zoom_level(read_f64(host, SET_MINIMAP_ZOOM_LEVEL, cfg.zoom_level as f64).round() as i32);
    cfg.show_waypoints = read_bool(host, SET_WP_SHOW_MINIMAP, cfg.show_waypoints);
    cfg
}

/// Load `WaypointConfig` from Horizon settings.
pub fn load_waypoint_config(host: &dyn Host) -> WaypointConfig {
    let mut cfg = WaypointConfig::default();
    cfg.create_deathpoints = read_bool(host, SET_WP_CREATE_DEATH, cfg.create_deathpoints);
    cfg.auto_remove_deathpoints =
        read_bool(host, SET_WP_AUTO_REMOVE_DEATH, cfg.auto_remove_deathpoints);
    cfg.auto_remove_deathpoint_distance = WaypointConfig::clamp_distance(
        read_f64(
            host,
            SET_WP_AUTO_REMOVE_DEATH_DIST,
            cfg.auto_remove_deathpoint_distance as f64,
        )
        .round() as i32,
    );
    cfg.auto_remove_temp_distance = WaypointConfig::clamp_distance(
        read_f64(
            host,
            SET_WP_AUTO_REMOVE_TEMP_DIST,
            cfg.auto_remove_temp_distance as f64,
        )
        .round() as i32,
    );
    cfg.whole_number_teleport = read_bool(host, SET_WP_WHOLE_TP, cfg.whole_number_teleport);
    cfg.min_distance = WaypointConfig::clamp_render_distance(
        read_f64(host, SET_WP_MIN_DISTANCE, cfg.min_distance as f64).round() as i32,
    );
    cfg.max_distance = WaypointConfig::clamp_render_distance(
        read_f64(host, SET_WP_MAX_DISTANCE, cfg.max_distance as f64).round() as i32,
    );
    cfg.normalize_render_bounds();
    cfg
}

/// Persist server admin permissions to Horizon's per-world mod data directory.
pub fn save_permissions(
    host: &dyn ServerHost,
    perms: &ServerPermissions,
) -> Result<(), ConfigFileError> {
    let path = ConfigPath::new(PERMISSIONS_FILE)?;
    let bytes = perms.serialize().into_bytes();
    host.world_data_files().write(&path, &bytes)
}

/// Load server admin permissions from Horizon's per-world mod data directory.
/// Returns `Ok(None)` when no file exists yet.
pub fn load_permissions(host: &dyn ServerHost) -> Result<Option<ServerPermissions>, String> {
    let path = ConfigPath::new(PERMISSIONS_FILE).map_err(|e| format!("{e:?}"))?;
    let stat = host.world_data_files().stat(&path).map_err(|e| format!("{e:?}"))?;
    if stat.is_none() {
        return Ok(None);
    }
    let bytes = host
        .world_data_files()
        .read(&path)
        .map_err(|e| format!("{e:?}"))?;
    let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    let perms = ServerPermissions::deserialize(&text).map_err(|e| e.to_owned())?;
    Ok(Some(perms))
}

/// Effective operator level for a command invocation (console/control source = 4).
pub fn command_op_level(host: &dyn ServerHost, cmd: &CommandInvocation) -> u8 {
    match cmd.player() {
        Some(player) => player.permission_level(host).unwrap_or(0),
        None => 4,
    }
}

/// Persist the waypoint store to Horizon's per-world mod data directory.
pub fn save_store(host: &dyn ServerHost, store: &mut WaypointStore) -> Result<(), ConfigFileError> {
    let path = ConfigPath::new(WAYPOINTS_FILE)?;
    let bytes = store.serialize().into_bytes();
    host.world_data_files().write(&path, &bytes)?;
    store.mark_clean();
    Ok(())
}

/// Load the waypoint store from Horizon's per-world mod data directory.
/// Returns `Ok(None)` when no file exists yet.
pub fn load_store(host: &dyn ServerHost) -> Result<Option<WaypointStore>, String> {
    let path = ConfigPath::new(WAYPOINTS_FILE).map_err(|e| format!("{e:?}"))?;
    let stat = host.world_data_files().stat(&path).map_err(|e| format!("{e:?}"))?;
    if stat.is_none() {
        return Ok(None);
    }
    let bytes = host
        .world_data_files()
        .read(&path)
        .map_err(|e| format!("{e:?}"))?;
    let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    let store = WaypointStore::deserialize(&text).map_err(|e| e.to_owned())?;
    Ok(Some(store))
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Reply to the active command source (feedback channel).
pub fn reply(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Fail the active command source with a plain red failure message.
#[cfg(not(test))]
pub fn fail(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.mod_command_fail(Text::literal(text.into()));
}

/// Under unit tests `FakeHost` does not stub `ServerHost::mod_command_fail`, so
/// capture failures into the command feedback channel for direct assertions.
#[cfg(test)]
pub fn fail(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host
        .commands()
        .feedback(Text::literal(format!("ERROR: {}", text.into())));
}

/// Extract a string argument (`word`, `text`, or `id`).
pub fn arg_string(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        _ => None,
    }
}

/// Extract an integer argument.
pub fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match cmd.argument(name)? {
        CommandArgumentValue::Integer(v) => Some(*v),
        CommandArgumentValue::Long(v) => i32::try_from(*v).ok(),
        _ => None,
    }
}

/// Extract a `block_pos` argument.
pub fn arg_block_pos(cmd: &CommandInvocation, name: &str) -> Option<[i32; 3]> {
    match cmd.argument(name)? {
        CommandArgumentValue::BlockPos(pos) => Some(*pos),
        CommandArgumentValue::Vec3(p) => Some([p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32]),
        _ => None,
    }
}

/// Convert a Horizon `DimensionKey` into a canonical namespaced string.
/// Fast-paths the three vanilla dimensions before consulting the host table.
pub fn dimension_string(host: &dyn Host, dim: DimensionKey) -> String {
    if dim == DimensionKey::OVERWORLD {
        rules::DIM_OVERWORLD.to_owned()
    } else if dim == DimensionKey::NETHER {
        rules::DIM_NETHER.to_owned()
    } else if dim == DimensionKey::END {
        rules::DIM_END.to_owned()
    } else {
        dim.id(host).unwrap_or_else(|| rules::DIM_OVERWORLD.to_owned())
    }
}

/// Build a `MinimapMarker` from a domain `Waypoint`.
pub fn waypoint_to_marker(wp: &rules::Waypoint) -> MinimapMarker {
    let mut marker = MinimapMarker::new([wp.x as f64 + 0.5, wp.z as f64 + 0.5]);
    marker.dimension = Some(wp.dimension.clone());
    marker.rgb = wp.color & 0xFF_FFFF;
    marker.label = rules::truncate_marker_label(&wp.name);
    marker.clamp_to_edge = wp.group.clamp_to_edge();
    marker
}

/// Append vanilla locator bar waypoints (if any) as minimap markers.
pub fn push_vanilla_locator_markers(host: &dyn ClientHost, markers: &mut Vec<MinimapMarker>) {
    let Some(list) = host.client_session().client_waypoints() else {
        return;
    };
    for entry in list.entries {
        if markers.len() >= rules::MAX_MINIMAP_MARKERS {
            break;
        }
        let at = match entry.target {
            ClientWaypointTarget::Block(pos) => [pos.x as f64 + 0.5, pos.z as f64 + 0.5],
            ClientWaypointTarget::Chunk([cx, cz]) => [(cx * 16 + 8) as f64, (cz * 16 + 8) as f64],
            _ => continue,
        };
        let mut marker = MinimapMarker::new(at);
        marker.rgb = entry.color.unwrap_or(0xFF_FFFF) & 0xFF_FFFF;
        marker.label = match entry.id {
            ClientWaypointId::Name(name) => rules::truncate_marker_label(&name),
            ClientWaypointId::Uuid(_) => String::new(),
            _ => String::new(),
        };
        marker.clamp_to_edge = true;
        markers.push(marker);
    }
}
