//! Thin helpers bridging pure `rules` logic and Horizon host traits.

use crate::rules::{
    self, AdvancementProgressEntry, BetterAdvancementsConfig, BetterDisplayInfo,
    ConnectionSegment, CriteriaDetail, CriterionGrid, LineMode, ProgressSnapshot, ScreenLayout,
    TabType, color, keys,
};
use mod_api::*;

use std::collections::BTreeMap;

/// Identifier of our server/client command root.
pub const CMD_ROOT: &str = "betteradvancements";
/// Short command alias.
pub const CMD_ALIAS: &str = "ba";

/// Widget IDs added via `Hooks::screen_widgets`.
pub mod widgets {
    pub const INV_OPEN_BA: &str = "ba_inv_open";
    pub const ADV_OPEN_VIEW: &str = "ba_open_view";
    pub const ADV_CYCLE_LINES: &str = "ba_cycle_lines";
    pub const ADV_CYCLE_CRITERIA: &str = "ba_cycle_criteria";
    pub const ADV_TOGGLE_DEBUG: &str = "ba_toggle_debug";
    pub const ADV_OPEN_SETTINGS: &str = "ba_open_settings";
    pub const MOD_CLOSE: &str = "ba_mod_close";
    pub const MOD_ZOOM_OUT: &str = "ba_mod_zoom_out";
    pub const MOD_ZOOM_IN: &str = "ba_mod_zoom_in";
    pub const MOD_RESET_VIEW: &str = "ba_mod_reset_view";
    pub const MOD_PAGE_PREV: &str = "ba_mod_page_prev";
    pub const MOD_PAGE_NEXT: &str = "ba_mod_page_next";
}

/// Interactive state for the client overlay and clean-room Better Advancements screen.
#[derive(Debug, Clone)]
pub struct UiState {
    pub zoom: f32,
    pub scroll_x: f64,
    pub scroll_y: f64,
    pub selected_tab: usize,
    pub tab_page: usize,
    pub max_pages: usize,
    pub page_offset: usize,
    pub shift_down: bool,
    pub last_mouse: [f32; 2],
    pub cached_tabs: Vec<String>,
    pub scroll_history: BTreeMap<String, (f64, f64)>,
    pub node_rects: Vec<(String, [f32; 4])>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            zoom: rules::MIN_ZOOM,
            scroll_x: 0.0,
            scroll_y: 0.0,
            selected_tab: 0,
            tab_page: 0,
            max_pages: 0,
            page_offset: 0,
            shift_down: false,
            last_mouse: [0.0, 0.0],
            cached_tabs: Vec::new(),
            scroll_history: BTreeMap::new(),
            node_rects: Vec::new(),
        }
    }
}

impl UiState {
    /// Save the active tab's scroll coordinates (matching `BetterAdvancementTab.storeScroll`).
    pub fn store_scroll(&mut self) {
        if let Some(ns) = self.cached_tabs.get(self.selected_tab) {
            self.scroll_history
                .insert(ns.clone(), (self.scroll_x, self.scroll_y));
        }
    }

    /// Switch to `new_tab`, storing the previous tab's scroll and restoring the target's scroll.
    pub fn switch_tab(&mut self, new_tab: usize) {
        if new_tab >= self.cached_tabs.len() {
            return;
        }
        self.store_scroll();
        self.selected_tab = new_tab;
        if let Some(ns) = self.cached_tabs.get(new_tab) {
            if let Some(&(sx, sy)) = self.scroll_history.get(ns) {
                self.scroll_x = sx;
                self.scroll_y = sy;
                return;
            }
        }
        self.scroll_x = 0.0;
        self.scroll_y = 0.0;
    }

    /// Reset zoom and active tab scroll position.
    pub fn reset_active_view(&mut self) {
        self.zoom = rules::MIN_ZOOM;
        self.scroll_x = 0.0;
        self.scroll_y = 0.0;
        self.store_scroll();
    }
}

/// Deferred client action executed on the next `client_tick_pre` (which holds `&mut dyn ClientHost`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingClientAction {
    OpenModScreen,
    CloseModScreen,
    OpenModSettings,
}

