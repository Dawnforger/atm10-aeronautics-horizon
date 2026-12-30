//! Clean-room procedural Horizon UI for AE2:Crafting Tree (`CraftingTreeScreen`,
//! `SettingScreen`, `CraftingTreeWidget`, and toolbar `ChangeButton`s).
//!
//! Uses zero upstream textures or screen JSONs (`ARR_USE_JAR`). Every panel, border,
//! checkbox, button, connector line, and badge is drawn procedurally with `DrawContext`.

use crate::game::{lock, save_screenshot_png};
use crate::rules::{
    self, Config, CraftingPlan, CraftingTreeBuilder, NavDir, NodeManager, StackKind, Viewport,
    get_draw_amount, layout, node_tooltip_lines, render_tree_png,
};
use mod_api::*;
use std::sync::Mutex;

/// Which sub-screen is currently displayed when Horizon's mod screen is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Tree,
    Settings,
}

/// Actions that require `&mut dyn ClientHost` and therefore execute on the next `client_tick_pre`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingAction {
    Open(Page),
    Close,
    ExportScreenshot,
}

/// Color palette (clean-room procedural theme inspired by AE2's high-contrast slate UI).
mod palette {
    pub const BACKDROP: u32 = 0x8800_0000;
    pub const PANEL_BORDER: u32 = 0xFF1F_2330;
    pub const PANEL_BG: u32 = 0xFF2D_3142;
    pub const CANVAS_BG: u32 = 0xFFCB_CCD4;
    pub const CANVAS_BORDER: u32 = 0xFF41_3F54;
    pub const TITLE_TEXT: u32 = 0xFFF2_F2F2;
    pub const MUTED_TEXT: u32 = 0xFFB4_BAC4;
    pub const BTN_BG: u32 = 0xFF41_4861;
    pub const BTN_HOVER: u32 = 0xFF56_6080;
    pub const BTN_ACTIVE: u32 = 0xFF3B_6E9C;
    pub const NODE_OK_BORDER: u32 = 0xFF41_3F54;
    pub const NODE_CRAFT_BORDER: u32 = 0xFF2E_6F95;
    pub const NODE_MISSING_BORDER: u32 = 0xFFCE_2401;
    pub const NODE_SELECTED_BORDER: u32 = 0xFFAC_E9FF;
    pub const NODE_OK_FILL: u32 = 0xFFE6_E8EE;
    pub const NODE_MISSING_FILL: u32 = 0xFFF6_E1DD;
    pub const NODE_BADGE: u32 = 0xFF1F_2330;
    pub const LINE: u32 = 0xFF14_1418;
    pub const TOOLTIP_BG: u32 = 0xEE18_1A24;
    pub const TOOLTIP_BORDER: u32 = 0xFF5B_6480;
}

/// Procedural toolbar button descriptor.
#[derive(Clone, Copy, Debug)]
struct ButtonDef {
    id: ButtonId,
    label: &'static str,
    tooltip: &'static str,
    y_offset: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ButtonId {
    Settings,
    Screenshot,
    MissingOnly,
    CompactMode,
    ResetView,
    Close,
    ToggleCompact,
    ToggleShotCount,
    ToggleMissingDefault,
}

const TREE_BUTTONS: [ButtonDef; 6] = [
    ButtonDef { id: ButtonId::Settings, label: "S", tooltip: "Settings", y_offset: 20.0 },
    ButtonDef { id: ButtonId::Screenshot, label: "P", tooltip: "Export PNG", y_offset: 42.0 },
    ButtonDef { id: ButtonId::MissingOnly, label: "!", tooltip: "Show Missing Only", y_offset: 64.0 },
    ButtonDef { id: ButtonId::CompactMode, label: "C", tooltip: "Toggle Compact Layout", y_offset: 86.0 },
    ButtonDef { id: ButtonId::ResetView, label: "R", tooltip: "Reset View", y_offset: 108.0 },
    ButtonDef { id: ButtonId::Close, label: "X", tooltip: "Close", y_offset: 130.0 },
];

/// Mutable client UI state shared across render/input/tick hooks.
pub struct UiState {
    pub open: bool,
    pub page: Page,
    pub missing_only: bool,
    pub plan: CraftingPlan,
    pub manager: Option<NodeManager>,
    pub viewport: Viewport,
    pub pending: Option<PendingAction>,
    pub last_status: Option<String>,
}

impl Default for UiState {
    fn default() -> Self {
        let plan = rules::sample_plan();
        let cfg = Config::default();
        let manager = CraftingTreeBuilder::build(&plan, cfg.show_missing_only_by_default, cfg.use_compact_tree);
        Self {
            open: false,
            page: Page::Tree,
            missing_only: cfg.show_missing_only_by_default,
            plan,
            manager,
            viewport: Viewport::default(),
            pending: None,
            last_status: None,
        }
    }
}

/// Thread-safe UI handle held in `Ae2ct::state`.
#[derive(Default)]
pub struct TreeUi {
    inner: Mutex<UiState>,
}

impl TreeUi {
    pub fn is_open(&self) -> bool {
        lock(&self.inner).open
    }

