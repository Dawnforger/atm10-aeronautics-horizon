//! Custom client screens for Effect Grid:
//! - `Config`: 4-tab settings UI (General, Layout, Icons & Text, Duration) with live preview.
//! - `Position`: Drag-to-reposition overlay with anchor snapping and arrow-key nudging.

use crate::config::EffectGridConfig;
use crate::hud;
use crate::layout;
use mod_api::{ClientHost, DrawContext, ScreenView};
use std::sync::{Mutex, MutexGuard, PoisonError};

const SHIFT_MOD: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    General,
    Layout,
    Text,
    Duration,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::General, Tab::Layout, Tab::Text, Tab::Duration];

    fn label(self) -> &'static str {
        match self {
            Tab::General => "General",
            Tab::Layout => "Layout",
            Tab::Text => "Icons & Text",
            Tab::Duration => "Duration",
        }
    }
}

#[derive(Clone, Debug)]
enum ActiveScreen {
    Config {
        tab: Tab,
        dragging_slider: Option<SliderId>,
    },
    Position {
        dragging: bool,
        grab: [f32; 2],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SliderId {
    Scale,
    Columns,
    CellWidth,
    SpacingX,
    SpacingY,
    TextScale,
    DurationTextScale,
    WarnSeconds,
    RadialOpacity,
}

struct HitRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl HitRect {
    fn contains(&self, p: [f32; 2]) -> bool {
        p[0] >= self.x && p[0] < self.x + self.w && p[1] >= self.y && p[1] < self.y + self.h
    }
}

enum Control {
    Button {
        rect: HitRect,
        label: String,
        action: Action,
    },
    Slider {
        rect: HitRect,
        id: SliderId,
        label: String,
        value_text: String,
        norm: f32,
    },
}

#[derive(Clone, Copy, Debug)]
enum Action {
    SwitchTab(Tab),
    ToggleEnabled,
    ToggleHideVanilla,
    ToggleShowAmbient,
    ToggleShowHidden,
    CycleAnchor,
    ToggleRtl,
    ToggleUpward,
    CycleGrouping,
    CycleSort,
    ToggleShowNames,
    ToggleColorNames,
    CycleAmplifier,
    ToggleBackground,
    ToggleCategoryBorder,
    CycleDurationStyle,
    CycleDurationFormat,
    ToggleShadeRemaining,
    OpenPosition,
    ResetAll,
    ResetPosition,
    DoneConfig,
    DonePosition,
}

static SCREEN: Mutex<Option<ActiveScreen>> = Mutex::new(None);

fn state() -> MutexGuard<'static, Option<ActiveScreen>> {
    SCREEN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn is_open() -> bool {
    state().is_some()
}

pub fn is_position_open() -> bool {
    matches!(*state(), Some(ActiveScreen::Position { .. }))
}

pub fn open_config(host: &mut dyn ClientHost, mod_id: &str) {
    if host.mod_screen() == Some(mod_id) || host.mod_screen_open(mod_id) {
        *state() = Some(ActiveScreen::Config {
            tab: Tab::General,
            dragging_slider: None,
        });
    }
}

pub fn open_position(host: &mut dyn ClientHost, mod_id: &str) {
    if host.mod_screen() == Some(mod_id) || host.mod_screen_open(mod_id) {
        *state() = Some(ActiveScreen::Position {
            dragging: false,
            grab: [0.0, 0.0],
        });
    }
}

pub fn on_closing() {
    *state() = None;
}

fn panel_origin(sw: f32, sh: f32) -> (f32, f32, f32, f32) {
    let pw = 340.0_f32.min(sw - 16.0);
    let ph = 200.0_f32.min(sh - 16.0);
    let px = ((sw - pw) * 0.5).round();
    let py = ((sh - ph) * 0.5).round();
    (px, py, pw, ph)
}

fn build_config_controls(tab: Tab, cfg: &EffectGridConfig, sw: f32, sh: f32) -> Vec<Control> {
    let (px, py, pw, ph) = panel_origin(sw, sh);
    let mut out = Vec::new();

    // 4 tabs across top
    let tab_w = (pw - 20.0 - 9.0) / 4.0;
    for (i, &t) in Tab::ALL.iter().enumerate() {
        out.push(Control::Button {
            rect: HitRect {
                x: px + 10.0 + i as f32 * (tab_w + 3.0),
                y: py + 24.0,
                w: tab_w,
                h: 18.0,
            },
            label: t.label().to_owned(),
            action: Action::SwitchTab(t),
        });
    }

    let col_w = (pw - 28.0) * 0.5;
    let x0 = px + 10.0;
    let x1 = x0 + col_w + 8.0;
    let y0 = py + 52.0;
    let row_h = 26.0;

    let btn = |x: f32, y: f32, label: String, action: Action| Control::Button {
        rect: HitRect {
            x,
            y,
            w: col_w,
            h: 20.0,
        },
        label,
        action,
    };
    let sld = |x: f32, y: f32, id: SliderId, label: &str, val: f32, min: f32, max: f32, text: String| {
        Control::Slider {
            rect: HitRect {
                x,
                y,
                w: col_w,
                h: 20.0,
            },
            id,
            label: label.to_owned(),
            value_text: text,
            norm: ((val - min) / (max - min)).clamp(0.0, 1.0),
        }
    };

    match tab {
        Tab::General => {
            out.push(btn(
                x0,
                y0,
                format!("Show Grid: {}", on_off(cfg.enabled)),
                Action::ToggleEnabled,
            ));
            out.push(btn(
                x1,
                y0,
                format!("Hide Vanilla: {}", on_off(cfg.hide_vanilla_hud)),
                Action::ToggleHideVanilla,
            ));
            out.push(btn(
                x0,
                y0 + row_h,
                format!("Beacon Effects: {}", on_off(cfg.show_ambient)),
                Action::ToggleShowAmbient,
            ));
            out.push(btn(
                x1,
                y0 + row_h,
                format!("Iconless: {}", on_off(cfg.show_hidden_icons)),
                Action::ToggleShowHidden,
            ));
        }
        Tab::Layout => {
            out.push(btn(
                x0,
                y0,
                format!("Anchor: {}", cfg.anchor.label()),
                Action::CycleAnchor,
            ));
            out.push(sld(
                x1,
                y0,
                SliderId::Scale,
                "Scale",
                cfg.scale,
                0.25,
                4.0,
                format!("{:.2}x", cfg.scale),
            ));
            out.push(sld(
                x0,
                y0 + row_h,
                SliderId::Columns,
                "Columns",
                cfg.columns as f32,
                1.0,
                20.0,
                cfg.columns.to_string(),
            ));
            out.push(sld(
                x1,
                y0 + row_h,
                SliderId::CellWidth,
                "Cell Width",
                cfg.cell_width as f32,
                18.0,
                120.0,
                format!("{}px", cfg.cell_width),
            ));
            out.push(sld(
                x0,
                y0 + row_h * 2.0,
                SliderId::SpacingX,
                "Col Gap",
                cfg.spacing_x as f32,
                0.0,
                20.0,
                format!("{}px", cfg.spacing_x),
            ));
            out.push(sld(
                x1,
                y0 + row_h * 2.0,
                SliderId::SpacingY,
                "Row Gap",
                cfg.spacing_y as f32,
                0.0,
                20.0,
                format!("{}px", cfg.spacing_y),
            ));
            out.push(btn(
                x0,
                y0 + row_h * 3.0,
                format!("Right-to-Left: {}", on_off(cfg.flow_right_to_left)),
                Action::ToggleRtl,
            ));
            out.push(btn(
                x1,
                y0 + row_h * 3.0,
                format!("Rows Upward: {}", on_off(cfg.rows_upward)),
                Action::ToggleUpward,
            ));
            out.push(btn(
                x0,
                y0 + row_h * 4.0,
                format!("Group: {}", cfg.grouping.label()),
                Action::CycleGrouping,
            ));
            out.push(btn(
                x1,
                y0 + row_h * 4.0,
                format!("Sort: {}", cfg.sort.label()),
                Action::CycleSort,
            ));
        }
        Tab::Text => {
            out.push(btn(
                x0,
                y0,
                format!("Names: {}", on_off(cfg.show_names)),
                Action::ToggleShowNames,
            ));
            out.push(sld(
                x1,
                y0,
                SliderId::TextScale,
                "Name Size",
                cfg.text_scale,
                0.3,
                2.0,
                format!("{:.2}x", cfg.text_scale),
            ));
            out.push(btn(
                x0,
                y0 + row_h,
                format!("Color Names: {}", on_off(cfg.color_code_names)),
                Action::ToggleColorNames,
            ));
            out.push(btn(
                x1,
                y0 + row_h,
                format!("Level: {}", cfg.amplifier_style.label()),
                Action::CycleAmplifier,
            ));
            out.push(btn(
                x0,
                y0 + row_h * 2.0,
                format!("Icon Frame: {}", on_off(cfg.show_background)),
                Action::ToggleBackground,
            ));
            out.push(btn(
                x1,
                y0 + row_h * 2.0,
                format!("Color Border: {}", on_off(cfg.category_border)),
                Action::ToggleCategoryBorder,
            ));
        }
        Tab::Duration => {
            out.push(btn(
                x0,
                y0,
                format!("Style: {}", cfg.duration_style.label()),
                Action::CycleDurationStyle,
            ));
            out.push(btn(
                x1,
                y0,
                format!("Format: {}", cfg.duration_format.label()),
                Action::CycleDurationFormat,
            ));
            out.push(sld(
                x0,
                y0 + row_h,
                SliderId::DurationTextScale,
                "Time Size",
                cfg.duration_text_scale,
                0.3,
                2.0,
                format!("{:.2}x", cfg.duration_text_scale),
            ));
            out.push(sld(
                x1,
                y0 + row_h,
                SliderId::WarnSeconds,
                "Blink Below",
                cfg.warn_seconds as f32,
                0.0,
                60.0,
                if cfg.warn_seconds <= 0 {
                    "OFF".to_owned()
                } else {
                    format!("{}s", cfg.warn_seconds)
                },
            ));
            out.push(sld(
                x0,
                y0 + row_h * 2.0,
                SliderId::RadialOpacity,
                "Sweep Dark",
                cfg.radial_opacity,
                0.0,
                1.0,
                format!("{}%", (cfg.radial_opacity * 100.0).round() as i32),
            ));
            out.push(btn(
                x1,
                y0 + row_h * 2.0,
                format!("Shade Rem.: {}", on_off(cfg.radial_shade_remaining)),
                Action::ToggleShadeRemaining,
            ));
        }
    }

    // Bottom footer buttons
    let bw = (pw - 28.0 - 8.0) / 3.0;
    let by = py + ph - 26.0;
    out.push(Control::Button {
        rect: HitRect {
            x: px + 10.0,
            y: by,
            w: bw,
            h: 20.0,
        },
        label: "Position...".to_owned(),
        action: Action::OpenPosition,
    });
    out.push(Control::Button {
        rect: HitRect {
            x: px + 14.0 + bw,
            y: by,
            w: bw,
            h: 20.0,
        },
        label: "Reset All".to_owned(),
        action: Action::ResetAll,
    });
    out.push(Control::Button {
        rect: HitRect {
            x: px + 18.0 + bw * 2.0,
            y: by,
            w: bw,
            h: 20.0,
        },
        label: "Done".to_owned(),
        action: Action::DoneConfig,
    });

    out
}

fn build_position_controls(sw: f32, sh: f32) -> Vec<Control> {
    let y = sh * 0.5 + 30.0;
    vec![
        Control::Button {
            rect: HitRect {
                x: sw * 0.5 - 102.0,
                y,
                w: 100.0,
                h: 20.0,
            },
            label: "Reset Position".to_owned(),
            action: Action::ResetPosition,
        },
        Control::Button {
            rect: HitRect {
                x: sw * 0.5 + 2.0,
                y,
                w: 100.0,
                h: 20.0,
            },
            label: "Done".to_owned(),
            action: Action::DonePosition,
        },
    ]
}

fn on_off(v: bool) -> &'static str {
    if v { "ON" } else { "OFF" }
}

fn apply_slider(cfg: &mut EffectGridConfig, id: SliderId, norm: f32) {
    let t = norm.clamp(0.0, 1.0);
    match id {
        SliderId::Scale => cfg.scale = ((0.25 + t * 3.75) * 20.0).round() / 20.0,
        SliderId::Columns => cfg.columns = (1.0 + t * 19.0).round() as i32,
        SliderId::CellWidth => cfg.cell_width = (18.0 + t * 102.0).round() as i32,
        SliderId::SpacingX => cfg.spacing_x = (t * 20.0).round() as i32,
        SliderId::SpacingY => cfg.spacing_y = (t * 20.0).round() as i32,
        SliderId::TextScale => cfg.text_scale = ((0.3 + t * 1.7) * 20.0).round() / 20.0,
        SliderId::DurationTextScale => {
            cfg.duration_text_scale = ((0.3 + t * 1.7) * 20.0).round() / 20.0
        }
        SliderId::WarnSeconds => cfg.warn_seconds = (t * 60.0).round() as i32,
        SliderId::RadialOpacity => cfg.radial_opacity = (t * 20.0).round() / 20.0,
    }
    cfg.sanitize();
}

pub fn render(host: &dyn ClientHost, draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    let [sw, sh] = draw.size();
    let cfg = crate::config_snapshot();
    let millis = hud::now_millis();
    let active = state().clone();

    match active {
        Some(ActiveScreen::Config { tab, .. }) => {
            // Subtle dim backdrop and live preview of the grid in world corner.
            draw.fill([0.0, 0.0, sw, sh], 0x7000_0000);
            let mut preview_effects = hud::collect(host, &cfg);
            if preview_effects.is_empty() {
                preview_effects = layout::sample_effects(millis);
            }
            let _ = hud::render_grid(draw, &preview_effects, &cfg, millis);

            let (px, py, pw, ph) = panel_origin(sw, sh);
            draw.fill([px, py, pw, ph], 0xE618_1A20);
            hud::draw_outline(draw, px, py, pw, ph, 0xFF5A_6275);
            let title = "Effect Grid Settings";
            let tw = draw.text_width(title);
            draw.text(title, [px + (pw - tw) * 0.5, py + 8.0], 0xFFFF_FFFF, true);

            let controls = build_config_controls(tab, &cfg, sw, sh);
            draw_controls(draw, &controls, screen.mouse, Some(tab));
        }
        Some(ActiveScreen::Position { dragging, .. }) => {
            let mut effects = hud::collect(host, &cfg);
            if effects.is_empty() {
                effects = layout::sample_effects(millis);
            }
            if let Some(bounds) = hud::render_grid(draw, &effects, &cfg, millis) {
                let outline = if dragging {
                    0xFFFF_FF55
                } else if bounds.contains(screen.mouse[0], screen.mouse[1]) {
                    0xFFFF_FFFF
                } else {
                    0x80FF_FFFF
                };
                hud::draw_outline(
                    draw,
                    bounds.x - 1.0,
                    bounds.y - 1.0,
                    bounds.width.ceil() + 2.0,
                    bounds.height.ceil() + 2.0,
                    outline,
                );
            }

            let cy = sh * 0.5 - 10.0;
            draw_centered(draw, "Drag the grid to move it", sw * 0.5, cy - 12.0, 0xFFFF_FFFF);
            draw_centered(
                draw,
                "Arrow keys nudge (Shift = 10px). Esc to finish.",
                sw * 0.5,
                cy,
                0xFFAA_AAAA,
            );
            draw_centered(
                draw,
                &format!(
                    "Anchor: {}  Offset: {}, {}",
                    cfg.anchor.label(),
                    cfg.offset_x,
                    cfg.offset_y
                ),
                sw * 0.5,
                cy + 12.0,
                0xFFAA_AAAA,
            );
            let controls = build_position_controls(sw, sh);
            draw_controls(draw, &controls, screen.mouse, None);
        }
        None => {}
    }
}

fn draw_controls(
    draw: &mut dyn DrawContext,
    controls: &[Control],
    mouse: [f32; 2],
    active_tab: Option<Tab>,
) {
    for c in controls {
        match c {
            Control::Button { rect, label, action } => {
                let hovered = rect.contains(mouse);
                let is_active = matches!((action, active_tab), (Action::SwitchTab(t), Some(a)) if *t == a);
                let bg = if is_active {
                    0xFF3E_5C8A
                } else if hovered {
                    0xFF4A_5060
                } else {
                    0xFF2D_313A
                };
                let border = if is_active {
                    0xFF8C_B4FF
                } else if hovered {
                    0xFFFF_FFFF
                } else {
                    0xFF5A_6275
                };
                draw.fill([rect.x, rect.y, rect.w, rect.h], bg);
                hud::draw_outline(draw, rect.x, rect.y, rect.w, rect.h, border);
                let tw = draw.text_width(label);
                draw.text(
                    label,
                    [rect.x + (rect.w - tw) * 0.5, rect.y + (rect.h - 8.0) * 0.5],
                    0xFFFF_FFFF,
                    true,
                );
            }
            Control::Slider {
                rect,
                label,
                value_text,
                norm,
                ..
            } => {
                let hovered = rect.contains(mouse);
                draw.fill([rect.x, rect.y, rect.w, rect.h], 0xFF1E_2229);
                draw.fill([rect.x + 1.0, rect.y + 1.0, (rect.w - 2.0) * norm.clamp(0.0, 1.0), rect.h - 2.0], 0xFF3A_628E);
                let border = if hovered { 0xFFFF_FFFF } else { 0xFF5A_6275 };
                hud::draw_outline(draw, rect.x, rect.y, rect.w, rect.h, border);
                let txt = format!("{label}: {value_text}");
                let tw = draw.text_width(&txt);
                draw.text(
                    &txt,
                    [rect.x + (rect.w - tw) * 0.5, rect.y + (rect.h - 8.0) * 0.5],
                    0xFFFF_FFFF,
                    true,
                );
            }
        }
    }
}

fn draw_centered(draw: &mut dyn DrawContext, text: &str, cx: f32, y: f32, argb: u32) {
    let w = draw.text_width(text);
    draw.text(text, [cx - w * 0.5, y], argb, true);
}

pub fn mouse_pressed(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32) -> bool {
    if button != 0 {
        return false;
    }
    let [sw, sh] = screen_size(screen);
    let mut cfg = crate::config_snapshot();
    let current = state().clone();
    match current {
        Some(ActiveScreen::Config { tab, .. }) => {
            let controls = build_config_controls(tab, &cfg, sw, sh);
            for c in controls {
                match c {
                    Control::Button { rect, action, .. } if rect.contains(screen.mouse) => {
                        apply_action(action, &mut cfg);
                        crate::set_config(host, cfg);
                        return true;
                    }
                    Control::Slider { rect, id, .. } if rect.contains(screen.mouse) => {
                        let norm = (screen.mouse[0] - rect.x) / rect.w;
                        apply_slider(&mut cfg, id, norm);
                        crate::set_config(host, cfg);
                        if let Some(ActiveScreen::Config { dragging_slider, .. }) =
                            state().as_mut()
                        {
                            *dragging_slider = Some(id);
                        }
                        return true;
                    }
                    _ => {}
                }
            }
            true
        }
        Some(ActiveScreen::Position { .. }) => {
            let controls = build_position_controls(sw, sh);
            for c in controls {
                if let Control::Button { rect, action, .. } = c
                    && rect.contains(screen.mouse)
                {
                    apply_action(action, &mut cfg);
                    crate::set_config(host, cfg);
                    return true;
                }
            }
            let mut effects = hud::collect(host, &cfg);
            if effects.is_empty() {
                effects = layout::sample_effects(hud::now_millis());
            }
            if let Some(lay) = layout::compute_layout(&effects, &cfg, sw, sh)
                && lay.bounds.contains(screen.mouse[0], screen.mouse[1])
                && let Some(ActiveScreen::Position { dragging, grab }) = state().as_mut()
            {
                *dragging = true;
                *grab = [screen.mouse[0] - lay.bounds.x, screen.mouse[1] - lay.bounds.y];
                return true;
            }
            true
        }
        None => false,
    }
}

pub fn mouse_dragged(host: &dyn ClientHost, screen: &ScreenView<'_>) -> bool {
    let [sw, sh] = screen_size(screen);
    let current = state().clone();
    match current {
        Some(ActiveScreen::Config {
            tab,
            dragging_slider: Some(id),
        }) => {
            let mut cfg = crate::config_snapshot();
            let controls = build_config_controls(tab, &cfg, sw, sh);
            for c in controls {
                if let Control::Slider { rect, id: cid, .. } = c
                    && cid == id
                {
                    let norm = (screen.mouse[0] - rect.x) / rect.w;
                    apply_slider(&mut cfg, id, norm);
                    crate::set_config(host, cfg);
                    break;
                }
            }
            true
        }
        Some(ActiveScreen::Position {
            dragging: true,
            grab,
        }) => {
            let mut cfg = crate::config_snapshot();
            let mut effects = hud::collect(host, &cfg);
            if effects.is_empty() {
                effects = layout::sample_effects(hud::now_millis());
            }
            if let Some(lay) = layout::compute_layout(&effects, &cfg, sw, sh) {
                let nx = screen.mouse[0] - grab[0];
                let ny = screen.mouse[1] - grab[1];
                let (anchor, ox, oy) =
                    layout::snap_anchor(nx, ny, lay.bounds.width, lay.bounds.height, sw, sh);
                cfg.anchor = anchor;
                cfg.offset_x = ox;
                cfg.offset_y = oy;
                crate::set_config(host, cfg);
            }
            true
        }
        Some(_) => true,
        None => false,
    }
}

pub fn mouse_released() -> bool {
    let mut guard = state();
    match guard.as_mut() {
        Some(ActiveScreen::Config {
            dragging_slider, ..
        }) => {
            *dragging_slider = None;
            true
        }
        Some(ActiveScreen::Position { dragging, .. }) => {
            *dragging = false;
            true
        }
        None => false,
    }
}

pub fn key_pressed(host: &dyn ClientHost, key: &str, modifiers: u32) -> bool {
    let current = state().clone();
    match current {
        Some(ActiveScreen::Position { .. }) => {
            let step = if modifiers & SHIFT_MOD != 0 { 10 } else { 1 };
            let mut cfg = crate::config_snapshot();
            match key {
                "key.keyboard.left" | "left" | "Left" | "ArrowLeft" => {
                    cfg.offset_x -= step;
                    crate::set_config(host, cfg);
                    true
                }
                "key.keyboard.right" | "right" | "Right" | "ArrowRight" => {
                    cfg.offset_x += step;
                    crate::set_config(host, cfg);
                    true
                }
                "key.keyboard.up" | "up" | "Up" | "ArrowUp" => {
                    cfg.offset_y -= step;
                    crate::set_config(host, cfg);
                    true
                }
                "key.keyboard.down" | "down" | "Down" | "ArrowDown" => {
                    cfg.offset_y += step;
                    crate::set_config(host, cfg);
                    true
                }
                "key.keyboard.escape" | "escape" | "Escape" => {
                    *state() = Some(ActiveScreen::Config {
                        tab: Tab::General,
                        dragging_slider: None,
                    });
                    true
                }
                _ => false,
            }
        }
        Some(ActiveScreen::Config { .. }) => {
            if matches!(key, "key.keyboard.escape" | "escape" | "Escape") {
                crate::request_close_screen();
                true
            } else {
                false
            }
        }
        None => false,
    }
}

fn apply_action(action: Action, cfg: &mut EffectGridConfig) {
    match action {
        Action::SwitchTab(t) => {
            *state() = Some(ActiveScreen::Config {
                tab: t,
                dragging_slider: None,
            });
        }
        Action::ToggleEnabled => cfg.enabled = !cfg.enabled,
        Action::ToggleHideVanilla => cfg.hide_vanilla_hud = !cfg.hide_vanilla_hud,
        Action::ToggleShowAmbient => cfg.show_ambient = !cfg.show_ambient,
        Action::ToggleShowHidden => cfg.show_hidden_icons = !cfg.show_hidden_icons,
        Action::CycleAnchor => cfg.anchor = cfg.anchor.next(),
        Action::ToggleRtl => cfg.flow_right_to_left = !cfg.flow_right_to_left,
        Action::ToggleUpward => cfg.rows_upward = !cfg.rows_upward,
        Action::CycleGrouping => cfg.grouping = cfg.grouping.next(),
        Action::CycleSort => cfg.sort = cfg.sort.next(),
        Action::ToggleShowNames => cfg.show_names = !cfg.show_names,
        Action::ToggleColorNames => cfg.color_code_names = !cfg.color_code_names,
        Action::CycleAmplifier => cfg.amplifier_style = cfg.amplifier_style.next(),
        Action::ToggleBackground => cfg.show_background = !cfg.show_background,
        Action::ToggleCategoryBorder => cfg.category_border = !cfg.category_border,
        Action::CycleDurationStyle => cfg.duration_style = cfg.duration_style.next(),
        Action::CycleDurationFormat => cfg.duration_format = cfg.duration_format.next(),
        Action::ToggleShadeRemaining => cfg.radial_shade_remaining = !cfg.radial_shade_remaining,
        Action::OpenPosition => {
            *state() = Some(ActiveScreen::Position {
                dragging: false,
                grab: [0.0, 0.0],
            });
        }
        Action::ResetAll => *cfg = EffectGridConfig::default(),
        Action::ResetPosition => {
            let def = EffectGridConfig::default();
            cfg.anchor = def.anchor;
            cfg.offset_x = def.offset_x;
            cfg.offset_y = def.offset_y;
        }
        Action::DoneConfig => crate::request_close_screen(),
        Action::DonePosition => {
            *state() = Some(ActiveScreen::Config {
                tab: Tab::General,
                dragging_slider: None,
            });
        }
    }
}

fn screen_size(screen: &ScreenView<'_>) -> [f32; 2] {
    [screen.rect[2].max(320.0), screen.rect[3].max(200.0)]
}