/// Send a feedback line to the command sender (player, console, or command block).
pub fn reply(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Build all 16 Better Advancements setting specifications matching `ConfigValues.java`.
pub fn build_settings() -> Vec<SettingSpec> {
    let defaults = BetterAdvancementsConfig::default();
    vec![
        SettingSpec::color(
            keys::DEFAULT_UNCOMPLETED_ICON_COLOR,
            "Uncompleted Icon Color",
            defaults.default_uncompleted_icon_color & 0x00FF_FFFF,
        )
        .tooltip("Hex tint for uncompleted advancement frames (#FFFFFF default)."),
        SettingSpec::color(
            keys::DEFAULT_UNCOMPLETED_TITLE_COLOR,
            "Uncompleted Title Color",
            defaults.default_uncompleted_title_color & 0x00FF_FFFF,
        )
        .tooltip("Hex color for uncompleted advancement titles (#0489C1 default)."),
        SettingSpec::color(
            keys::DEFAULT_COMPLETED_ICON_COLOR,
            "Completed Icon Color",
            defaults.default_completed_icon_color & 0x00FF_FFFF,
        )
        .tooltip("Hex tint for completed advancement frames (#DBA213 default)."),
        SettingSpec::color(
            keys::DEFAULT_COMPLETED_TITLE_COLOR,
            "Completed Title Color",
            defaults.default_completed_title_color & 0x00FF_FFFF,
        )
        .tooltip("Hex color for completed advancement titles (#DBA213 default)."),
        SettingSpec::toggle(
            keys::DO_BACKGROUND_FADE,
            "Background Fade",
            defaults.do_fade,
        )
        .tooltip("Dim the background behind the advancements window."),
        SettingSpec::toggle(
            keys::SHOW_DEBUG_COORDINATES,
            "Show Debug Coordinates",
            defaults.show_debug_coordinates,
        )
        .tooltip("Display cursor and scroll coordinates on the advancements screen."),
        SettingSpec::toggle(
            keys::ORDER_TABS_ALPHABETICALLY,
            "Order Tabs Alphabetically",
            defaults.order_tabs_alphabetically,
        )
        .tooltip("Sort advancement tabs alphabetically by title."),
        SettingSpec::range(
            keys::UI_SCALING,
            "UI Scaling (%)",
            1.0,
            100.0,
            1.0,
            defaults.ui_scaling as f64,
        )
        .tooltip("Scale percentage for the Better Advancements screen (values below 50% may look cramped)."),
        SettingSpec::choice(
            keys::CRITERIA_DETAIL,
            "Criteria Detail",
            ["Off", "Default", "Spoiler", "All"],
            defaults.detail_level.index(),
        )
        .tooltip("Off: vanilla, Default: obtained + remaining, Spoiler: unobtained only, All: both."),
        SettingSpec::toggle(
            keys::CRITERIA_DETAIL_REQUIRES_SHIFT,
            "Criteria Detail Requires Shift",
            defaults.requires_shift,
        )
        .tooltip("Only show the criteria grid while holding Shift."),
        SettingSpec::toggle(
            keys::ADD_INVENTORY_BUTTON,
            "Add Inventory Button",
            defaults.add_to_inventory,
        )
        .tooltip("Show a Better Advancements button beside the inventory screen."),
        SettingSpec::toggle(
            keys::DEFAULT_DRAW_DIRECT_LINES,
            "Draw Direct Lines",
            defaults.default_draw_direct_lines,
        )
        .tooltip("Draw straight diagonal lines instead of orthogonal elbow lines."),
        SettingSpec::toggle(
            keys::DEFAULT_HIDE_LINES,
            "Hide Connection Lines",
            defaults.default_hide_lines,
        )
        .tooltip("Hide connecting lines between advancements."),
        SettingSpec::color(
            keys::DEFAULT_COMPLETED_LINE_COLOR,
            "Completed Line Color",
            defaults.default_completed_line_color & 0x00FF_FFFF,
        )
        .tooltip("Hex color for lines leading to completed advancements (#FFFFFF default)."),
        SettingSpec::color(
            keys::DEFAULT_UNCOMPLETED_LINE_COLOR,
            "Uncompleted Line Color",
            defaults.default_uncompleted_line_color & 0x00FF_FFFF,
        )
        .tooltip("Hex color for lines leading to uncompleted advancements (#FFFFFF default)."),
        SettingSpec::toggle(
            keys::ONLY_USE_ABOVE_TABS,
            "Only Use Above Tabs",
            defaults.only_use_above_tabs,
        )
        .tooltip("Place all advancement tabs along the top edge instead of wrapping to sides."),
    ]
}

/// Register all 16 Better Advancements settings matching `ConfigValues.java`.
pub fn register_settings(r: &mut dyn Registrar) {
    for spec in build_settings() {
        let _ = r.register_setting(spec);
    }
}

/// Pull all 16 settings from `ClientHost` into `cfg`.
pub fn sync_config_from_client(host: &dyn ClientHost, cfg: &mut BetterAdvancementsConfig) {
    if let Some(c) = host.setting_color(keys::DEFAULT_UNCOMPLETED_ICON_COLOR) {
        cfg.default_uncompleted_icon_color = color::argb_from_rgb(c);
    }
    if let Some(c) = host.setting_color(keys::DEFAULT_UNCOMPLETED_TITLE_COLOR) {
        cfg.default_uncompleted_title_color = color::argb_from_rgb(c);
    }
    if let Some(c) = host.setting_color(keys::DEFAULT_COMPLETED_ICON_COLOR) {
        cfg.default_completed_icon_color = color::argb_from_rgb(c);
    }
    if let Some(c) = host.setting_color(keys::DEFAULT_COMPLETED_TITLE_COLOR) {
        cfg.default_completed_title_color = color::argb_from_rgb(c);
    }
    if let Some(v) = host.setting_bool(keys::DO_BACKGROUND_FADE) {
        cfg.do_fade = v;
    }
    if let Some(v) = host.setting_bool(keys::SHOW_DEBUG_COORDINATES) {
        cfg.show_debug_coordinates = v;
    }
    if let Some(v) = host.setting_bool(keys::ORDER_TABS_ALPHABETICALLY) {
        cfg.order_tabs_alphabetically = v;
    }
    if let Some(v) = host.setting_f64(keys::UI_SCALING) {
        cfg.set_ui_scaling(v.round() as i32);
    }
    if let Some(idx) = host.setting_choice(keys::CRITERIA_DETAIL) {
        cfg.detail_level = CriteriaDetail::from_index(idx as usize);
    }
    if let Some(v) = host.setting_bool(keys::CRITERIA_DETAIL_REQUIRES_SHIFT) {
        cfg.requires_shift = v;
    }
    if let Some(v) = host.setting_bool(keys::ADD_INVENTORY_BUTTON) {
        cfg.add_to_inventory = v;
    }
    if let Some(v) = host.setting_bool(keys::DEFAULT_DRAW_DIRECT_LINES) {
        cfg.default_draw_direct_lines = v;
    }
    if let Some(v) = host.setting_bool(keys::DEFAULT_HIDE_LINES) {
        cfg.default_hide_lines = v;
    }
    if let Some(c) = host.setting_color(keys::DEFAULT_COMPLETED_LINE_COLOR) {
        cfg.default_completed_line_color = color::argb_from_rgb(c);
    }
    if let Some(c) = host.setting_color(keys::DEFAULT_UNCOMPLETED_LINE_COLOR) {
        cfg.default_uncompleted_line_color = color::argb_from_rgb(c);
    }
    if let Some(v) = host.setting_bool(keys::ONLY_USE_ABOVE_TABS) {
        cfg.only_use_above_tabs = v;
    }
}

/// Build the `/betteradvancements` (and `/ba`) command tree.
pub fn build_commands() -> Vec<Command> {
    vec![
        Command::new(CMD_ROOT).alias(CMD_ALIAS),
        Command::new(&format!("{CMD_ROOT} status")),
        Command::new(&format!("{CMD_ROOT} config")),
        Command::new(&format!("{CMD_ROOT} set <key:word> <value:word>")),
        Command::new(&format!("{CMD_ROOT} progress [filter:word]")),
        Command::new(&format!("{CMD_ROOT} info <advancement:id>")),
        Command::new(&format!("{CMD_ROOT} cycle <mode:word>")),
        Command::new(&format!("{CMD_ROOT} reset")),
    ]
}

/// Execute a parsed `/betteradvancements` command.
pub fn handle_command(
    host: &mut dyn ServerHost,
    source: &command::CommandSource,
    inv: &command::CommandInvocation,
    cfg: &mut BetterAdvancementsConfig,
    snapshot: &mut ProgressSnapshot,
) -> runtime::Flow {
    let Some(root) = inv.literals.first() else {
        return runtime::Flow::Continue;
    };
    if root != CMD_ROOT && root != CMD_ALIAS {
        return runtime::Flow::Continue;
    }

    // Pull fresh player advancement JSON snapshot when invoked by a player.
    if let command::CommandSource::Player { player, .. } = source {
        if let Some(json) = player.advancements(host) {
            let parsed = rules::parse_advancements_json(&json);
            if !parsed.entries.is_empty() {
                snapshot.merge_json_snapshot(parsed);
            }
        }
    }

    let sub = inv.literals.get(1).map(|s| s.as_str()).unwrap_or("status");
    match sub {
        "status" => {
            reply(
                host,
                format!(
                    "[Better Advancements] v0.4.3-alpha.1 | {}",
                    cfg.summary_line()
                ),
            );
            let recipes = snapshot.recipe_count();
            let recipe_suffix = if recipes > 0 {
                format!(" ({recipes} recipe unlocks)")
            } else {
                String::new()
            };
            reply(
                host,
                format!(
                    "[Better Advancements] Tracked: {} completed, {} in progress, {} criteria obtained{recipe_suffix}",
                    snapshot.completed_count(),
                    snapshot.in_progress_count(),
                    snapshot.total_criteria_obtained()
                ),
            );
        }
        "config" => {
            reply(host, "[Better Advancements] Configuration (16 options):");
            for line in cfg.config_lines() {
                reply(host, format!("  {line}"));
            }
        }
        "reset" => {
            *cfg = BetterAdvancementsConfig::default();
            reply(
                host,
                format!(
                    "[Better Advancements] Reset all 16 options to defaults | {}",
                    cfg.summary_line()
                ),
            );
        }
        "set" => {
            let key = find_string_arg(inv, "key");
            let val = find_string_arg(inv, "value");
            match (key, val) {
                (Some(k), Some(v)) => match cfg.set_by_key(k, v) {
                    Ok(applied) => {
                        reply(host, format!("[Better Advancements] Set {k} = {applied}"));
                    }
                    Err(err) => {
                        reply(host, format!("[Better Advancements] Error: {err}"));
                    }
                },
                _ => {
                    reply(
                        host,
                        "[Better Advancements] Usage: /betteradvancements set <key> <value>",
                    );
                }
            }
        }
        "progress" => {
            let filter = find_string_arg(inv, "filter");
            for line in rules::format_progress_report(snapshot, cfg.detail_level, filter) {
                reply(host, line);
            }
        }
        "info" => {
            let Some(adv_id) = find_id_arg(inv, "advancement") else {
                reply(
                    host,
                    "[Better Advancements] Usage: /betteradvancements info <namespace:path>",
                );
                return runtime::Flow::Cancel;
            };
            match host.advancement(&adv_id) {
                Some(info) => {
                    let title = info
                        .display
                        .as_ref()
                        .map(|d| d.title.plain())
                        .unwrap_or_else(|| info.id.to_string());
                    let parent = info
                        .parent
                        .as_ref()
                        .map(|p| p.to_string())
                        .unwrap_or_else(|| "<root>".to_string());
                    reply(
                        host,
                        format!(
                            "[Better Advancements] {} (id={}, parent={}, criteria={})",
                            title,
                            info.id,
                            parent,
                            info.criteria.len()
                        ),
                    );
                    if let command::CommandSource::Player { player, .. } = source {
                        if let Some(prog) = player.advancement_progress(host, &adv_id) {
                            let pairs: Vec<(String, bool)> = prog
                                .criteria
                                .iter()
                                .map(|c| (c.name.clone(), c.obtained_at.is_some()))
                                .collect();
                            let done = prog.done;
                            let obtained = pairs.iter().filter(|(_, o)| *o).count();
                            reply(
                                host,
                                format!(
                                    "  Status: {} ({}/{} criteria)",
                                    if done { "DONE" } else { "IN PROGRESS" },
                                    obtained,
                                    pairs.len()
                                ),
                            );
                            let grid = CriterionGrid::find_optimal(
                                done,
                                &pairs,
                                cfg.detail_level,
                                200,
                                |s| (s.len() * 6) as i32,
                            );
                            for col in grid.columns {
                                for cell in col.cells {
                                    reply(host, format!("   {}{}", cell.prefix(), cell.text));
                                }
                            }
                        }
                    }
                }
                None => {
                    reply(
                        host,
                        format!("[Better Advancements] Advancement not found: {adv_id}"),
                    );
                }
            }
        }
        "cycle" => {
            let mode = find_string_arg(inv, "mode").unwrap_or("criteria");
            match mode.to_ascii_lowercase().as_str() {
                "criteria" => {
                    cfg.detail_level = cfg.detail_level.next();
                    reply(
                        host,
                        format!(
                            "[Better Advancements] criteria_detail = {}",
                            cfg.detail_level.as_str()
                        ),
                    );
                }
                "lines" => {
                    let next = cfg.line_mode().next();
                    cfg.set_line_mode(next);
                    reply(
                        host,
                        format!("[Better Advancements] lines = {}", next.as_str()),
                    );
                }
                "debug" => {
                    cfg.show_debug_coordinates = !cfg.show_debug_coordinates;
                    reply(
                        host,
                        format!(
                            "[Better Advancements] show_debug_coordinates = {}",
                            cfg.show_debug_coordinates
                        ),
                    );
                }
                _ => {
                    reply(
                        host,
                        "[Better Advancements] Unknown cycle target (use: criteria, lines, debug)",
                    );
                }
            }
        }
        _ => {
            reply(
                host,
                "[Better Advancements] Subcommands: status, config, set <key> <value>, progress [filter], info <id>, cycle <criteria|lines|debug>, reset",
            );
        }
    }

    runtime::Flow::Cancel
}

fn find_string_arg<'a>(inv: &'a command::CommandInvocation, name: &str) -> Option<&'a str> {
    inv.arguments.iter().find_map(|a| {
        if a.name == name {
            match &a.value {
                command::CommandArgumentValue::String(s) => Some(s.as_str()),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn find_id_arg(inv: &command::CommandInvocation, name: &str) -> Option<Identifier> {
    inv.arguments.iter().find_map(|a| {
        if a.name == name {
            match &a.value {
                command::CommandArgumentValue::Id(id) => Some(id.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

/// Push Better Advancements toolbar buttons on `"inventory"`, `"advancements"`, or `"mod"`.
pub fn populate_screen_widgets(
    screen: &ScreenView<'_>,
    is_own_mod_screen: bool,
    cfg: &BetterAdvancementsConfig,
    ui: &UiState,
    out: &mut Vec<ScreenWidget>,
) {
    match screen.id {
        "inventory" if cfg.add_to_inventory => {
            // Exact upstream BetterAdvancementsScreenButton placement & tab dimensions (28x32).
            let [x, y, w, _h] = screen.rect;
            out.push(ScreenWidget::button(
                widgets::INV_OPEN_BA,
                Text::literal("BA"),
                [x + w, y, 28.0, 32.0],
            ));
        }
        "advancements" => {
            let [x, y, _w, h] = screen.rect;
            let bar_y = (y + h + 4.0).max(2.0);
            out.push(ScreenWidget::button(
                widgets::ADV_OPEN_VIEW,
                Text::literal("BA View"),
                [x, bar_y, 52.0, 18.0],
            ));
            out.push(ScreenWidget::button(
                widgets::ADV_CYCLE_LINES,
                Text::literal(format!("Lines: {}", cfg.line_mode().as_str())),
                [x + 54.0, bar_y, 68.0, 18.0],
            ));
            out.push(ScreenWidget::button(
                widgets::ADV_CYCLE_CRITERIA,
                Text::literal(format!("Criteria: {}", cfg.detail_level.as_str())),
                [x + 124.0, bar_y, 82.0, 18.0],
            ));
            out.push(ScreenWidget::button(
                widgets::ADV_TOGGLE_DEBUG,
                Text::literal(if cfg.show_debug_coordinates {
                    "Coords: On"
                } else {
                    "Coords: Off"
                }),
                [x + 208.0, bar_y, 64.0, 18.0],
            ));
            out.push(ScreenWidget::button(
                widgets::ADV_OPEN_SETTINGS,
                Text::literal("Settings"),
                [x + 274.0, bar_y, 52.0, 18.0],
            ));
        }
        "mod" if is_own_mod_screen => {
            let [x, y, w, _h] = screen.rect;
            let top_y = y + 6.0;
            if ui.max_pages > 0 {
                out.push(ScreenWidget::button(
                    widgets::MOD_PAGE_PREV,
                    Text::literal("<"),
                    [x + 8.0, top_y, 18.0, 16.0],
                ));
                out.push(ScreenWidget::button(
                    widgets::MOD_PAGE_NEXT,
                    Text::literal(">"),
                    [x + 62.0, top_y, 18.0, 16.0],
                ));
            }
            out.push(ScreenWidget::button(
                widgets::MOD_ZOOM_OUT,
                Text::literal("-"),
                [x + w - 186.0, top_y, 18.0, 16.0],
            ));
            out.push(ScreenWidget::button(
                widgets::MOD_ZOOM_IN,
                Text::literal("+"),
                [x + w - 166.0, top_y, 18.0, 16.0],
            ));
            out.push(ScreenWidget::button(
                widgets::MOD_RESET_VIEW,
                Text::literal("Reset"),
                [x + w - 146.0, top_y, 38.0, 16.0],
            ));
            out.push(ScreenWidget::button(
                widgets::ADV_OPEN_SETTINGS,
                Text::literal("Config"),
                [x + w - 106.0, top_y, 46.0, 16.0],
            ));
            out.push(ScreenWidget::button(
                widgets::MOD_CLOSE,
                Text::literal("Close"),
                [x + w - 58.0, top_y, 50.0, 16.0],
            ));
        }
        _ => {}
    }
}

/// Handle clicks on Better Advancements widgets.
pub fn handle_widget_click(
    id: &str,
    cfg: &mut BetterAdvancementsConfig,
    ui: &mut UiState,
) -> (Option<bool>, Option<PendingClientAction>) {
    match id {
        widgets::INV_OPEN_BA | widgets::ADV_OPEN_VIEW => {
            (Some(true), Some(PendingClientAction::OpenModScreen))
        }
        widgets::MOD_CLOSE => {
            ui.store_scroll();
            (Some(true), Some(PendingClientAction::CloseModScreen))
        }
        widgets::ADV_OPEN_SETTINGS => (Some(true), Some(PendingClientAction::OpenModSettings)),
        widgets::ADV_CYCLE_LINES => {
            let next = cfg.line_mode().next();
            cfg.set_line_mode(next);
            (Some(true), None)
        }
        widgets::ADV_CYCLE_CRITERIA => {
            cfg.detail_level = cfg.detail_level.next();
            (Some(true), None)
        }
        widgets::ADV_TOGGLE_DEBUG => {
            cfg.show_debug_coordinates = !cfg.show_debug_coordinates;
            (Some(true), None)
        }
        widgets::MOD_ZOOM_IN => {
            ui.zoom = rules::step_zoom(ui.zoom, 1);
            (Some(true), None)
        }
        widgets::MOD_ZOOM_OUT => {
            ui.zoom = rules::step_zoom(ui.zoom, -1);
            (Some(true), None)
        }
        widgets::MOD_RESET_VIEW => {
            ui.reset_active_view();
            (Some(true), None)
        }
        widgets::MOD_PAGE_PREV => {
            ui.tab_page = ui.tab_page.saturating_sub(1);
            (Some(true), None)
        }
        widgets::MOD_PAGE_NEXT => {
            ui.tab_page = (ui.tab_page + 1).min(ui.max_pages);
            (Some(true), None)
        }
        _ => (None, None),
    }
}

/// Handle scroll wheel input on either our `mod` screen or vanilla `"advancements"`.
pub fn handle_screen_scroll(
    screen_id: &str,
    is_own_mod_screen: bool,
    scroll: [f64; 2],
    modifiers: u32,
    ui: &mut UiState,
) -> runtime::Flow {
    let ctrl_held = (modifiers & 0x2) != 0;
    let dy = scroll[1];
    if screen_id == "mod" && is_own_mod_screen {
        if ctrl_held {
            let step = if dy > 0.0 { 1 } else if dy < 0.0 { -1 } else { 0 };
            ui.zoom = rules::step_zoom(ui.zoom, step);
        } else {
            ui.scroll_x += scroll[0] * rules::SCROLL_WHEEL_STEP;
            ui.scroll_y += dy * rules::SCROLL_WHEEL_STEP;
        }
        return runtime::Flow::Cancel;
    }
    if screen_id == "advancements" && ctrl_held {
        let step = if dy > 0.0 { 1 } else if dy < 0.0 { -1 } else { 0 };
        ui.zoom = rules::step_zoom(ui.zoom, step);
    }
    runtime::Flow::Continue
}

/// Handle left-button drag panning on our `mod` screen.
pub fn handle_screen_drag(
    screen_id: &str,
    is_own_mod_screen: bool,
    button: i32,
    delta: [f32; 2],
    ui: &mut UiState,
) -> runtime::Flow {
    if screen_id == "mod" && is_own_mod_screen && button == 0 {
        ui.scroll_x += delta[0] as f64;
        ui.scroll_y += delta[1] as f64;
        return runtime::Flow::Cancel;
    }
    runtime::Flow::Continue
}

/// Handle key press on our `mod` screen (plus global Shift tracking).
pub fn handle_screen_key_pressed(
    screen_id: &str,
    is_own_mod_screen: bool,
    key: &str,
    modifiers: u32,
    ui: &mut UiState,
) -> (runtime::Flow, Option<PendingClientAction>) {
    if is_shift_key(key) || (modifiers & 0x1) != 0 {
        ui.shift_down = true;
    }
    if screen_id == "mod" && is_own_mod_screen {
        match key {
            "key.keyboard.escape" | "escape" => {
                ui.store_scroll();
                return (runtime::Flow::Cancel, Some(PendingClientAction::CloseModScreen));
            }
            "key.keyboard.equal" | "equal" => {
                ui.zoom = rules::step_zoom(ui.zoom, 1);
                return (runtime::Flow::Cancel, None);
            }
            "key.keyboard.minus" | "minus" => {
                ui.zoom = rules::step_zoom(ui.zoom, -1);
                return (runtime::Flow::Cancel, None);
            }
            "key.keyboard.page.up" | "page_up" if ui.max_pages > 0 => {
                ui.tab_page = ui.tab_page.saturating_sub(1);
                return (runtime::Flow::Cancel, None);
            }
            "key.keyboard.page.down" | "page_down" if ui.max_pages > 0 => {
                ui.tab_page = (ui.tab_page + 1).min(ui.max_pages);
                return (runtime::Flow::Cancel, None);
            }
            _ => {}
        }
    }
    (runtime::Flow::Continue, None)
}

/// Handle left-click on paginated namespace tabs on our `mod` screen.
pub fn handle_mod_tab_click(
    screen_rect: [f32; 4],
    mouse: [f32; 2],
    cfg: &BetterAdvancementsConfig,
    ui: &mut UiState,
) -> runtime::Flow {
    let [mx, my] = mouse;
    let [sw, sh] = [
        screen_rect[2].max(320.0) as i32,
        screen_rect[3].max(240.0) as i32,
    ];
    let layout = rules::ScreenLayout::compute(sw, sh, cfg.ui_scaling, ui.zoom);
    let pagination = rules::compute_tab_pages(
        ui.cached_tabs.len(),
        layout.window_w,
        layout.window_h,
        cfg.only_use_above_tabs,
        ui.tab_page,
    );
    for local_idx in 0..(pagination.end - pagination.start) {
        let (tab_type, slot) = TabType::tab_type_for_index(
            layout.window_w,
            layout.window_h,
            local_idx as i32,
            cfg.only_use_above_tabs,
        );
        if tab_type.is_mouse_over(
            layout.window_x,
            layout.window_y,
            slot,
            layout.window_w,
            layout.window_h,
            mx as f64,
            my as f64,
        ) {
            ui.switch_tab(pagination.start + local_idx);
            return runtime::Flow::Cancel;
        }
    }
    runtime::Flow::Continue
}

/// Returns true if `key` refers to a Shift key.
pub fn is_shift_key(key: &str) -> bool {
    matches!(
        key,
        "key.keyboard.left.shift" | "key.keyboard.right.shift" | "left_shift" | "right_shift" | "shift"
    )
}

/// Draw the subtle Better Advancements status overlay & optional debug coords over vanilla `"advancements"`.
pub fn draw_advancements_overlay(
    draw: &mut dyn DrawContext,
    screen: &ScreenView<'_>,
    cfg: &BetterAdvancementsConfig,
    snapshot: &ProgressSnapshot,
    ui: &UiState,
) {
    let [x, y, _w, _h] = screen.rect;
    let badge = format!(
        "BA | {} done | {} wip | {}% scale | zoom {:.1}x | {}",
        snapshot.completed_count(),
        snapshot.in_progress_count(),
        cfg.ui_scaling,
        ui.zoom,
        cfg.line_mode().as_str()
    );
    let bw = draw.text_width(&badge) + 8.0;
    let bx = x;
    let by = (y - 16.0).max(2.0);
    draw.fill([bx, by, bw, 13.0], color::rgba(0x18, 0x18, 0x20, 0xC8));
    draw.fill([bx, by + 12.0, bw, 1.0], cfg.default_completed_title_color);
    draw.text(&badge, [bx + 4.0, by + 2.0], color::rgb(0xEE, 0xEE, 0xF0), true);

    if cfg.show_debug_coordinates {
        let [mx, my] = screen.mouse;
        let rel_x = mx - x;
        let rel_y = my - y;
        let coord = format!("mouse=({mx:.0},{my:.0}) win=({rel_x:.0},{rel_y:.0})");
        let cw = draw.text_width(&coord) + 8.0;
        let [sw, _sh] = draw.size();
        let cx = (sw - cw - 4.0).max(4.0);
        let cy = 4.0;
        draw.fill([cx, cy, cw, 13.0], color::rgba(0x10, 0x10, 0x18, 0xD8));
        draw.text(&coord, [cx + 4.0, cy + 2.0], color::rgb(0xAA, 0xEE, 0xFF), true);
    }
}

/// Draw the full clean-room Better Advancements progress & criteria viewer on `Screen::Mod`.
pub fn draw_ba_mod_screen(
    draw: &mut dyn DrawContext,
    screen: &ScreenView<'_>,
    cfg: &BetterAdvancementsConfig,
    snapshot: &ProgressSnapshot,
    ui: &mut UiState,
) {
    let [sw, sh] = draw.size();
    let bg_alpha = if cfg.do_fade { 0xC0 } else { 0xF0 };
    draw.fill([0.0, 0.0, sw, sh], color::rgba(0x0D, 0x0E, 0x14, bg_alpha));

    let layout = ScreenLayout::compute(sw as i32, sh as i32, cfg.ui_scaling, ui.zoom);
    let wx = layout.window_x as f32;
    let wy = layout.window_y as f32;
    let ww = layout.window_w as f32;
    let wh = layout.window_h as f32;

    // Outer frame & dark slate body (clean-room replacement for window.png).
    draw.fill([wx - 2.0, wy - 2.0, ww + 4.0, wh + 4.0], color::rgb(0x2B, 0x2F, 0x3A));
    draw.fill([wx, wy, ww, wh], color::rgb(0x1A, 0x1D, 0x25));
    draw.fill_gradient(
        [wx, wy, ww, 20.0],
        color::rgb(0x2C, 0x33, 0x42),
        color::rgb(0x1E, 0x22, 0x2D),
    );
    draw.fill([wx, wy + 20.0, ww, 1.0], cfg.default_completed_title_color);

    let title = format!(
        "Better Advancements  ({} done, {} wip, zoom {:.1}x, {}%)",
        snapshot.completed_count(),
        snapshot.in_progress_count(),
        layout.zoom,
        cfg.ui_scaling
    );
    draw.text(&title, [wx + 10.0, wy + 6.0], color::rgb(0xFF, 0xFF, 0xFF), true);

    // Namespace tabs using exact TabType placement & pagination math (Above/Right/Left or Above-only).
    let mut tabs = snapshot.namespaces(false);
    if tabs.is_empty() {
        tabs.push("minecraft".to_string());
    }
    if cfg.order_tabs_alphabetically {
        rules::sort_tabs_alphabetically(&mut tabs, |s| s.as_str(), |s| s.as_str());
    }
    if ui.selected_tab >= tabs.len() {
        ui.selected_tab = 0;
    }
    ui.cached_tabs = tabs.clone();
    let pagination = rules::compute_tab_pages(
        tabs.len(),
        layout.window_w,
        layout.window_h,
        cfg.only_use_above_tabs,
        ui.tab_page,
    );
    ui.tab_page = pagination.page;
    ui.max_pages = pagination.max_page;
    ui.page_offset = pagination.start;

    if pagination.max_page > 0 {
        let page_text = format!("{} / {}", pagination.page + 1, pagination.max_page + 1);
        let pw = draw.text_width(&page_text);
        draw.text(
            &page_text,
            [wx + ww * 0.5 - pw * 0.5, wy + 2.0 - 14.0],
            color::rgb(0xFF, 0xFF, 0xFF),
            true,
        );
    }

    let [mx, my] = screen.mouse;
    let mut hovered_tab: Option<&str> = None;
    for (local_idx, ns) in tabs[pagination.start..pagination.end].iter().enumerate() {
        let global_idx = pagination.start + local_idx;
        let (tab_type, slot) = TabType::tab_type_for_index(
            layout.window_w,
            layout.window_h,
            local_idx as i32,
            cfg.only_use_above_tabs,
        );
        let tx = (layout.window_x + tab_type.get_x(slot, layout.window_w, layout.window_h)) as f32;
        let ty = (layout.window_y + tab_type.get_y(slot, layout.window_w, layout.window_h)) as f32;
        let tw = tab_type.width() as f32;
        let th = tab_type.height() as f32;
        let selected = global_idx == ui.selected_tab;
        if tab_type.is_mouse_over(
            layout.window_x,
            layout.window_y,
            slot,
            layout.window_w,
            layout.window_h,
            mx as f64,
            my as f64,
        ) {
            hovered_tab = Some(ns.as_str());
        }
        let bg = if selected {
            color::rgb(0x36, 0x41, 0x56)
        } else {
            color::rgb(0x21, 0x25, 0x30)
        };
        let border = if selected {
            cfg.default_completed_title_color
        } else {
            color::rgb(0x45, 0x4C, 0x5E)
        };
        draw.fill([tx, ty, tw, th], border);
        draw.fill([tx + 1.0, ty + 1.0, tw - 2.0, th - 2.0], bg);
        let short = ns.chars().take(3).collect::<String>().to_uppercase();
        let lw = draw.text_width(&short);
        draw.text(
            &short,
            [tx + (tw - lw) * 0.5, ty + (th - 8.0) * 0.5],
            if selected {
                color::rgb(0xFF, 0xFF, 0xFF)
            } else {
                color::rgb(0xB8, 0xC0, 0xD0)
            },
            true,
        );
    }

    // Inner clipped tree canvas.
    let [ix, iy, iw, ih] = layout.inner_rect();
    draw.fill([ix, iy, iw, ih], color::rgb(0x12, 0x14, 0x1A));
    let clipped = draw.push_clip([ix, iy, iw, ih]).is_ok();

    let active_ns = &tabs[ui.selected_tab];
    let entries: Vec<&AdvancementProgressEntry> = snapshot
        .entries
        .values()
        .filter(|e| !e.id.contains(":recipes/"))
        .filter(|e| e.id.split_once(':').map(|(n, _)| n).unwrap_or("minecraft") == active_ns)
        .collect();

    ui.node_rects.clear();
    let mut hovered_entry: Option<&AdvancementProgressEntry> = None;

    if entries.is_empty() {
        let msg = "No advancement progress tracked yet. Earn an advancement or run /betteradvancements progress.";
        let mw = draw.text_width(msg);
        draw.text(
            msg,
            [ix + (iw - mw) * 0.5, iy + ih * 0.5 - 4.0],
            color::rgb(0xA0, 0xA8, 0xB8),
            true,
        );
    } else {
        let scale = layout.zoom;
        let card_w = (128.0 * scale).min(iw - 16.0);
        let card_h = 26.0 * scale;
        let gap_x = 18.0 * scale;
        let gap_y = 14.0 * scale;
        let cols = ((iw - 16.0) / (card_w + gap_x)).floor().max(1.0) as usize;
        let rows = entries.len().div_ceil(cols);
        let content_w = (cols.min(entries.len()) as f32 * (card_w + gap_x) - gap_x + 24.0).ceil() as i32;
        let content_h = (rows as f32 * (card_h + gap_y) - gap_y + 24.0).ceil() as i32;
        ui.scroll_x = rules::clamp_scroll(ui.scroll_x.round() as i32, 0, content_w, iw.round() as i32) as f64;
        ui.scroll_y = rules::clamp_scroll(ui.scroll_y.round() as i32, 0, content_h, ih.round() as i32) as f64;
        ui.store_scroll();

        let line_mode = cfg.line_mode();
        let mut centers = Vec::with_capacity(entries.len());

        for (i, entry) in entries.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let nx = ix + 12.0 + ui.scroll_x as f32 + col as f32 * (card_w + gap_x);
            let ny = iy + 12.0 + ui.scroll_y as f32 + row as f32 * (card_h + gap_y);
            centers.push((nx + card_w * 0.5, ny + card_h * 0.5, entry.done));
        }

        // Connection lines between adjacent entries matching configured LineMode & colors,
        // with black border pass behind the inner colored pass (matching BetterAdvancementWidget.drawConnection).
        if line_mode != LineMode::Hidden {
            let screen_scale = scale.round().clamp(1.0, 4.0) as i32;
            let border_w = if line_mode == LineMode::Direct {
                rules::direct_line_thickness(screen_scale, true)
            } else {
                3.0
            };
            let inner_w = if line_mode == LineMode::Direct {
                rules::direct_line_thickness(screen_scale, false)
            } else {
                1.5
            };
            for pass in [true, false] {
                for i in 1..centers.len() {
                    let (px, py, _) = centers[i - 1];
                    let (cx, cy, done) = centers[i];
                    let bdi = BetterDisplayInfo::from_config(entries[i].id.clone(), cfg);
                    let line_col = if pass {
                        color::rgb(0, 0, 0)
                    } else {
                        bdi.line_color(done)
                    };
                    let width = if pass { border_w } else { inner_w };
                    for seg in rules::compute_connection_segments(px, py, cx, cy, line_mode, line_col) {
                        draw_segment(draw, seg, width);
                    }
                }
            }
        }

        // Cards tinted with BetterDisplayInfo completed/uncompleted colors.
        for (i, entry) in entries.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let nx = ix + 12.0 + ui.scroll_x as f32 + col as f32 * (card_w + gap_x);
            let ny = iy + 12.0 + ui.scroll_y as f32 + row as f32 * (card_h + gap_y);
            let bdi = BetterDisplayInfo::from_config(entry.id.clone(), cfg);
            let frame_color = bdi.icon_color(entry.done);
            let title_color = bdi.title_color(entry.done);
            let rect = [nx, ny, card_w, card_h];
            let is_hovered =
                mx >= nx && mx <= nx + card_w && my >= ny && my <= ny + card_h && my >= iy && my <= iy + ih;
            if is_hovered {
                hovered_entry = Some(entry);
            }

            draw.fill(
                rect,
                if is_hovered {
                    color::rgb(0xFF, 0xFF, 0xFF)
                } else {
                    frame_color
                },
            );
            draw.fill(
                [nx + 1.0, ny + 1.0, card_w - 2.0, card_h - 2.0],
                color::rgb(0x22, 0x27, 0x33),
            );

            let label = entry
                .id
                .split_once(':')
                .map(|(_, p)| p)
                .unwrap_or(entry.id.as_str());
            let truncated: String = label.chars().take(18).collect();
            draw.text(&truncated, [nx + 6.0, ny + 5.0 * scale], title_color, true);
            let count = format!(
                "{}{}/{}",
                if entry.done { "DONE " } else { "" },
                entry.obtained_criteria.len(),
                entry.total_criteria().max(entry.obtained_criteria.len())
            );
            draw.text(
                &count,
                [nx + 6.0, ny + 14.0 * scale],
                if entry.done {
                    cfg.default_completed_icon_color
                } else {
                    color::rgb(0xC0, 0xC8, 0xD8)
                },
                false,
            );
            ui.node_rects.push((entry.id.clone(), rect));
        }
    }

    if clipped {
        let _ = draw.pop_clip();
    }

    // Hover CriterionGrid tooltip (honors criteriaDetail & criteriaDetailRequiresShift).
    if let Some(entry) = hovered_entry {
        let mut lines = Vec::new();
        lines.push(Text::literal(entry.id.clone()));
        lines.push(Text::literal(if entry.done {
            "Status: Completed"
        } else {
            "Status: In Progress"
        }));
        if CriterionGrid::should_display(cfg.detail_level, cfg.requires_shift, ui.shift_down) {
            let pairs = entry.criteria_pairs();
            let grid = CriterionGrid::find_optimal(
                entry.done,
                &pairs,
                cfg.detail_level,
                220,
                |s| draw.text_width(s).ceil() as i32,
            );
            for col in grid.columns {
                for cell in col.cells {
                    lines.push(Text::literal(format!("{}{}", cell.prefix(), cell.text)));
                }
            }
        } else if cfg.detail_level != CriteriaDetail::Off && cfg.requires_shift {
            lines.push(Text::literal("(Hold Shift for criteria details)"));
        }
        let _ = draw.gui_tooltip(&lines, screen.mouse);
    } else if let Some(ns) = hovered_tab {
        let count = snapshot
            .entries
            .values()
            .filter(|e| !e.id.contains(":recipes/"))
            .filter(|e| e.id.split_once(':').map(|(n, _)| n).unwrap_or("minecraft") == ns)
            .count();
        let lines = vec![Text::literal(format!("{ns} ({count} advancements)"))];
        let _ = draw.gui_tooltip(&lines, screen.mouse);
    }

    // Bottom status bar & optional debug coordinates.
    let footer = format!("Config: {}", cfg.summary_line());
    draw.text(
        &footer,
        [wx + 8.0, wy + wh - 11.0],
        color::rgb(0x90, 0x99, 0xAA),
        false,
    );
    if cfg.show_debug_coordinates {
        let [mx, my] = screen.mouse;
        let dbg = format!(
            "mouse=({mx:.0},{my:.0}) scroll=({:.0},{:.0}) zoom={:.1}x",
            ui.scroll_x, ui.scroll_y, ui.zoom
        );
        let dw = draw.text_width(&dbg);
        draw.text(
            &dbg,
            [wx + ww - dw - 8.0, wy + wh - 11.0],
            color::rgb(0xAA, 0xEE, 0xFF),
            true,
        );
    }
}

fn draw_segment(draw: &mut dyn DrawContext, seg: ConnectionSegment, thickness: f32) {
    let half = thickness * 0.5;
    if (seg.y1 - seg.y2).abs() < 0.5 {
        let x = seg.x1.min(seg.x2);
        let w = (seg.x2 - seg.x1).abs().max(thickness);
        draw.fill([x, seg.y1 - half, w, thickness], seg.color);
    } else if (seg.x1 - seg.x2).abs() < 0.5 {
        let y = seg.y1.min(seg.y2);
        let h = (seg.y2 - seg.y1).abs().max(thickness);
        draw.fill([seg.x1 - half, y, thickness, h], seg.color);
    } else {
        let dx = seg.x2 - seg.x1;
        let dy = seg.y2 - seg.y1;
        let len = (dx * dx + dy * dy).sqrt().max(0.001);
        let nx = -dy / len * half;
        let ny = dx / len * half;
        draw.quad(
            [
                [seg.x1 + nx, seg.y1 + ny],
                [seg.x2 + nx, seg.y2 + ny],
                [seg.x2 - nx, seg.y2 - ny],
                [seg.x1 - nx, seg.y1 - ny],
            ],
            seg.color,
        );
    }
}