    pub fn queue_open(&self, page: Page, cfg: Config) {
        let mut st = lock(&self.inner);
        st.page = page;
        st.missing_only = cfg.show_missing_only_by_default;
        st.rebuild(cfg);
        st.viewport.reset();
        st.pending = Some(PendingAction::Open(page));
    }

    pub fn sync_config(&self, cfg: Config) {
        let mut st = lock(&self.inner);
        if let Some(m) = st.manager.as_mut()
            && m.now_mode != cfg.use_compact_tree
        {
            m.relayout(cfg.use_compact_tree);
        }
    }

    pub fn on_screen_closing(&self) {
        let mut st = lock(&self.inner);
        st.open = false;
    }

    pub fn take_pending(&self) -> Option<PendingAction> {
        lock(&self.inner).pending.take()
    }

    pub fn set_open(&self, open: bool) {
        lock(&self.inner).open = open;
    }

    pub fn set_status(&self, msg: String) {
        lock(&self.inner).last_status = Some(msg);
    }

    #[cfg(test)]
    pub(crate) fn last_status(&self) -> Option<String> {
        lock(&self.inner).last_status.clone()
    }

    #[cfg(test)]
    pub(crate) fn page(&self) -> Page {
        lock(&self.inner).page
    }

    #[cfg(test)]
    pub(crate) fn selected_node(&self) -> Option<usize> {
        lock(&self.inner).viewport.selected_node
    }

    /// Export the currently displayed tree to a PNG diagram in `screenshots/`.
    pub fn export_png(&self, cfg: Config) -> Result<String, String> {
        let st = lock(&self.inner);
        let Some(ref mgr) = st.manager else {
            return Err("Waiting for craft confirm calculation to complete".to_owned());
        };
        let bytes = render_tree_png(mgr, cfg.screenshot_show_count);
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        save_screenshot_png(cwd, &bytes)
            .map(|p| format!("Saved crafting tree PNG: {}", p.display()))
            .map_err(|e| format!("Screenshot failed: {e}"))
    }

    /// Draw the currently active page (`CraftingTreeScreen` or `SettingScreen`).
    pub fn draw(&self, host: &dyn ClientHost, draw: &mut dyn DrawContext, screen: &ScreenView<'_>, cfg: Config) {
        if host.mod_screen() != Some(rules::MOD_ID) {
            return;
        }
        let mut st = lock(&self.inner);
        st.open = true;
        if let Some(ref mut mgr) = st.manager
            && mgr.now_mode != cfg.use_compact_tree
        {
            mgr.relayout(cfg.use_compact_tree);
        }

        let size = draw.size();
        draw.fill([0.0, 0.0, size[0], size[1]], palette::BACKDROP);

        match st.page {
            Page::Tree => draw_tree_screen(host, draw, &st, screen.mouse, cfg),
            Page::Settings => draw_settings_screen(draw, screen.mouse, cfg),
        }
    }

