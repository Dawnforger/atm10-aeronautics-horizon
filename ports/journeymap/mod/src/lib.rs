//! Horizon port of Journeymap (`journeymap`).
//!
//! Clean-room Rust rewrite matching JourneyMap 6.0.9 behavior using Horizon's
//! native minimap, markers, key mappings, settings, commands, and per-world
//! bulk data persistence APIs. No upstream ARR assets are bundled.

pub mod rules;
mod game;

use std::sync::{Mutex, MutexGuard};

use mod_api::*;

use crate::rules::{
    GLOBAL_OWNER, MinimapConfig, ServerPermissions, TeleportDecision, WaypointConfig,
    WaypointGroup, WaypointStore,
};

/// Shared runtime state across server and client hooks.
#[derive(Debug)]
struct RuntimeState {
    store: WaypointStore,
    store_loaded: bool,
    perms: ServerPermissions,
    perms_loaded: bool,
    persist_enabled: bool,
    tick_counter: u64,
    active_player_uuid: Option<u128>,
    client_minimap: Option<MinimapConfig>,
    client_wp_cfg: Option<WaypointConfig>,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            store: WaypointStore::new(),
            store_loaded: false,
            perms: ServerPermissions::default(),
            perms_loaded: false,
            persist_enabled: true,
            tick_counter: 0,
            active_player_uuid: None,
            client_minimap: None,
            client_wp_cfg: None,
        }
    }
}

/// Horizon mod entrypoint for Journeymap.
#[derive(Default)]
pub struct Journeymap {
    state: Mutex<RuntimeState>,
}

