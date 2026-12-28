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
    GLOBAL_OWNER, MinimapConfig, TeleportDecision, WaypointConfig, WaypointGroup, WaypointStore,
};

/// Shared runtime state across server and client hooks.
#[derive(Debug)]
struct RuntimeState {
    store: WaypointStore,
    store_loaded: bool,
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
        let already = self.lock_state().store_loaded;
        if already {
            return;
        }
        match game::load_store(host) {
            Ok(Some(loaded)) => {
                let mut st = self.lock_state();
                st.store = loaded;
                st.store_loaded = true;
            }
            Ok(None) => {
                self.lock_state().store_loaded = true;
            }
            Err(_) => {
                // Keep in-memory store active (e.g. FakeHost without writable fs or fresh world)
                self.lock_state().store_loaded = true;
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
        let msg = format!(
            "[JourneyMap] Detected shared waypoint '{}' at {}, {}, {} in {} — save with: /jm wp create {} {} {} {} {} {}",
            parsed.name,
            parsed.x,
            parsed.y,
            parsed.z,
            parsed.dimension,
            parsed.name.replace(' ', "_"),
            parsed.dimension,
            parsed.x,
            parsed.y,
            parsed.z,
            parsed
                .color
                .map(rules::format_hex_color)
                .unwrap_or_else(|| "aqua".to_owned())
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
                         /jm pos | /jm wp here <name> [color] | /jm wp add <name> <x> <y> <z> [color]\n\
                         /jm wp create <name> <dim> <x y z> <color> | /jm wp list [dim] | /jm wp info <name>\n\
                         /jm wp delete <name> | /jm wp toggle <name> | /jm wp tp <name> | /jm wp share <name>\n\
                         /jm wp clear deaths|temp | /jm wp convert <x> <z> <dim> | /jm wp save | /jm wp reload\n\
                         /jm wp global list|add|delete (op 2)"
                    ),
                );
                true
            }
            "pos" => {
                let dim = game::dimension_string(host, cmd.dimension);
                let x = cmd.position[0].floor() as i32;
                let y = cmd.position[1].floor() as i32;
                let z = cmd.position[2].floor() as i32;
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
            "waypoint" | "wp" => {
                let action = lits.get(2).copied().unwrap_or("list");
                self.handle_waypoint_subcommand(host, cmd, action, &lits)
            }
            _ => {
                game::fail(host, format!("Unknown JourneyMap subcommand: {sub}. Try /jm help."));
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
            "here" => {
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
                            game::fail(host, format!("Invalid color: {raw}."));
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
            "create" => {
                let Some(name) = game::arg_string(cmd, "name") else {
                    game::fail(host, "Missing waypoint name.");
                    return true;
                };
                let dim = game::arg_string(cmd, "dimension").unwrap_or(current_dim);
                let Some(pos) = game::arg_block_pos(cmd, "pos") else {
                    game::fail(host, "Missing block position.");
                    return true;
                };
                let color = game::arg_string(cmd, "color")
                    .and_then(|c| rules::parse_color(&c));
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
                let res = self.lock_state().store.toggle_enabled(owner, &name);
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
                        let dist = rules::distance_3d(cmd.position, wp.center_pos(false));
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
                                "{} ({}): {}, {}, {} in {} | color {} | dist {:.1}m | {}{}",
                                wp.name,
                                wp.group.display_name(),
                                wp.x,
                                wp.y,
                                wp.z,
                                wp.dimension,
                                rules::format_hex_color(wp.color),
                                dist,
                                if wp.enabled { "enabled" } else { "disabled" },
                                conv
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
                let op_level = player.permission_level(host).unwrap_or(0);
                let is_creative = player.game_mode(host) == Some(GameMode::Creative);
                let wp_cfg = game::load_waypoint_config(host);
                match rules::validate_teleport(&wp, op_level, is_creative, &wp_cfg) {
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
                        let color = game::arg_string(cmd, "color").and_then(|c| rules::parse_color(&c));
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
                        let Some(name) = game::arg_string(cmd, "name") else {
                            game::fail(host, "Missing waypoint name.");
                            return true;
                        };
                        match self.lock_state().store.remove_by_name(GLOBAL_OWNER, &name, None) {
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

        for root in ["waypoint", "wp"] {
            event
                .commands
                .push(Command::new(&format!("jm {root} list [dimension:id]")));
            event
                .commands
                .push(Command::new(&format!("jm {root} here <name:word> [color:word]")));
            event.commands.push(Command::new(&format!(
                "jm {root} add <name:word> <x:integer> <y:integer> <z:integer> [color:word]"
            )));
            event.commands.push(Command::new(&format!(
                "jm {root} create <name:word> <dimension:id> <pos:block_pos> <color:word>"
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
        self.collect_minimap_markers(&mm_cfg, &wp_cfg, dim, [0.0, 64.0, 0.0], event.markers);
        game::push_vanilla_locator_markers(host, event.markers);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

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
        let _world = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
        let jm = Journeymap::default();
        {
            let mut st = jm.lock_state();
            st.store_loaded = true;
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
    }

    #[test]
    fn registers_cleanly_with_mods_wrapper() {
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
    fn all_registered_command_usages_avoid_bare_args() {
        let jm = Journeymap::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut ev = RegisterCommandsEvent { commands: &mut cmds };
        jm.register_commands(&mut host, &mut ev);
        for c in &cmds {
            for tok in c.usage.split_whitespace() {
                if tok.starts_with('<') && tok.ends_with('>') {
                    assert!(tok.contains(':'), "bare arg in usage: {}", c.usage);
                    assert!(!tok.ends_with(":int>"), "use :integer, not :int: {}", c.usage);
                }
            }
        }
    }
}