    /// Handle mouse press (`0` = left, `1` = right, `2` = middle reset).
    pub fn press(
        &self,
        host: &dyn ClientHost,
        screen: &ScreenView<'_>,
        button: i32,
        cfg_slot: &Mutex<Config>,
    ) -> Flow {
        let on_screen = host.mod_screen() == Some(rules::MOD_ID);
        self.press_inner(
            on_screen,
            [screen.rect[2], screen.rect[3]],
            screen.mouse,
            button,
            cfg_slot,
            |key, val| host.set_setting(rules::MOD_ID, key, bool_str(val)),
        )
    }

    pub(crate) fn press_inner(
        &self,
        on_screen: bool,
        size: [f32; 2],
        mouse: [f32; 2],
        button: i32,
        cfg_slot: &Mutex<Config>,
        on_setting: impl FnOnce(&str, bool),
    ) -> Flow {
        if !on_screen {
            return Flow::Continue;
        }
        let mut st = lock(&self.inner);

        match st.page {
            Page::Tree => {
                let (ox, oy) = centered_origin(size, layout::SCREEN_W, layout::SCREEN_H);
                let lx = mouse[0] - ox;
                let ly = mouse[1] - oy;

                // Left toolbar buttons (20 px wide column at x = -22 relative to panel)
                for b in TREE_BUTTONS {
                    let rect = [-22.0, b.y_offset, 18.0, 18.0];
                    if inside(lx, ly, rect) {
                        match b.id {
                            ButtonId::Settings => st.page = Page::Settings,
                            ButtonId::Screenshot => st.pending = Some(PendingAction::ExportScreenshot),
                            ButtonId::MissingOnly => {
                                st.missing_only = !st.missing_only;
                                let cfg = *lock(cfg_slot);
                                st.rebuild(cfg);
                            }
                            ButtonId::CompactMode => {
                                let cfg = {
                                    let mut c = lock(cfg_slot);
                                    c.use_compact_tree = !c.use_compact_tree;
                                    *c
                                };
                                on_setting(Config::KEY_USE_COMPACT_TREE, cfg.use_compact_tree);
                                if let Some(ref mut mgr) = st.manager {
                                    mgr.relayout(cfg.use_compact_tree);
                                }
                            }
                            ButtonId::ResetView => st.viewport.reset(),
                            ButtonId::Close => st.pending = Some(PendingAction::Close),
                            _ => {}
                        }
                        return Flow::Cancel;
                    }
                }

                // Middle click resets scroll & offset (matches CraftingTreeWidget.mouseClicked button == 2)
                if button == 2 {
                    st.viewport.reset();
                    return Flow::Cancel;
                }

                // Left/right click selects a node and notes EMI/JEI recipe lookup status.
                if (button == 0 || button == 1)
                    && let Some(pt) = st.viewport.hit_test_grid(f64::from(lx), f64::from(ly))
                    && let Some(node_info) = st.manager.as_ref().and_then(|mgr| {
                        let id = mgr.node_id_at(pt)?;
                        let node = mgr.nodes.get(id)?;
                        let idx = node
                            .parent
                            .and_then(|p| mgr.nodes.get(p))
                            .and_then(|p| p.sub_nodes.iter().position(|&c| c == id))
                            .unwrap_or(0);
                        Some((id, idx, node.stack.what.id.clone()))
                    })
                {
                    let (id, idx, item_id) = node_info;
                    st.viewport.selected_node = Some(id);
                    st.viewport.selected_node_idx = idx;
                    let action = if button == 0 { "recipes" } else { "uses" };
                    st.last_status = Some(format!(
                        "Selected {item_id} (EMI/JEI {action} unavailable in Horizon)"
                    ));
                    return Flow::Cancel;
                }

                Flow::Cancel
            }
            Page::Settings => {
                let (ox, oy) = centered_origin(size, layout::SETTING_W, layout::SETTING_H);
                let lx = mouse[0] - ox;
                let ly = mouse[1] - oy;

                if inside(lx, ly, [layout::SETTING_W - 24.0, 4.0, 18.0, 16.0]) {
                    st.page = Page::Tree;
                    return Flow::Cancel;
                }
                let toggles = [
                    (25.0, ButtonId::ToggleCompact),
                    (50.0, ButtonId::ToggleShotCount),
                    (75.0, ButtonId::ToggleMissingDefault),
                ];
                for (y, id) in toggles {
                    if inside(lx, ly, [10.0, y, 180.0, 18.0]) {
                        let (key, val, cfg) = {
                            let mut c = lock(cfg_slot);
                            let (k, v) = match id {
                                ButtonId::ToggleCompact => {
                                    c.use_compact_tree = !c.use_compact_tree;
                                    (Config::KEY_USE_COMPACT_TREE, c.use_compact_tree)
                                }
                                ButtonId::ToggleShotCount => {
                                    c.screenshot_show_count = !c.screenshot_show_count;
                                    (Config::KEY_SCREENSHOT_SHOW_COUNT, c.screenshot_show_count)
                                }
                                ButtonId::ToggleMissingDefault => {
                                    c.show_missing_only_by_default = !c.show_missing_only_by_default;
                                    (
                                        Config::KEY_SHOW_MISSING_ONLY_BY_DEFAULT,
                                        c.show_missing_only_by_default,
                                    )
                                }
                                _ => unreachable!(),
                            };
                            (k, v, *c)
                        };
                        on_setting(key, val);
                        if id == ButtonId::ToggleCompact
                            && let Some(ref mut mgr) = st.manager
                        {
                            mgr.relayout(cfg.use_compact_tree);
                        }
                        return Flow::Cancel;
                    }
                }
                Flow::Cancel
            }
        }
    }