impl Journeymap {
    fn lock_state(&self) -> MutexGuard<'_, RuntimeState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn ensure_loaded(&self, host: &dyn ServerHost) {
        let (store_ready, perms_ready) = {
            let st = self.lock_state();
            (st.store_loaded, st.perms_loaded)
        };
        if !store_ready {
            match game::load_store(host) {
                Ok(Some(loaded)) => {
                    let mut st = self.lock_state();
                    st.store = loaded;
                    st.store_loaded = true;
                }
                Ok(None) | Err(_) => {
                    // Keep in-memory store active (e.g. FakeHost without writable fs or fresh world)
                    self.lock_state().store_loaded = true;
                }
            }
        }
        if !perms_ready {
            match game::load_permissions(host) {
                Ok(Some(loaded)) => {
                    let mut st = self.lock_state();
                    st.perms = loaded;
                    st.perms_loaded = true;
                }
                Ok(None) | Err(_) => {
                    self.lock_state().perms_loaded = true;
                }
            }
        }
    }

    fn persist_if_dirty(&self, host: &dyn ServerHost, force: bool) -> Result<(), ConfigFileError> {
        let mut st = self.lock_state();
        if !st.persist_enabled || (!force && !st.store.is_dirty()) {
            return Ok(());
        }
        game::save_store(host, &mut st.store)
    }

    fn persist_permissions(&self, host: &dyn ServerHost) -> Result<(), ConfigFileError> {
        let st = self.lock_state();
        if !st.persist_enabled {
            return Ok(());
        }
        game::save_permissions(host, &st.perms)
    }

    fn can_create_personal_wp(&self, host: &mut dyn ServerHost, op_level: u8) -> bool {
        let perms = self.lock_state().perms.clone();
        if !perms.allow_waypoints.allows(op_level) {
            game::fail(host, "Waypoints are disabled by server admin settings.");
            return false;
        }
        if perms.global_waypoints_only && op_level < 2 {
            game::fail(
                host,
                "Only global waypoints are allowed by server admin settings.",
            );
            return false;
        }
        true
    }

    fn handle_jm_command_with_op(
        &self,
        host: &mut dyn ServerHost,
        cmd: &CommandInvocation,
        op_level: u8,
    ) -> bool {
        let lits: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
        if !matches!(lits.first().copied(), Some("jm" | "journeymap")) {
            return false;
        }

        self.ensure_loaded(host);

        let sub = lits.get(1).copied().unwrap_or("help");
        match sub {
            "help" => {
                let owner = cmd.player().map(|p| p.uuid()).unwrap_or(GLOBAL_OWNER);
                let count = self.lock_state().store.list_visible(owner, None).len();
                game::reply(
                    host,
                    format!(
                        "JourneyMap (Horizon clean-room port) — {count} visible waypoint(s).\n\
                         /jm pos [share] | /jm wp here <name> [color] | /jm wp add <name> <x> <y> <z> [color]\n\
                         /jm wp create <name> <dim> <x y z> <color> | /jm wp temp here|add ... | /jm wp list [dim]\n\
                         /jm wp group <group> [dim] | /jm wp edit rename|color|move|group ... | /jm wp info <name>\n\
                         /jm wp delete <name> | /jm wp toggle <name> | /jm wp tp <name> | /jm wp share <name>\n\
                         /jm wp export [dim] | /jm wp clear deaths|temp | /jm wp convert <x> <z> <dim>\n\
                         /jm wp save | /jm wp reload | /jm wp global list|add|delete | /jm admin show|set|reset (op 2)"
                    ),
                );
                true
            }
            "pos" => {
                let hide_coords = self.lock_state().perms.hide_coordinates;
                if hide_coords && op_level < 2 {
                    game::fail(host, "Coordinate display is hidden by server admin settings.");
                    return true;
                }
                let dim = game::dimension_string(host, cmd.dimension);
                let x = cmd.position[0].floor() as i32;
                let y = cmd.position[1].floor() as i32;
                let z = cmd.position[2].floor() as i32;
                if lits.get(2).copied() == Some("share") {
                    let sender = cmd
                        .player()
                        .and_then(|p| p.name(host))
                        .unwrap_or_else(|| "Server".to_owned());
                    let line = format!(
                        "[JourneyMap] {sender} is at [name:\"{sender}\", x:{x}, y:{y}, z:{z}, dim:{dim}]"
                    );
                    let _ = host.messages().broadcast(Text::literal(line.clone()));
                    game::reply(host, line);
                    return true;
                }
                let extra = rules::convert_nether_overworld(x, z, &dim)
                    .map(|(other, ox, oz)| {
                        format!(
                            " ({}: {ox}, {oz})",
                            rules::short_dimension_name(&other)
                        )
                    })
                    .unwrap_or_default();
                game::reply(host, format!("Position: {x}, {y}, {z} in {dim}{extra}"));
                true
            }
            "admin" => self.handle_admin_subcommand(host, cmd, &lits, op_level),
            "waypoint" | "wp" => {
                let action = lits.get(2).copied().unwrap_or("list");
                self.handle_waypoint_subcommand(host, cmd, action, &lits, op_level)
            }
            _ => {
                game::fail(host, format!("Unknown JourneyMap subcommand: {sub}. Try /jm help."));
                true
            }
        }
    }

    fn get_client_minimap(&self, host: &dyn ClientHost) -> MinimapConfig {
        let cached = self.lock_state().client_minimap.clone();
        if let Some(cfg) = cached {
            return cfg;
        }
        let cfg = game::load_minimap_config(host);
        self.lock_state().client_minimap = Some(cfg.clone());
        cfg
    }

    fn get_client_wp_cfg(&self, host: &dyn ClientHost) -> WaypointConfig {
        let cached = self.lock_state().client_wp_cfg.clone();
        if let Some(cfg) = cached {
            return cfg;
        }
        let cfg = game::load_waypoint_config(host);
        self.lock_state().client_wp_cfg = Some(cfg.clone());
        cfg
    }

    fn handle_chat_waypoint(&self, raw_text: &str) -> Option<Text> {
        let parsed = rules::parse_waypoint_string(raw_text)?;
        let cmd = rules::suggest_create_command(&parsed);
        let msg = format!(
            "[JourneyMap] Detected shared waypoint '{}' at {}, {}, {} in {} — save with: {cmd}",
            parsed.name, parsed.x, parsed.y, parsed.z, parsed.dimension
        );
        Some(Text::literal(msg))
    }

    fn build_minimap(&self, cfg: &MinimapConfig) -> Option<Minimap> {
        if !cfg.enabled {
            return None;
        }
        Some(Minimap {
            corner: game::to_horizon_corner(cfg.corner),
            size: cfg.gui_size_px(),
            blocks_per_pixel: cfg.blocks_per_pixel(),
            rotate: cfg.rotate_with_player,
            round: cfg.round,
        })
    }

    fn collect_minimap_markers(
        &self,
        mm_cfg: &MinimapConfig,
        wp_cfg: &WaypointConfig,
        dim: &str,
        origin: [f64; 3],
        out: &mut Vec<MinimapMarker>,
    ) {
        if !mm_cfg.enabled || !mm_cfg.show_waypoints {
            return;
        }
        let st = self.lock_state();
        let owner = st.active_player_uuid.unwrap_or(GLOBAL_OWNER);
        for wp in st.store.minimap_candidates(owner, dim, origin, wp_cfg) {
            if out.len() >= rules::MAX_MINIMAP_MARKERS {
                break;
            }
            out.push(game::waypoint_to_marker(wp));
        }
    }

    fn server_chat_inner(&self, host: &mut dyn ServerHost, event: &mut ServerChatEvent<'_>) -> Flow {
        if !host.on(rules::MOD_ID) {
            return Flow::Continue;
        }
        if let Some(reply) = self.handle_chat_waypoint(event.raw_text) {
            event.replies.push(reply);
        }
        Flow::Continue
    }

    fn handle_jm_command(
        &self,
        host: &mut dyn ServerHost,
        cmd: &CommandInvocation,
    ) -> bool {
        let op_level = game::command_op_level(host, cmd);
        self.handle_jm_command_with_op(host, cmd, op_level)
    }

    fn handle_admin_subcommand(
        &self,
        host: &mut dyn ServerHost,
        cmd: &CommandInvocation,
        lits: &[&str],
        op_level: u8,
    ) -> bool {
        if op_level < 2 {
            game::fail(host, "JourneyMap admin commands require operator level 2.");
            return true;
        }
        let action = lits.get(2).copied().unwrap_or("show");
        match action {
            "show" => {
                let lines = self.lock_state().perms.summary_lines();
                game::reply(
                    host,
                    format!("JourneyMap server permissions:\n{}", lines.join("\n")),
                );
                true
            }
            "set" => {
                let (Some(option), Some(value)) = (
                    game::arg_string(cmd, "option"),
                    game::arg_string(cmd, "value"),
                ) else {
                    game::fail(
                        host,
                        format!(
                            "Usage: /jm admin set <option> <value>. Options: {}",
                            rules::ServerPermissions::OPTION_KEYS.join(", ")
                        ),
                    );
                    return true;
                };
                let result = self.lock_state().perms.set_field(&option, &value);
                match result {
                    Ok(norm_val) => {
                        let _ = self.persist_permissions(host);
                        game::reply(host, format!("Set {option} = {norm_val}."));
                    }
                    Err(msg) => {
                        game::fail(
                            host,
                            format!(
                                "{msg} Valid options: {}",
                                rules::ServerPermissions::OPTION_KEYS.join(", ")
                            ),
                        );
                    }
                }
                true
            }
            "reset" => {
                self.lock_state().perms = ServerPermissions::default();
                let _ = self.persist_permissions(host);
                game::reply(host, "JourneyMap server permissions reset to defaults.");
                true
            }
            _ => {
                game::fail(host, "Usage: /jm admin show|set|reset");
                true
            }
        }
    }

    fn handle_waypoint_subcommand(
        &self,
        host: &mut dyn ServerHost,
        cmd: &CommandInvocation,
        action: &str,
        lits: &[&str],
        op_level: u8,
    ) -> bool {
        let player_ref = cmd.player();
        let owner = player_ref.map(|p| p.uuid()).unwrap_or(GLOBAL_OWNER);
        let current_dim = game::dimension_string(host, cmd.dimension);
        let block_pos = [
            cmd.position[0].floor() as i32,
            cmd.position[1].floor() as i32,
            cmd.position[2].floor() as i32,
        ];

        match action {
            "list" => {
                let dim_filter = game::arg_string(cmd, "dimension");
                let lines: Vec<String> = {
                    let st = self.lock_state();
                    st.store
                        .list_visible(owner, dim_filter.as_deref())
                        .into_iter()
                        .map(|wp| {
                            let flag = if wp.enabled { "" } else { " [off]" };
                            let grp = match wp.group {
                                WaypointGroup::Default => String::new(),
                                ref g => format!(" ({})", g.display_name()),
                            };
                            format!(
                                "- {} [{}, {}, {}] {} {}{}{}",
                                wp.name,
                                wp.x,
                                wp.y,
                                wp.z,
                                rules::short_dimension_name(&wp.dimension),
                                rules::format_hex_color(wp.color),
                                grp,
                                flag
                            )
                        })
                        .collect()
                };
                if lines.is_empty() {
                    game::reply(host, "No waypoints found.");
                } else {
                    game::reply(
                        host,
                        format!("Waypoints ({}):\n{}", lines.len(), lines.join("\n")),
                    );
                }
                true
            }
            "group" => {
                let Some(group_raw) = game::arg_string(cmd, "group") else {
                    game::fail(host, "Usage: /jm wp group <group> [dimension]");
                    return true;
                };
                let group = WaypointGroup::parse(&group_raw);
                let dim_filter = game::arg_string(cmd, "dimension");
                let lines: Vec<String> = {
                    let st = self.lock_state();
                    st.store
                        .list_by_group(owner, &group, dim_filter.as_deref())
                        .into_iter()
                        .map(|wp| {
                            let flag = if wp.enabled { "" } else { " [off]" };
                            format!(
                                "- {} [{}, {}, {}] {} {}{}",
                                wp.name,
                                wp.x,
                                wp.y,
                                wp.z,
                                rules::short_dimension_name(&wp.dimension),
                                rules::format_hex_color(wp.color),
                                flag
                            )
                        })
                        .collect()
                };
                if lines.is_empty() {
                    game::reply(
                        host,
                        format!("No waypoints in group '{}'.", group.display_name()),
                    );
                } else {
                    game::reply(
                        host,
                        format!(
                            "Group '{}' ({}):\n{}",
                            group.display_name(),
                            lines.len(),
                            lines.join("\n")
                        ),
                    );
                }
                true
            }
            "export" => {
                let dim_filter = game::arg_string(cmd, "dimension");
                let lines = self
                    .lock_state()
                    .store
                    .export_share_lines(owner, dim_filter.as_deref());
                if lines.is_empty() {
                    game::reply(host, "No waypoints to export.");
                } else {
                    game::reply(
                        host,
                        format!("Exported {} waypoint(s):\n{}", lines.len(), lines.join("\n")),
                    );
                }
                true
            }
            "here" => {
                if !self.can_create_personal_wp(host, op_level) {
                    return true;
                }
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let color_arg = game::arg_string(cmd, "color");
                let color = match color_arg.as_deref() {
                    Some(raw) => match rules::parse_color(raw) {
                        Some(c) => Some(c),
                        None => {
                            game::fail(host, format!("Invalid color: {raw}. Use a color name or RRGGBB hex."));
                            return true;
                        }
                    },
                    None => None,
                };
                let wp = {
                    let mut st = self.lock_state();
                    let tick = st.tick_counter;
                    st.store.add(
                        owner,
                        name,
                        block_pos,
                        &current_dim,
                        color,
                        WaypointGroup::Default,
                        "command",
                        tick,
                    )
                };
                let _ = self.persist_if_dirty(host, false);
                game::reply(
                    host,
                    format!(
                        "Created waypoint '{}' at {}, {}, {} in {} ({})",
                        wp.name,
                        wp.x,
                        wp.y,
                        wp.z,
                        wp.dimension,
                        rules::format_hex_color(wp.color)
                    ),
                );
                true
            }
            "add" => {
                if !self.can_create_personal_wp(host, op_level) {
                    return true;
                }
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let (Some(x), Some(y), Some(z)) = (
                    game::arg_int(cmd, "x"),
                    game::arg_int(cmd, "y"),
                    game::arg_int(cmd, "z"),
                ) else {
                    game::fail(host, "Missing x y z coordinates.");
                    return true;
                };
                let color_arg = game::arg_string(cmd, "color");
                let color = match color_arg.as_deref() {
                    Some(raw) => match rules::parse_color(raw) {
                        Some(c) => Some(c),
                        None => {
                            game::fail(host, format!("Invalid color: {raw}. Use a color name or RRGGBB hex."));
                            return true;
                        }
                    },
                    None => None,
                };
                let wp = {
                    let mut st = self.lock_state();
                    let tick = st.tick_counter;
                    st.store.add(
                        owner,
                        name,
                        [x, y, z],
                        &current_dim,
                        color,
                        WaypointGroup::Default,
                        "command",
                        tick,
                    )
                };
                let _ = self.persist_if_dirty(host, false);
                game::reply(
                    host,
                    format!(
                        "Created waypoint '{}' at {}, {}, {} in {} ({})",
                        wp.name,
                        wp.x,
                        wp.y,
                        wp.z,
                        wp.dimension,
                        rules::format_hex_color(wp.color)
                    ),
                );
                true
            }
            "temp" => {
                if !self.can_create_personal_wp(host, op_level) {
                    return true;
                }
                let taction = lits.get(3).copied().unwrap_or("here");
                let pos = match taction {
                    "here" => block_pos,
                    "add" => {
                        let (Some(x), Some(y), Some(z)) = (
                            game::arg_int(cmd, "x"),
                            game::arg_int(cmd, "y"),
                            game::arg_int(cmd, "z"),
                        ) else {
                            game::fail(host, "Usage: /jm wp temp add <name> <x> <y> <z> [color]");
                            return true;
                        };
                        [x, y, z]
                    }
                    _ => {
                        game::fail(host, "Usage: /jm wp temp here|add ...");
                        return true;
                    }
                };
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let color_arg = game::arg_string(cmd, "color");
                let color = match color_arg.as_deref() {
                    Some(raw) => match rules::parse_color(raw) {
                        Some(c) => Some(c),
                        None => {
                            game::fail(host, format!("Invalid color: {raw}. Use a color name or RRGGBB hex."));
                            return true;
                        }
                    },
                    None => None,
                };
                let wp = {
                    let mut st = self.lock_state();
                    let tick = st.tick_counter;
                    st.store.add(
                        owner,
                        name,
                        pos,
                        &current_dim,
                        color,
                        WaypointGroup::Temp,
                        "temp",
                        tick,
                    )
                };
                game::reply(
                    host,
                    format!(
                        "Created temp waypoint '{}' at {}, {}, {} in {} ({})",
                        wp.name,
                        wp.x,
                        wp.y,
                        wp.z,
                        wp.dimension,
                        rules::format_hex_color(wp.color)
                    ),
                );
                true
            }
            "create" => {
                if !self.can_create_personal_wp(host, op_level) {
                    return true;
                }
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let dim = game::arg_string(cmd, "dimension").unwrap_or(current_dim);
                let Some(pos) = game::arg_block_pos(cmd, "pos") else {
                    game::fail(host, "Missing block position.");
                    return true;
                };
                let color_arg = game::arg_string(cmd, "color");
                let color = match color_arg.as_deref() {
                    Some(raw) => match rules::parse_color(raw) {
                        Some(c) => Some(c),
                        None => {
                            game::fail(host, format!("Invalid color: {raw}. Use a color name or RRGGBB hex."));
                            return true;
                        }
                    },
                    None => None,
                };
                let wp = {
                    let mut st = self.lock_state();
                    let tick = st.tick_counter;
                    st.store.add(
                        owner,
                        name,
                        pos,
                        &dim,
                        color,
                        WaypointGroup::Default,
                        "command",
                        tick,
                    )
                };
                let _ = self.persist_if_dirty(host, false);
                game::reply(
                    host,
                    format!(
                        "Created waypoint '{}' at {}, {}, {} in {} ({})",
                        wp.name,
                        wp.x,
                        wp.y,
                        wp.z,
                        wp.dimension,
                        rules::format_hex_color(wp.color)
                    ),
                );
                true
            }
            "edit" => {
                let eaction = lits.get(3).copied().unwrap_or("");
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Usage: /jm wp edit rename|color|move|group <name> ...");
                    return true;
                };
                match eaction {
                    "rename" => {
                        let Some(new_name) = game::arg_string(cmd, "new_name") else {
                            game::fail(host, "Missing new waypoint name.");
                            return true;
                        };
                        let res = self
                            .lock_state()
                            .store
                            .rename(owner, &name, &new_name, Some(&current_dim));
                        match res {
                            Some(wp) => {
                                let _ = self.persist_if_dirty(host, false);
                                game::reply(
                                    host,
                                    format!("Renamed waypoint '{name}' to '{}'.", wp.name),
                                );
                            }
                            None => game::fail(host, format!("Waypoint '{name}' not found.")),
                        }
                        true
                    }
                    "color" => {
                        let Some(raw_color) = game::arg_string(cmd, "color") else {
                            game::fail(host, "Missing color.");
                            return true;
                        };
                        let Some(rgb) = rules::parse_color(&raw_color) else {
                            game::fail(
                                host,
                                format!("Invalid color: {raw_color}. Use a color name or RRGGBB hex."),
                            );
                            return true;
                        };
                        let res = self
                            .lock_state()
                            .store
                            .set_color(owner, &name, rgb, Some(&current_dim));
                        match res {
                            Some(wp) => {
                                let _ = self.persist_if_dirty(host, false);
                                game::reply(
                                    host,
                                    format!(
                                        "Updated color of '{}' to {}.",
                                        wp.name,
                                        rules::format_hex_color(wp.color)
                                    ),
                                );
                            }
                            None => game::fail(host, format!("Waypoint '{name}' not found.")),
                        }
                        true
                    }
                    "move" => {
                        let (Some(x), Some(y), Some(z)) = (
                            game::arg_int(cmd, "x"),
                            game::arg_int(cmd, "y"),
                            game::arg_int(cmd, "z"),
                        ) else {
                            game::fail(host, "Missing x y z coordinates.");
                            return true;
                        };
                        let res = self
                            .lock_state()
                            .store
                            .set_pos(owner, &name, [x, y, z], Some(&current_dim));
                        match res {
                            Some(wp) => {
                                let _ = self.persist_if_dirty(host, false);
                                game::reply(
                                    host,
                                    format!("Moved '{}' to {}, {}, {}.", wp.name, wp.x, wp.y, wp.z),
                                );
                            }
                            None => game::fail(host, format!("Waypoint '{name}' not found.")),
                        }
                        true
                    }
                    "group" => {
                        let Some(raw_group) = game::arg_string(cmd, "group") else {
                            game::fail(host, "Missing group name.");
                            return true;
                        };
                        let group = WaypointGroup::parse(&raw_group);
                        if matches!(group, WaypointGroup::Global) && op_level < 2 {
                            game::fail(
                                host,
                                "Assigning waypoints to the Global group requires operator level 2.",
                            );
                            return true;
                        }
                        let res = self
                            .lock_state()
                            .store
                            .set_group(owner, &name, group, Some(&current_dim));
                        match res {
                            Some(wp) => {
                                let _ = self.persist_if_dirty(host, false);
                                game::reply(
                                    host,
                                    format!(
                                        "Moved '{}' to group '{}'.",
                                        wp.name,
                                        wp.group.display_name()
                                    ),
                                );
                            }
                            None => game::fail(host, format!("Waypoint '{name}' not found.")),
                        }
                        true
                    }
                    _ => {
                        game::fail(host, "Usage: /jm wp edit rename|color|move|group <name> ...");
                        true
                    }
                }
            }
            "delete" | "remove" => {
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let removed = self
                    .lock_state()
                    .store
                    .remove_by_name(owner, &name, Some(&current_dim));
                match removed {
                    Some(wp) => {
                        let _ = self.persist_if_dirty(host, false);
                        game::reply(host, format!("Deleted waypoint '{}'.", wp.name));
                    }
                    None => {
                        game::fail(host, format!("Waypoint '{name}' not found."));
                    }
                }
                true
            }
            "toggle" => {
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let res = self
                    .lock_state()
                    .store
                    .toggle_enabled(owner, &name, Some(&current_dim));
                match res {
                    Some((wp, enabled)) => {
                        let _ = self.persist_if_dirty(host, false);
                        let state_str = if enabled { "enabled" } else { "disabled" };
                        game::reply(host, format!("Waypoint '{}' is now {state_str}.", wp.name));
                    }
                    None => {
                        game::fail(host, format!("Waypoint '{name}' not found."));
                    }
                }
                true
            }
            "info" => {
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let wp = self
                    .lock_state()
                    .store
                    .find_by_name(owner, &name, Some(&current_dim))
                    .cloned();
                match wp {
                    Some(wp) => {
                        let dist_label = if wp.dimension == current_dim {
                            format!(
                                "{:.1}m",
                                rules::distance_3d(cmd.position, wp.center_pos(false))
                            )
                        } else {
                            "other dimension".to_owned()
                        };
                        let origin_note = if wp.origin.is_empty() || wp.origin == "command" {
                            String::new()
                        } else {
                            format!(" | origin {}", wp.origin)
                        };
                        let conv = wp
                            .converted_coords()
                            .map(|(other, ox, oz)| {
                                format!(
                                    " | {}: {ox}, {oz}",
                                    rules::short_dimension_name(&other)
                                )
                            })
                            .unwrap_or_default();
                        game::reply(
                            host,
                            format!(
                                "{} ({}): {}, {}, {} in {} | color {} | dist {dist_label} | {}{origin_note}{conv}",
                                wp.name,
                                wp.group.display_name(),
                                wp.x,
                                wp.y,
                                wp.z,
                                wp.dimension,
                                rules::format_hex_color(wp.color),
                                if wp.enabled { "enabled" } else { "disabled" },
                            ),
                        );
                    }
                    None => {
                        game::fail(host, format!("Waypoint '{name}' not found."));
                    }
                }
                true
            }
            "tp" => {
                let Some(player) = player_ref else {
                    game::fail(host, "Only players can teleport to waypoints.");
                    return true;
                };
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let wp = self
                    .lock_state()
                    .store
                    .find_by_name(owner, &name, Some(&current_dim))
                    .cloned();
                let Some(wp) = wp else {
                    game::fail(host, format!("Waypoint '{name}' not found."));
                    return true;
                };
                let is_creative = player.game_mode(host) == Some(GameMode::Creative);
                let wp_cfg = game::load_waypoint_config(host);
                let perms = self.lock_state().perms.clone();
                match rules::validate_teleport_with_perms(
                    &wp,
                    &current_dim,
                    op_level,
                    is_creative,
                    &wp_cfg,
                    &perms,
                ) {
                    TeleportDecision::Deny(reason) => {
                        game::fail(host, reason);
                    }
                    TeleportDecision::Allow { dimension, pos } => {
                        let ok = if dimension == current_dim {
                            player.entity().teleport_to(host, pos, None)
                        } else {
                            player.entity().teleport_to_level(host, &dimension, pos, None)
                        };
                        if ok {
                            game::reply(
                                host,
                                format!(
                                    "Teleported to '{}' ({}, {}, {} in {}).",
                                    wp.name, wp.x, wp.y, wp.z, dimension
                                ),
                            );
                        } else {
                            game::fail(host, format!("Failed to teleport to '{}'.", wp.name));
                        }
                    }
                }
                true
            }
            "share" => {
                if !self.lock_state().perms.allow_share && op_level < 2 {
                    game::fail(host, "Sharing waypoints is disabled by server admin settings.");
                    return true;
                }
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let wp = self
                    .lock_state()
                    .store
                    .find_by_name(owner, &name, Some(&current_dim))
                    .cloned();
                match wp {
                    Some(wp) => {
                        let share = wp.format_share_string();
                        let sender = player_ref
                            .and_then(|p| p.name(host))
                            .unwrap_or_else(|| "Server".to_owned());
                        let line = format!("[JourneyMap] {sender} shared waypoint: {share}");
                        let _ = host.messages().broadcast(Text::literal(line.clone()));
                        game::reply(host, line);
                    }
                    None => {
                        game::fail(host, format!("Waypoint '{name}' not found."));
                    }
                }
                true
            }
            "convert" => {
                let (Some(x), Some(z), Some(from_dim)) = (
                    game::arg_int(cmd, "x"),
                    game::arg_int(cmd, "z"),
                    game::arg_string(cmd, "from_dim"),
                ) else {
                    game::fail(host, "Usage: /jm wp convert <x> <z> <from_dim>");
                    return true;
                };
                match rules::convert_nether_overworld(x, z, &from_dim) {
                    Some((target_dim, tx, tz)) => {
                        game::reply(
                            host,
                            format!(
                                "{x}, {z} in {} = {tx}, {tz} in {target_dim}",
                                rules::normalize_dimension(&from_dim)
                            ),
                        );
                    }
                    None => {
                        game::fail(
                            host,
                            format!(
                                "Dimension '{}' does not support Overworld/Nether 8:1 scaling.",
                                from_dim
                            ),
                        );
                    }
                }
                true
            }
            "clear" => {
                let group = match lits.get(3).copied() {
                    Some("deaths") => WaypointGroup::Death,
                    Some("temp") => WaypointGroup::Temp,
                    _ => {
                        game::fail(host, "Usage: /jm wp clear deaths|temp");
                        return true;
                    }
                };
                let label = group.display_name().to_owned();
                let removed = self.lock_state().store.clear_group(owner, &group);
                let _ = self.persist_if_dirty(host, false);
                game::reply(host, format!("Cleared {removed} {label} waypoint(s)."));
                true
            }
            "save" => match self.persist_if_dirty(host, true) {
                Ok(()) => {
                    let count = self.lock_state().store.len();
                    game::reply(host, format!("Saved {count} waypoint(s)."));
                    true
                }
                Err(e) => {
                    game::fail(host, format!("Failed to save waypoints: {e:?}"));
                    true
                }
            },
            "reload" => match game::load_store(host) {
                Ok(Some(loaded)) => {
                    let count = loaded.len();
                    let mut st = self.lock_state();
                    st.store = loaded;
                    st.store_loaded = true;
                    if let Ok(Some(perms)) = game::load_permissions(host) {
                        st.perms = perms;
                        st.perms_loaded = true;
                    }
                    game::reply(host, format!("Waypoints reloaded ({count})."));
                    true
                }
                Ok(None) => {
                    let mut st = self.lock_state();
                    st.store = WaypointStore::new();
                    st.store_loaded = true;
                    game::reply(host, "Waypoints reloaded (0; no saved file yet).");
                    true
                }
                Err(e) => {
                    game::fail(host, format!("Failed to reload waypoints: {e}"));
                    true
                }
            },
            "global" => {
                let gaction = lits.get(3).copied().unwrap_or("list");
                match gaction {
                    "list" => {
                        let lines: Vec<String> = self
                            .lock_state()
                            .store
                            .list_global()
                            .into_iter()
                            .map(|wp| {
                                format!(
                                    "- {} [{}, {}, {}] {} {}",
                                    wp.name,
                                    wp.x,
                                    wp.y,
                                    wp.z,
                                    rules::short_dimension_name(&wp.dimension),
                                    rules::format_hex_color(wp.color)
                                )
                            })
                            .collect();
                        if lines.is_empty() {
                            game::reply(host, "No global waypoints defined.");
                        } else {
                            game::reply(
                                host,
                                format!("Global waypoints ({}):\n{}", lines.len(), lines.join("\n")),
                            );
                        }
                        true
                    }
                    "add" => {
                        if op_level < 2 {
                            game::fail(host, "Managing global waypoints requires operator level 2.");
                            return true;
                        }
                        let Some(name) = game::arg_string(cmd, "name") else {
                            game::fail(host, "Missing waypoint name.");
                            return true;
                        };
                        let (Some(x), Some(y), Some(z)) = (
                            game::arg_int(cmd, "x"),
                            game::arg_int(cmd, "y"),
                            game::arg_int(cmd, "z"),
                        ) else {
                            game::fail(host, "Missing coordinates.");
                            return true;
                        };
                        let dim = game::arg_string(cmd, "dimension").unwrap_or(current_dim);
                        let color_arg = game::arg_string(cmd, "color");
                        let color = match color_arg.as_deref() {
                            Some(raw) => match rules::parse_color(raw) {
                                Some(c) => Some(c),
                                None => {
                                    game::fail(
                                        host,
                                        format!("Invalid color: {raw}. Use a color name or RRGGBB hex."),
                                    );
                                    return true;
                                }
                            },
                            None => None,
                        };
                        let wp = {
                            let mut st = self.lock_state();
                            let tick = st.tick_counter;
                            st.store.add(
                                GLOBAL_OWNER,
                                name,
                                [x, y, z],
                                &dim,
                                color,
                                WaypointGroup::Global,
                                "global",
                                tick,
                            )
                        };
                        let _ = self.persist_if_dirty(host, false);
                        game::reply(
                            host,
                            format!(
                                "Added global waypoint '{}' at {}, {}, {} in {}.",
                                wp.name, wp.x, wp.y, wp.z, wp.dimension
                            ),
                        );
                        true
                    }
                    "delete" => {
                        if op_level < 2 {
                            game::fail(host, "Managing global waypoints requires operator level 2.");
                            return true;
                        }
                        let Some(name) = game::arg_string(cmd, "name") else {
                            game::fail(host, "Missing waypoint name.");
                            return true;
                        };
                        let removed = self
                            .lock_state()
                            .store
                            .remove_by_name(GLOBAL_OWNER, &name, None);
                        match removed {
                            Some(wp) => {
                                let _ = self.persist_if_dirty(host, false);
                                game::reply(host, format!("Deleted global waypoint '{}'.", wp.name));
                            }
                            None => game::fail(host, format!("Global waypoint '{name}' not found.")),
                        }
                        true
                    }
                    _ => {
                        game::fail(host, "Usage: /jm wp global list|add|delete");
                        true
                    }
                }
            }
            _ => {
                game::fail(host, format!("Unknown waypoint action: {action}. Try /jm help."));
                true
            }
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Journeymap {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Mod settings exposed in Options > Mods > Journeymap
        let _ = r.register_setting(SettingSpec::toggle(
            game::SET_MINIMAP_ENABLED,
            "Enable Minimap",
            true,
        ));
        let _ = r.register_setting(SettingSpec::choice(
            game::SET_MINIMAP_CORNER,
            "Minimap Corner",
            ["Top Left", "Top Right", "Bottom Left", "Bottom Right"],
            1,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            game::SET_MINIMAP_ROUND,
            "Round Minimap",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            game::SET_MINIMAP_ROTATE,
            "Rotate With Player",
            false,
        ));
        let _ = r.register_setting(SettingSpec::range(
            game::SET_MINIMAP_SIZE_PERCENT,
            "Minimap Size (%)",
            MinimapConfig::MIN_SIZE_PERCENT as f64,
            MinimapConfig::MAX_SIZE_PERCENT as f64,
            5.0,
            30.0,
        ));
        let _ = r.register_setting(SettingSpec::range(
            game::SET_MINIMAP_ZOOM_LEVEL,
            "Minimap Zoom Level",
            0.0,
            MinimapConfig::MAX_ZOOM_LEVEL as f64,
            1.0,
            1.0,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            game::SET_WP_SHOW_MINIMAP,
            "Show Waypoints On Minimap",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            game::SET_WP_CREATE_DEATH,
            "Create Deathpoints",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            game::SET_WP_AUTO_REMOVE_DEATH,
            "Auto-Remove Deathpoints",
            false,
        ));
        let _ = r.register_setting(SettingSpec::range(
            game::SET_WP_AUTO_REMOVE_DEATH_DIST,
            "Deathpoint Remove Distance",
            2.0,
            64.0,
            1.0,
            2.0,
        ));
        let _ = r.register_setting(SettingSpec::range(
            game::SET_WP_AUTO_REMOVE_TEMP_DIST,
            "Temp Waypoint Remove Distance",
            2.0,
            64.0,
            1.0,
            2.0,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            game::SET_WP_WHOLE_TP,
            "Whole-Number Teleport Coords",
            false,
        ));
        let _ = r.register_setting(SettingSpec::range(
            game::SET_WP_MIN_DISTANCE,
            "Minimap Min Waypoint Distance",
            0.0,
            rules::MAX_WAYPOINT_DISTANCE as f64,
            8.0,
            0.0,
        ));
        let _ = r.register_setting(SettingSpec::range(
            game::SET_WP_MAX_DISTANCE,
            "Minimap Max Waypoint Distance (0=All)",
            0.0,
            rules::MAX_WAYPOINT_DISTANCE as f64,
            16.0,
            0.0,
        ));

        // Key mappings exposed in Options > Controls > Journeymap
        r.register_key_mapping(
            KeyRegistration::new(game::KEY_MINIMAP_TOGGLE, "key.keyboard.m")
                .label("Toggle Minimap")
                .category("Journeymap")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(game::KEY_ZOOM_IN, "key.keyboard.equal")
                .label("Minimap Zoom In")
                .category("Journeymap")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(game::KEY_ZOOM_OUT, "key.keyboard.minus")
                .label("Minimap Zoom Out")
                .category("Journeymap")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(game::KEY_TOGGLE_SHAPE, "key.keyboard.backslash")
                .label("Toggle Minimap Shape")
                .category("Journeymap")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(game::KEY_TOGGLE_WAYPOINTS, "key.keyboard.unknown")
                .label("Toggle Minimap Waypoints")
                .category("Journeymap")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(game::KEY_TOGGLE_ROTATE, "key.keyboard.unknown")
                .label("Toggle Minimap Rotation")
                .category("Journeymap")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(game::KEY_CYCLE_CORNER, "key.keyboard.unknown")
                .label("Cycle Minimap Corner")
                .category("Journeymap")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(game::KEY_CREATE_WP, "key.keyboard.b")
                .label("Create Waypoint (Hint)")
                .category("Journeymap")
                .context(KeyConflictContext::InGame),
        );
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        self.ensure_loaded(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        let _ = self.persist_if_dirty(host, false);
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        self.ensure_loaded(host);
        let deaths = {
            let mut st = self.lock_state();
            st.active_player_uuid = Some(event.player);
            st.store
                .list_visible(event.player, None)
                .into_iter()
                .filter(|w| w.group == WaypointGroup::Death)
                .count()
        };
        if deaths > 0 {
            game::tell(
                host,
                event.player,
                format!("[JourneyMap] You have {deaths} deathpoint(s). Use /jm wp list to view."),
            );
        }
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, _event: &mut PlayerLoggedOutEvent<'_>) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        let _ = self.persist_if_dirty(host, false);
    }

    fn client_player_logging_in(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut ClientPlayerLoggingInEvent,
    ) {
        self.lock_state().active_player_uuid = Some(event.uuid);
    }

    fn player_died(&self, host: &mut dyn ServerHost, event: &mut PlayerDiedEvent<'_>) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        let wp_cfg = game::load_waypoint_config(host);
        if !wp_cfg.create_deathpoints {
            return;
        }
        self.ensure_loaded(host);
        let Some(player) = host.player(event.player) else {
            return;
        };
        let op_level = player.permission_level(host).unwrap_or(0);
        {
            let perms = &self.lock_state().perms;
            if !perms.allow_waypoints.allows(op_level) || !perms.allow_death_points.allows(op_level) {
                return;
            }
        }
        let Some(pos) = player.entity().position(host) else {
            return;
        };
        let dim = player
            .dimension(host)
            .map(|d| d.to_string())
            .unwrap_or_else(|| host.dimension().to_owned());
        let block_pos = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
        let wp = {
            let mut st = self.lock_state();
            let tick = st.tick_counter;
            st.store
                .record_death(event.player, block_pos, &dim, event.cause, tick)
        };
        let _ = self.persist_if_dirty(host, false);
        game::tell(
            host,
            event.player,
            format!(
                "[JourneyMap] Deathpoint '{}' created at {}, {}, {} in {}.",
                wp.name, wp.x, wp.y, wp.z, wp.dimension
            ),
        );
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        let tick = {
            let mut st = self.lock_state();
            st.tick_counter = st.tick_counter.saturating_add(1);
            st.tick_counter
        };
        if tick % 20 != 0 || !host.server_has_time() {
            return;
        }
        self.ensure_loaded(host);
        let wp_cfg = game::load_waypoint_config(host);
        let players = host.players().server_players();
        let mut notifications: Vec<(u128, String)> = Vec::new();
        for p in players {
            let uuid = p.uuid();
            let Some(pos) = p.entity().position(host) else {
                continue;
            };
            let dim = p
                .dimension(host)
                .map(|d| d.to_string())
                .unwrap_or_else(|| host.dimension().to_owned());
            let removed = self
                .lock_state()
                .store
                .remove_reached_auto_points(uuid, &dim, pos, &wp_cfg);
            for wp in removed {
                notifications.push((
                    uuid,
                    format!(
                        "[JourneyMap] Auto-removed {} waypoint '{}'.",
                        wp.group.display_name(),
                        wp.name
                    ),
                ));
            }
        }
        for (uuid, msg) in notifications {
            game::tell(host, uuid, msg);
        }
        if tick % 600 == 0 {
            let _ = self.persist_if_dirty(host, false);
        }
    }

    fn server_chat(&self, host: &mut dyn ServerHost, event: &mut ServerChatEvent<'_>) -> Flow {
        self.server_chat_inner(host, event)
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("jm").alias("journeymap"));
        event.commands.push(Command::new("jm help"));
        event.commands.push(Command::new("jm pos"));
        event.commands.push(Command::new("jm pos share"));

        event.commands.push(Command::op("jm admin show", 2));
        event.commands.push(Command::op(
            "jm admin set <option:word> <value:word>",
            2,
        ));
        event.commands.push(Command::op("jm admin reset", 2));

        for root in ["waypoint", "wp"] {
            event
                .commands
                .push(Command::new(&format!("jm {root} list [dimension:id]")));
            event.commands.push(Command::new(&format!(
                "jm {root} group <group:word> [dimension:id]"
            )));
            event
                .commands
                .push(Command::new(&format!("jm {root} export [dimension:id]")));
            event
                .commands
                .push(Command::new(&format!("jm {root} here <name:word> [color:word]")));
            event.commands.push(Command::new(&format!(
                "jm {root} add <name:word> <x:integer> <y:integer> <z:integer> [color:word]"
            )));
            event.commands.push(Command::new(&format!(
                "jm {root} temp here <name:word> [color:word]"
            )));
            event.commands.push(Command::new(&format!(
                "jm {root} temp add <name:word> <x:integer> <y:integer> <z:integer> [color:word]"
            )));
            event.commands.push(Command::new(&format!(
                "jm {root} create <name:word> <dimension:id> <pos:block_pos> <color:word>"
            )));
            event.commands.push(Command::new(&format!(
                "jm {root} edit rename <name:word> <new_name:word>"
            )));
            event.commands.push(Command::new(&format!(
                "jm {root} edit color <name:word> <color:word>"
            )));
            event.commands.push(Command::new(&format!(
                "jm {root} edit move <name:word> <x:integer> <y:integer> <z:integer>"
            )));
            event.commands.push(Command::new(&format!(
                "jm {root} edit group <name:word> <group:word>"
            )));
            event
                .commands
                .push(Command::new(&format!("jm {root} delete <name:word>")));
            event
                .commands
                .push(Command::new(&format!("jm {root} remove <name:word>")));
            event
                .commands
                .push(Command::new(&format!("jm {root} toggle <name:word>")));
            event
                .commands
                .push(Command::new(&format!("jm {root} info <name:word>")));
            event
                .commands
                .push(Command::new(&format!("jm {root} tp <name:word>")));
            event
                .commands
                .push(Command::new(&format!("jm {root} share <name:word>")));
            event
                .commands
                .push(Command::new(&format!("jm {root} clear deaths")));
            event
                .commands
                .push(Command::new(&format!("jm {root} clear temp")));
            event
                .commands
                .push(Command::new(&format!("jm {root} save")));
            event
                .commands
                .push(Command::new(&format!("jm {root} reload")));
            event.commands.push(Command::new(&format!(
                "jm {root} convert <x:integer> <z:integer> <from_dim:id>"
            )));
            event
                .commands
                .push(Command::new(&format!("jm {root} global list")));
            event.commands.push(Command::op(
                &format!("jm {root} global add <name:word> <x:integer> <y:integer> <z:integer> <dimension:id> <color:word>"),
                2,
            ));
            event.commands.push(Command::op(
                &format!("jm {root} global delete <name:word>"),
                2,
            ));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if !host.on(rules::MOD_ID) {
            return Flow::Continue;
        }
        if self.handle_jm_command(host, event.command) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id != rules::MOD_ID {
            return;
        }
        let mut st = self.lock_state();
        st.client_minimap = Some(game::load_minimap_config(host));
        st.client_wp_cfg = Some(game::load_waypoint_config(host));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if !host.on(rules::MOD_ID) || !host.playing() {
            return;
        }
        if host.consume_click(rules::MOD_ID, game::KEY_MINIMAP_TOGGLE) {
            let mut cfg = self.get_client_minimap(host);
            cfg.enabled = !cfg.enabled;
            let state = if cfg.enabled { "shown" } else { "hidden" };
            host.set_setting(
                rules::MOD_ID,
                game::SET_MINIMAP_ENABLED,
                if cfg.enabled { "true" } else { "false" },
            );
            self.lock_state().client_minimap = Some(cfg);
            let _ = host.show_action_bar(Text::literal(format!("JourneyMap minimap {state}")));
        }
        if host.consume_click(rules::MOD_ID, game::KEY_ZOOM_IN) {
            let mut cfg = self.get_client_minimap(host);
            if cfg.zoom_in() {
                let z = cfg.zoom_level;
                let bpp = cfg.blocks_per_pixel();
                host.set_setting(rules::MOD_ID, game::SET_MINIMAP_ZOOM_LEVEL, &z.to_string());
                self.lock_state().client_minimap = Some(cfg);
                let _ = host.show_action_bar(Text::literal(format!("Minimap zoom: {bpp} blk/px")));
            }
        }
        if host.consume_click(rules::MOD_ID, game::KEY_ZOOM_OUT) {
            let mut cfg = self.get_client_minimap(host);
            if cfg.zoom_out() {
                let z = cfg.zoom_level;
                let bpp = cfg.blocks_per_pixel();
                host.set_setting(rules::MOD_ID, game::SET_MINIMAP_ZOOM_LEVEL, &z.to_string());
                self.lock_state().client_minimap = Some(cfg);
                let _ = host.show_action_bar(Text::literal(format!("Minimap zoom: {bpp} blk/px")));
            }
        }
        if host.consume_click(rules::MOD_ID, game::KEY_TOGGLE_SHAPE) {
            let mut cfg = self.get_client_minimap(host);
            cfg.round = !cfg.round;
            let shape = if cfg.round { "circle" } else { "square" };
            host.set_setting(
                rules::MOD_ID,
                game::SET_MINIMAP_ROUND,
                if cfg.round { "true" } else { "false" },
            );
            self.lock_state().client_minimap = Some(cfg);
            let _ = host.show_action_bar(Text::literal(format!("Minimap shape: {shape}")));
        }
        if host.consume_click(rules::MOD_ID, game::KEY_TOGGLE_WAYPOINTS) {
            let mut cfg = self.get_client_minimap(host);
            cfg.show_waypoints = !cfg.show_waypoints;
            let state = if cfg.show_waypoints { "shown" } else { "hidden" };
            host.set_setting(
                rules::MOD_ID,
                game::SET_WP_SHOW_MINIMAP,
                if cfg.show_waypoints { "true" } else { "false" },
            );
            self.lock_state().client_minimap = Some(cfg);
            let _ = host.show_action_bar(Text::literal(format!("Minimap waypoints: {state}")));
        }
        if host.consume_click(rules::MOD_ID, game::KEY_TOGGLE_ROTATE) {
            let mut cfg = self.get_client_minimap(host);
            cfg.rotate_with_player = !cfg.rotate_with_player;
            let mode = if cfg.rotate_with_player {
                "player"
            } else {
                "north"
            };
            host.set_setting(
                rules::MOD_ID,
                game::SET_MINIMAP_ROTATE,
                if cfg.rotate_with_player {
                    "true"
                } else {
                    "false"
                },
            );
            self.lock_state().client_minimap = Some(cfg);
            let _ = host.show_action_bar(Text::literal(format!("Minimap orientation: {mode}")));
        }
        if host.consume_click(rules::MOD_ID, game::KEY_CYCLE_CORNER) {
            let mut cfg = self.get_client_minimap(host);
            cfg.corner = cfg.corner.next();
            let corner_idx = match cfg.corner {
                rules::MinimapCorner::TopLeft => "0",
                rules::MinimapCorner::TopRight => "1",
                rules::MinimapCorner::BottomLeft => "2",
                rules::MinimapCorner::BottomRight => "3",
            };
            let corner_label = cfg.corner.as_str();
            host.set_setting(rules::MOD_ID, game::SET_MINIMAP_CORNER, corner_idx);
            self.lock_state().client_minimap = Some(cfg);
            let _ = host.show_action_bar(Text::literal(format!("Minimap corner: {corner_label}")));
        }
        if host.consume_click(rules::MOD_ID, game::KEY_CREATE_WP) {
            let _ = host.show_action_bar(Text::literal(
                "Use /jm wp here <name> [color] to save a waypoint",
            ));
        }
    }

    fn minimap(&self, host: &dyn ClientHost, _event: &mut MinimapEvent) -> Option<Minimap> {
        if !host.on(rules::MOD_ID) {
            return None;
        }
        let cfg = self.get_client_minimap(host);
        self.build_minimap(&cfg)
    }

    fn minimap_markers(&self, host: &dyn ClientHost, event: &mut MinimapMarkersEvent<'_>) {
        if !host.on(rules::MOD_ID) {
            return;
        }
        let mm_cfg = self.get_client_minimap(host);
        if !mm_cfg.enabled || !mm_cfg.show_waypoints {
            return;
        }
        let wp_cfg = self.get_client_wp_cfg(host);
        let dim = host.dimension();
        let origin = host
            .camera()
            .map(|c| c.position)
            .unwrap_or([0.0, 64.0, 0.0]);
        self.collect_minimap_markers(&mm_cfg, &wp_cfg, dim, origin, event.markers);
        game::push_vanilla_locator_markers(host, event.markers);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    static PHASE_GUARD: Mutex<()> = Mutex::new(());

    fn with_world_phase<F: FnOnce()>(f: F) {
        let _g = PHASE_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let _world = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
        f();
    }

    fn make_cmd(literals: &[&str], args: Vec<CommandArgument>, dim: DimensionKey, pos: [f64; 3]) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            args,
            dim,
            pos,
        )
    }

    #[test]
    fn registers_commands_and_handles_full_waypoint_lifecycle() {
        with_world_phase(|| {
        let jm = Journeymap::default();
        {
            let mut st = jm.lock_state();
            st.store_loaded = true;
            st.perms_loaded = true;
            st.persist_enabled = false;
        }
        let mut host = FakeHost::new();

        let mut cmds = Vec::new();
        {
            let mut ev = RegisterCommandsEvent { commands: &mut cmds };
            jm.register_commands(&mut host, &mut ev);
        }
        assert!(cmds.iter().any(|c| c.usage == "jm"));
        assert!(cmds.iter().any(|c| c.usage == "jm wp add <name:word> <x:integer> <y:integer> <z:integer> [color:word]"));
        assert!(cmds.iter().any(|c| c.usage == "jm wp create <name:word> <dimension:id> <pos:block_pos> <color:word>"));
        assert!(cmds.iter().any(|c| c.usage == "jm wp convert <x:integer> <z:integer> <from_dim:id>"));

        let add = make_cmd(
            &["jm", "wp", "add"],
            vec![
                CommandArgument::new("name".into(), CommandArgumentValue::String("base".into())),
                CommandArgument::new("x".into(), CommandArgumentValue::Integer(100)),
                CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".into(), CommandArgumentValue::Integer(-200)),
                CommandArgument::new("color".into(), CommandArgumentValue::String("green".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &add));
        assert_eq!(jm.lock_state().store.len(), 1);
        assert!(format!("{:?}", host.commands.feedback).contains("base"));

        let toggle = make_cmd(
            &["jm", "wp", "toggle"],
            vec![CommandArgument::new("name".into(), CommandArgumentValue::String("base".into()))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &toggle));
        assert!(!jm.lock_state().store.find_by_name(GLOBAL_OWNER, "base", None).unwrap().enabled);

        let convert = make_cmd(
            &["jm", "wp", "convert"],
            vec![
                CommandArgument::new("x".into(), CommandArgumentValue::Integer(800)),
                CommandArgument::new("z".into(), CommandArgumentValue::Integer(-1600)),
                CommandArgument::new("from_dim".into(), CommandArgumentValue::String("minecraft:overworld".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &convert));
        assert!(format!("{:?}", host.commands.feedback).contains("100, -200"));

        let share = make_cmd(
            &["jm", "wp", "share"],
            vec![CommandArgument::new("name".into(), CommandArgumentValue::String("base".into()))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &share));
        let broadcasts = host.messages.broadcast_lines();
        assert_eq!(broadcasts.len(), 1);
        assert!(format!("{:?}", broadcasts[0]).contains("[name:\\\"base\\\""));

        let del = make_cmd(
            &["jm", "wp", "delete"],
            vec![CommandArgument::new("name".into(), CommandArgumentValue::String("base".into()))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &del));
        assert!(jm.lock_state().store.is_empty());
        });
    }

    #[test]
    fn registers_cleanly_with_mods_wrapper() {
        let _g = PHASE_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let entries = vec![ModEntry::new("journeymap", Box::new(Journeymap::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("journeymap"));
        });
    }

    #[test]
    fn minimap_and_markers_expose_waypoints() {
        let jm = Journeymap::default();
        {
            let mut st = jm.lock_state();
            st.store.add(
                GLOBAL_OWNER,
                "Spawn",
                [16, 70, -32],
                rules::DIM_OVERWORLD,
                Some(0x55_FF55),
                WaypointGroup::Global,
                "test",
                0,
            );
            st.store.add(
                GLOBAL_OWNER,
                "NetherPortal",
                [2, 70, -4],
                rules::DIM_NETHER,
                Some(0xFF_5555),
                WaypointGroup::Global,
                "test",
                0,
            );
            st.store_loaded = true;
        }
        let mut mm_cfg = MinimapConfig::default();
        let wp_cfg = WaypointConfig::default();
        let mm = jm.build_minimap(&mm_cfg).expect("minimap enabled by default");
        assert_eq!(mm.corner, Corner::TopRight);
        assert!(mm.round);
        assert!(!mm.rotate);
        assert_eq!(mm.blocks_per_pixel, 1.0);

        let mut markers = Vec::new();
        jm.collect_minimap_markers(&mm_cfg, &wp_cfg, rules::DIM_OVERWORLD, [0.0, 64.0, 0.0], &mut markers);
        assert_eq!(markers.len(), 1);
        assert_eq!(markers[0].label, "Spawn");
        assert_eq!(markers[0].rgb, 0x55_FF55);
        assert!(markers[0].clamp_to_edge);

        mm_cfg.enabled = false;
        assert!(jm.build_minimap(&mm_cfg).is_none());
        let mut hidden = Vec::new();
        jm.collect_minimap_markers(&mm_cfg, &wp_cfg, rules::DIM_OVERWORLD, [0.0, 64.0, 0.0], &mut hidden);
        assert!(hidden.is_empty());
    }

    #[test]
    fn server_chat_detects_shared_waypoint_strings() {
        let jm = Journeymap::default();
        let reply = jm
            .handle_chat_waypoint("check [name:\"Base\", x:12, y:64, z:-34, dim:minecraft:the_nether]")
            .expect("should detect waypoint string");
        let reply_text = format!("{reply:?}");
        assert!(reply_text.contains("Base"));
        assert!(reply_text.contains("minecraft:the_nether"));
        assert!(jm.handle_chat_waypoint("hello world").is_none());
    }

    #[test]
    fn all_registered_command_usages_avoid_bare_args_and_shadowing() {
        let jm = Journeymap::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut ev = RegisterCommandsEvent { commands: &mut cmds };
        jm.register_commands(&mut host, &mut ev);
        let mut seen_usages = std::collections::BTreeSet::new();
        for c in &cmds {
            assert!(seen_usages.insert(c.usage.clone()), "duplicate usage: {}", c.usage);
            for tok in c.usage.split_whitespace() {
                if tok.starts_with('<') && tok.ends_with('>') {
                    assert!(tok.contains(':'), "bare arg in usage: {}", c.usage);
                    assert!(!tok.ends_with(":int>"), "use :integer, not :int: {}", c.usage);
                    assert!(!tok.ends_with(":greedy>"), "use :text, not :greedy: {}", c.usage);
                }
            }
        }
    }

    #[test]
    fn chat_waypoint_suggestion_strips_hash_and_sanitizes_name() {
        let jm = Journeymap::default();
        let reply = jm
            .handle_chat_waypoint("[name:\"My Base!\", x:12, y:64, z:-34, dim:minecraft:the_nether, color:#55ff55]")
            .expect("should detect waypoint string");
        let text = format!("{reply:?}");
        assert!(text.contains("/jm wp create My_Base minecraft:the_nether 12 64 -34 55ff55"));
        assert!(!text.contains("#55ff55"));
    }

    #[test]
    fn temp_edit_group_export_and_pos_share_commands() {
        with_world_phase(|| {
        let jm = Journeymap::default();
        {
            let mut st = jm.lock_state();
            st.store_loaded = true;
            st.perms_loaded = true;
            st.persist_enabled = false;
        }
        let mut host = FakeHost::new();

        // temp here
        let temp_here = make_cmd(
            &["jm", "wp", "temp", "here"],
            vec![CommandArgument::new("name".into(), CommandArgumentValue::String("marker".into()))],
            DimensionKey::OVERWORLD,
            [10.0, 70.0, -5.0],
        );
        assert!(jm.handle_jm_command(&mut host, &temp_here));
        assert_eq!(jm.lock_state().store.len(), 1);
        assert_eq!(
            jm.lock_state().store.find_by_name(GLOBAL_OWNER, "marker", None).unwrap().group,
            WaypointGroup::Temp
        );

        // edit rename, color, move, group
        let rename = make_cmd(
            &["jm", "wp", "edit", "rename"],
            vec![
                CommandArgument::new("name".into(), CommandArgumentValue::String("marker".into())),
                CommandArgument::new("new_name".into(), CommandArgumentValue::String("tower".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &rename));
        let recolor = make_cmd(
            &["jm", "wp", "edit", "color"],
            vec![
                CommandArgument::new("name".into(), CommandArgumentValue::String("tower".into())),
                CommandArgument::new("color".into(), CommandArgumentValue::String("ff8800".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &recolor));
        let mv = make_cmd(
            &["jm", "wp", "edit", "move"],
            vec![
                CommandArgument::new("name".into(), CommandArgumentValue::String("tower".into())),
                CommandArgument::new("x".into(), CommandArgumentValue::Integer(50)),
                CommandArgument::new("y".into(), CommandArgumentValue::Integer(90)),
                CommandArgument::new("z".into(), CommandArgumentValue::Integer(-50)),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &mv));
        let set_grp = make_cmd(
            &["jm", "wp", "edit", "group"],
            vec![
                CommandArgument::new("name".into(), CommandArgumentValue::String("tower".into())),
                CommandArgument::new("group".into(), CommandArgumentValue::String("bases".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &set_grp));
        let wp = jm.lock_state().store.find_by_name(GLOBAL_OWNER, "tower", None).unwrap().clone();
        assert_eq!((wp.x, wp.y, wp.z), (50, 90, -50));
        assert_eq!(wp.color, 0xFF_8800);
        assert_eq!(wp.group, WaypointGroup::Custom("bases".into()));
        assert!(wp.persistent);

        // group list & export
        let grp_list = make_cmd(
            &["jm", "wp", "group"],
            vec![CommandArgument::new("group".into(), CommandArgumentValue::String("bases".into()))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &grp_list));
        let export = make_cmd(&["jm", "wp", "export"], vec![], DimensionKey::OVERWORLD, [0.0, 64.0, 0.0]);
        assert!(jm.handle_jm_command(&mut host, &export));
        assert!(format!("{:?}", host.commands.feedback).contains("tower"));

        // pos share broadcasts coordinates
        let pos_share = make_cmd(&["jm", "pos", "share"], vec![], DimensionKey::OVERWORLD, [12.0, 65.0, -34.0]);
        assert!(jm.handle_jm_command(&mut host, &pos_share));
        assert!(format!("{:?}", host.messages.broadcast_lines()).contains("x:12, y:65, z:-34"));
        });
    }

    #[test]
    fn admin_permissions_and_invalid_color_rejection() {
        with_world_phase(|| {
        let jm = Journeymap::default();
        {
            let mut st = jm.lock_state();
            st.store_loaded = true;
            st.perms_loaded = true;
            st.persist_enabled = false;
        }
        let mut host = FakeHost::new();

        // invalid color on create is rejected (not silently ignored)
        let bad_create = make_cmd(
            &["jm", "wp", "create"],
            vec![
                CommandArgument::new("name".into(), CommandArgumentValue::String("bad".into())),
                CommandArgument::new("dimension".into(), CommandArgumentValue::String("minecraft:overworld".into())),
                CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([1, 64, 1])),
                CommandArgument::new("color".into(), CommandArgumentValue::String("notacolor".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &bad_create));
        assert!(jm.lock_state().store.is_empty());
        assert!(format!("{:?}", host.commands.feedback).contains("Invalid color"));

        // admin show / set / reset
        let show = make_cmd(&["jm", "admin", "show"], vec![], DimensionKey::OVERWORLD, [0.0, 64.0, 0.0]);
        assert!(jm.handle_jm_command(&mut host, &show));
        let set_tp = make_cmd(
            &["jm", "admin", "set"],
            vec![
                CommandArgument::new("option".into(), CommandArgumentValue::String("teleport".into())),
                CommandArgument::new("value".into(), CommandArgumentValue::String("global_only".into())),
            ],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &set_tp));
        assert_eq!(jm.lock_state().perms.teleport, rules::TeleportOption::GlobalOnly);

        let reset = make_cmd(&["jm", "admin", "reset"], vec![], DimensionKey::OVERWORLD, [0.0, 64.0, 0.0]);
        assert!(jm.handle_jm_command(&mut host, &reset));
        assert_eq!(jm.lock_state().perms.teleport, rules::TeleportOption::Ops);

        // cross-dimension info reports "other dimension" instead of bogus Euclidean meters
        jm.lock_state().store.add(
            GLOBAL_OWNER,
            "Portal",
            [10, 80, -10],
            rules::DIM_NETHER,
            Some(0xFF_5555),
            WaypointGroup::Global,
            "global",
            0,
        );
        let info = make_cmd(
            &["jm", "wp", "info"],
            vec![CommandArgument::new("name".into(), CommandArgumentValue::String("Portal".into()))],
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        );
        assert!(jm.handle_jm_command(&mut host, &info));
        assert!(format!("{:?}", host.commands.feedback).contains("other dimension"));
        });
    }

    #[test]
    fn non_op_player_denied_global_admin_and_hidden_coords() {
        with_world_phase(|| {
        let jm = Journeymap::default();
        {
            let mut st = jm.lock_state();
            st.store_loaded = true;
            st.perms_loaded = true;
            st.persist_enabled = false;
            st.perms.hide_coordinates = true;
            st.perms.allow_share = false;
            st.perms.global_waypoints_only = true;
        }
        let mut host = FakeHost::new();

        // Simulate op_level = 0 directly (FakeHost does not stub Backend::player_permission_level)
        assert!(jm.handle_jm_command_with_op(
            &mut host,
            &make_cmd(&["jm", "pos"], vec![], DimensionKey::OVERWORLD, [0.0, 64.0, 0.0]),
            0,
        ));
        assert!(jm.handle_jm_command_with_op(
            &mut host,
            &make_cmd(
                &["jm", "wp", "here"],
                vec![CommandArgument::new("name".into(), CommandArgumentValue::String("blocked".into()))],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            ),
            0,
        ));
        assert!(jm.handle_jm_command_with_op(
            &mut host,
            &make_cmd(&["jm", "admin", "show"], vec![], DimensionKey::OVERWORLD, [0.0, 64.0, 0.0]),
            0,
        ));
        assert!(jm.handle_jm_command_with_op(
            &mut host,
            &make_cmd(
                &["jm", "wp", "global", "add"],
                vec![
                    CommandArgument::new("name".into(), CommandArgumentValue::String("g1".into())),
                    CommandArgument::new("x".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("dimension".into(), CommandArgumentValue::String("minecraft:overworld".into())),
                    CommandArgument::new("color".into(), CommandArgumentValue::String("gold".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            ),
            0,
        ));
        assert!(jm.lock_state().store.is_empty());
        let fb = format!("{:?}", host.commands.feedback);
        assert!(fb.contains("Coordinate display is hidden"));
        assert!(fb.contains("Only global waypoints are allowed"));
        assert!(fb.contains("admin commands require operator level 2"));
        assert!(fb.contains("Managing global waypoints requires operator level 2"));

        // Op level 2 succeeds on global add & delete (also verifies no self-deadlock on global delete!)
        assert!(jm.handle_jm_command_with_op(
            &mut host,
            &make_cmd(
                &["jm", "wp", "global", "add"],
                vec![
                    CommandArgument::new("name".into(), CommandArgumentValue::String("g1".into())),
                    CommandArgument::new("x".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("y".into(), CommandArgumentValue::Integer(64)),
                    CommandArgument::new("z".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("dimension".into(), CommandArgumentValue::String("minecraft:overworld".into())),
                    CommandArgument::new("color".into(), CommandArgumentValue::String("gold".into())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            ),
            2,
        ));
        assert_eq!(jm.lock_state().store.list_global().len(), 1);
        assert!(jm.handle_jm_command_with_op(
            &mut host,
            &make_cmd(
                &["jm", "wp", "global", "delete"],
                vec![CommandArgument::new("name".into(), CommandArgumentValue::String("g1".into()))],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            ),
            2,
        ));
        assert!(jm.lock_state().store.is_empty());
        });
    }
}