    /// Handle mouse drag panning inside the tree canvas.
    pub fn drag(&self, host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32, delta: [f32; 2]) -> Flow {
        if host.mod_screen() != Some(rules::MOD_ID) {
            return Flow::Continue;
        }
        let mut st = lock(&self.inner);
        if st.page != Page::Tree {
            return Flow::Continue;
        }
        let (ox, oy) = centered_origin([screen.rect[2], screen.rect[3]], layout::SCREEN_W, layout::SCREEN_H);
        let lx = (screen.mouse[0] - ox) as f64;
        let ly = (screen.mouse[1] - oy) as f64;
        if st.viewport.on_drag(lx, ly, button, f64::from(delta[0]), f64::from(delta[1])) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Handle mouse wheel zooming inside the tree canvas.
    pub fn scroll(&self, host: &dyn ClientHost, screen: &ScreenView<'_>, scroll: [f64; 2]) -> Flow {
        if host.mod_screen() != Some(rules::MOD_ID) {
            return Flow::Continue;
        }
        let mut st = lock(&self.inner);
        if st.page != Page::Tree {
            return Flow::Continue;
        }
        let (ox, oy) = centered_origin([screen.rect[2], screen.rect[3]], layout::SCREEN_W, layout::SCREEN_H);
        let lx = (screen.mouse[0] - ox) as f64;
        let ly = (screen.mouse[1] - oy) as f64;
        if st.viewport.on_scroll(lx, ly, scroll[1]) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    /// Handle arrow-key navigation and Escape back/close.
    pub fn key(&self, host: &dyn ClientHost, key: &str) -> Flow {
        self.key_inner(host.mod_screen() == Some(rules::MOD_ID), key)
    }

    pub(crate) fn key_inner(&self, on_screen: bool, key: &str) -> Flow {
        if !on_screen {
            return Flow::Continue;
        }
        let mut st = lock(&self.inner);
        if key == "Escape" || key == "escape" || key == "key.keyboard.escape" {
            if st.page == Page::Settings {
                st.page = Page::Tree;
            } else {
                st.pending = Some(PendingAction::Close);
            }
            return Flow::Cancel;
        }
        if st.page != Page::Tree {
            return Flow::Continue;
        }
        let dir = match key {
            "ArrowRight" | "Right" | "right" | "key.keyboard.right" => Some(NavDir::Right),
            "ArrowLeft" | "Left" | "left" | "key.keyboard.left" => Some(NavDir::Left),
            "ArrowUp" | "Up" | "up" | "key.keyboard.up" => Some(NavDir::Up),
            "ArrowDown" | "Down" | "down" | "key.keyboard.down" => Some(NavDir::Down),
            _ => None,
        };
        if let Some(d) = dir {
            let mgr_opt = st.manager.clone();
            if let Some(ref mgr) = mgr_opt {
                st.viewport.navigate(mgr, d);
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

impl UiState {
    fn rebuild(&mut self, cfg: Config) {
        self.manager = CraftingTreeBuilder::build(&self.plan, self.missing_only, cfg.use_compact_tree);
    }
}

fn bool_str(v: bool) -> &'static str {
    if v { "true" } else { "false" }
}

fn centered_origin(size: [f32; 2], w: f32, h: f32) -> (f32, f32) {
    (((size[0] - w) * 0.5).floor(), ((size[1] - h) * 0.5).floor())
}

fn inside(x: f32, y: f32, rect: [f32; 4]) -> bool {
    x >= rect[0] && x <= rect[0] + rect[2] && y >= rect[1] && y <= rect[1] + rect[3]
}

fn draw_panel(draw: &mut dyn DrawContext, rect: [f32; 4], bg: u32, border: u32) {
    draw.fill(rect, border);
    draw.fill([rect[0] + 1.0, rect[1] + 1.0, rect[2] - 2.0, rect[3] - 2.0], bg);
}

fn draw_tree_screen(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    st: &UiState,
    mouse: [f32; 2],
    cfg: Config,
) {
    let (ox, oy) = centered_origin(draw.size(), layout::SCREEN_W, layout::SCREEN_H);
    draw_panel(draw, [ox, oy, layout::SCREEN_W, layout::SCREEN_H], palette::PANEL_BG, palette::PANEL_BORDER);
    draw.text("Crafting Tree", [ox + 8.0, oy + 7.0], palette::TITLE_TEXT, true);

    let mode_tag = if cfg.use_compact_tree { "Compact" } else { "Loose" };
    let filter_tag = if st.missing_only { " | Missing Only" } else { "" };
    let header_info = format!("{mode_tag}{filter_tag} | {:.1}x", st.viewport.scroll);
    let hw = draw.text_width(&header_info);
    draw.text(
        &header_info,
        [ox + layout::SCREEN_W - hw - 10.0, oy + 7.0],
        palette::MUTED_TEXT,
        false,
    );

    // Canvas background & border
    let cx = ox + layout::AREA_X;
    let cy = oy + layout::AREA_Y;
    draw_panel(draw, [cx - 1.0, cy - 1.0, layout::AREA_W + 2.0, layout::AREA_H + 2.0], palette::CANVAS_BG, palette::CANVAS_BORDER);

    // Draw toolbar buttons on the left side
    let mut hovered_tip: Option<&'static str> = None;
    for b in TREE_BUTTONS {
        let bx = ox - 22.0;
        let by = oy + b.y_offset;
        let is_hover = inside(mouse[0], mouse[1], [bx, by, 18.0, 18.0]);
        let is_active = match b.id {
            ButtonId::MissingOnly => st.missing_only,
            ButtonId::CompactMode => cfg.use_compact_tree,
            _ => false,
        };
        let bg = if is_hover {
            palette::BTN_HOVER
        } else if is_active {
            palette::BTN_ACTIVE
        } else {
            palette::BTN_BG
        };
        draw_panel(draw, [bx, by, 18.0, 18.0], bg, palette::PANEL_BORDER);
        draw.text(b.label, [bx + 6.0, by + 5.0], palette::TITLE_TEXT, true);
        if is_hover {
            hovered_tip = Some(b.tooltip);
        }
    }

    // Draw clipped tree contents
    let clipped = draw.push_clip([cx, cy, layout::AREA_W, layout::AREA_H]).is_ok();
    if let Some(ref mgr) = st.manager
        && let Some(root) = mgr.root
    {
        draw_node_recursive(host, draw, mgr, root, ox, oy, &st.viewport);
    } else {
        draw.text("No matching nodes", [cx + 12.0, cy + 12.0], palette::CANVAS_BORDER, false);
    }
    if clipped {
        let _ = draw.pop_clip();
    }

    // Status footer
    if let Some(ref status) = st.last_status {
        draw.text_scaled(status, [ox + 10.0, oy + layout::SCREEN_H - 13.0], palette::MUTED_TEXT, false, 0.8);
    } else {
        draw.text_scaled(
            "Scroll: zoom | Drag: pan | Mid-click: reset | Arrows: navigate",
            [ox + 10.0, oy + layout::SCREEN_H - 13.0],
            palette::MUTED_TEXT,
            false,
            0.8,
        );
    }

    // Hover tooltip for tree node or toolbar button
    if let Some(tip) = hovered_tip {
        draw_tooltip(draw, mouse, &[tip.to_owned()]);
    } else if let Some(ref mgr) = st.manager {
        let lx = (mouse[0] - ox) as f64;
        let ly = (mouse[1] - oy) as f64;
        if let Some(pt) = st.viewport.hit_test_grid(lx, ly)
            && let Some(id) = mgr.node_id_at(pt)
        {
            let lines = node_tooltip_lines(mgr, id, &st.plan.recipes.output.what);
            if !lines.is_empty() {
                draw_tooltip(draw, mouse, &lines);
            }
        }
    }
}

fn draw_node_recursive(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    mgr: &NodeManager,
    node_id: usize,
    ox: f32,
    oy: f32,
    vp: &Viewport,
) {
    let Some(node) = mgr.nodes.get(node_id) else { return };
    let s = vp.scroll;
    let x = ox + ((node.point.x * vp.spacing_x + vp.output_x) as f32 * s);
    let y = oy + ((node.point.y * vp.spacing_y + vp.output_y) as f32 * s);
    let sl = vp.stack_length as f32 * s;
    let half_gap = (vp.spacing_y as f32 * 0.5) * s;

    if !node.sub_nodes.is_empty() {
        draw.fill([x + sl, y + sl, 1.0, half_gap], palette::LINE);
    }

    let slot_size = 22.0 * s;
    let is_selected = vp.selected_node == Some(node_id);
    let border = if is_selected {
        palette::NODE_SELECTED_BORDER
    } else if node.amount_helper.missing_amount > 0 {
        palette::NODE_MISSING_BORDER
    } else if node.amount_helper.craft_amount > 0 {
        palette::NODE_CRAFT_BORDER
    } else {
        palette::NODE_OK_BORDER
    };
    let fill = if node.amount_helper.missing_amount > 0 {
        palette::NODE_MISSING_FILL
    } else {
        palette::NODE_OK_FILL
    };
    draw_panel(draw, [x - 3.0 * s, y - 3.0 * s, slot_size, slot_size], fill, border);

    // Render live Horizon item icon or fluid swatch when known; fall back to clean-room badge.
    let drew_icon = match node.stack.what.kind {
        StackKind::Fluid => {
            draw.fluid(&node.stack.what.id, [x, y], 16.0 * s);
            true
        }
        StackKind::Item => Identifier::parse(&node.stack.what.id)
            .ok()
            .and_then(|ident| host.item_key(&ident))
            .is_some_and(|key| draw.item(key, [x, y], 16.0 * s)),
    };
    if !drew_icon {
        let badge = node.stack.what.badge();
        draw.text_scaled(&badge, [x + 2.0 * s, y + 3.0 * s], palette::NODE_BADGE, false, (0.65 * s).max(0.25));
    }

    let amt = get_draw_amount(&node.stack.what, node.amount);
    let amt_scale = (0.45 * s).max(0.2);
    let aw = draw.text_width(&amt) * amt_scale;
    draw.text_scaled(
        &amt,
        [x + 17.5 * s - aw, y + 17.5 * s - 9.0 * amt_scale],
        palette::LINE,
        false,
        amt_scale,
    );

    if node.sub_nodes.is_empty() {
        return;
    }

    let mut min_child_x = node.point.x;
    let mut max_child_x = node.point.x;
    for &child_id in &node.sub_nodes {
        let child = &mgr.nodes[child_id];
        let cx = ox + ((child.point.x * vp.spacing_x + vp.output_x) as f32 * s);
        let cy = oy + ((child.point.y * vp.spacing_y + vp.output_y) as f32 * s);
        let bus_y = y + sl + half_gap;
        let top = bus_y.min(cy + sl);
        let bot = bus_y.max(cy + sl);
        draw.fill([cx + sl, top, 1.0, (bot - top).max(1.0)], palette::LINE);
        if child.point.x < min_child_x {
            min_child_x = child.point.x;
        }
        if child.point.x > max_child_x {
            max_child_x = child.point.x;
        }
        draw_node_recursive(host, draw, mgr, child_id, ox, oy, vp);
    }

    let start_x = ox + ((min_child_x * vp.spacing_x + vp.output_x) as f32 * s);
    let end_x = ox + ((max_child_x * vp.spacing_x + vp.output_x) as f32 * s);
    let h_left = start_x + sl;
    let h_right = end_x + sl;
    draw.fill([h_left, y + sl + half_gap, (h_right - h_left).max(1.0), 1.0], palette::LINE);
}

fn draw_settings_screen(draw: &mut dyn DrawContext, mouse: [f32; 2], cfg: Config) {
    let (ox, oy) = centered_origin(draw.size(), layout::SETTING_W, layout::SETTING_H);
    draw_panel(
        draw,
        [ox, oy, layout::SETTING_W, layout::SETTING_H],
        palette::PANEL_BG,
        palette::PANEL_BORDER,
    );
    draw.text("Setting", [ox + 8.0, oy + 7.0], palette::TITLE_TEXT, true);

    let back_rect = [ox + layout::SETTING_W - 24.0, oy + 4.0, 18.0, 16.0];
    let back_bg = if inside(mouse[0], mouse[1], back_rect) {
        palette::BTN_HOVER
    } else {
        palette::BTN_BG
    };
    draw_panel(draw, back_rect, back_bg, palette::PANEL_BORDER);
    draw.text("<", [back_rect[0] + 6.0, back_rect[1] + 4.0], palette::TITLE_TEXT, true);

    let rows = [
        (25.0, "Compact tree layout", cfg.use_compact_tree),
        (50.0, "Screenshot show count", cfg.screenshot_show_count),
        (75.0, "Missing only by default", cfg.show_missing_only_by_default),
    ];
    for (y, label, checked) in rows {
        let rx = ox + 10.0;
        let ry = oy + y;
        let hover = inside(mouse[0], mouse[1], [rx, ry, 180.0, 18.0]);
        if hover {
            draw.fill([rx, ry, 180.0, 18.0], 0x22FF_FFFF);
        }
        draw_panel(draw, [rx + 2.0, ry + 3.0, 12.0, 12.0], palette::CANVAS_BG, palette::PANEL_BORDER);
        if checked {
            draw.fill([rx + 4.0, ry + 5.0, 8.0, 8.0], palette::BTN_ACTIVE);
        }
        draw.text(label, [rx + 20.0, ry + 5.0], palette::TITLE_TEXT, false);
    }
}

fn draw_tooltip(draw: &mut dyn DrawContext, mouse: [f32; 2], lines: &[String]) {
    let pad = 4.0;
    let line_h = 10.0;
    let w = lines.iter().map(|l| draw.text_width(l)).fold(0.0_f32, f32::max) + pad * 2.0;
    let h = lines.len() as f32 * line_h + pad * 2.0;
    let size = draw.size();
    let x = (mouse[0] + 10.0).min((size[0] - w - 2.0).max(2.0));
    let y = (mouse[1] - 6.0).min((size[1] - h - 2.0).max(2.0));
    draw_panel(draw, [x, y, w, h], palette::TOOLTIP_BG, palette::TOOLTIP_BORDER);
    for (i, line) in lines.iter().enumerate() {
        draw.text(line, [x + pad, y + pad + i as f32 * line_h], palette::TITLE_TEXT, true);
    }
}
