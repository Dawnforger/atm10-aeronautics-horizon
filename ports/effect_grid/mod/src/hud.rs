//! HUD collection and drawing for Effect Grid.

use crate::config::{AmplifierStyle, DurationStyle, EffectGridConfig};
use crate::layout::{
    self, COLOR_DURATION, DurationTracker, EffectKind, EffectView, ICON_SIZE, Layout,
};
use mod_api::{ClientHost, DrawContext, EffectCategory, GuiVertex, LivingRef};
use std::collections::BTreeSet;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

const BACKGROUND_SPRITE: &str = "hud/effect_background";
const BACKGROUND_AMBIENT_SPRITE: &str = "hud/effect_background_ambient";

static TRACKER: Mutex<Option<DurationTracker>> = Mutex::new(None);

fn tracker() -> MutexGuard<'static, Option<DurationTracker>> {
    TRACKER.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn reset_tracking() {
    if let Some(t) = tracker().as_mut() {
        t.clear();
    }
}

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Reads the local player's active effects and updates duration baselines.
pub fn collect(host: &dyn ClientHost, cfg: &EffectGridConfig) -> Vec<EffectView> {
    let Some(player) = host.local_player() else {
        return Vec::new();
    };
    let Some(active_list) = LivingRef::new(player.entity()).effects(host) else {
        return Vec::new();
    };

    let mut guard = tracker();
    let tr = guard.get_or_insert_with(DurationTracker::new);
    let mut active_ids = BTreeSet::new();
    let mut views = Vec::with_capacity(active_list.len());

    for inst in active_list {
        let id = inst.id.id(host);
        active_ids.insert(id.clone());
        let max_duration = tr.max_for(&id, inst.duration);
        if !cfg.show_hidden_icons && !inst.show_icon {
            continue;
        }
        if !cfg.show_ambient && inst.ambient {
            continue;
        }
        let kind = match inst.id.category(host) {
            Some(EffectCategory::Beneficial) => EffectKind::Beneficial,
            Some(EffectCategory::Harmful) => EffectKind::Harmful,
            _ => EffectKind::Neutral,
        };
        views.push(EffectView {
            name: layout::pretty_effect_name(&id),
            id,
            kind,
            amplifier: inst.amplifier,
            duration: inst.duration,
            max_duration,
            infinite: inst.duration < 0,
            ambient: inst.ambient,
            show_icon: inst.show_icon,
        });
    }
    tr.retain_only(&active_ids);
    views
}

/// Draws the entire grid and returns the scaled screen-space bounds if anything was drawn.
pub fn render_grid(
    draw: &mut dyn DrawContext,
    effects: &[EffectView],
    cfg: &EffectGridConfig,
    millis: u64,
) -> Option<layout::Bounds> {
    let [sw, sh] = draw.size();
    let lay = layout::compute_layout(effects, cfg, sw, sh)?;
    let bounds = lay.bounds;

    let pushed = draw.push_translation();
    if pushed {
        let _ = draw.translate([bounds.x, bounds.y]);
    }
    let ox = if pushed { 0.0 } else { bounds.x };
    let oy = if pushed { 0.0 } else { bounds.y };
    let scale = cfg.scale;

    for cell in &lay.cells {
        let (cx, cy) = lay.cell_origin(cell, cfg);
        draw_cell(
            draw,
            &cell.effect,
            &lay,
            cfg,
            ox + cx as f32 * scale,
            oy + cy as f32 * scale,
            scale,
            millis,
        );
    }

    if pushed {
        let _ = draw.pop_translation();
    }
    Some(bounds)
}

#[allow(clippy::too_many_arguments)]
fn draw_cell(
    draw: &mut dyn DrawContext,
    effect: &EffectView,
    lay: &Layout,
    cfg: &EffectGridConfig,
    x: f32,
    y: f32,
    scale: f32,
    millis: u64,
) {
    let box_sz = lay.box_size as f32 * scale;
    let cell_w = lay.cell_width as f32 * scale;
    let icon_sz = ICON_SIZE as f32 * scale;
    let box_x = x + ((lay.cell_width - lay.box_size) / 2) as f32 * scale;
    let icon_x = box_x + ((lay.box_size - ICON_SIZE) / 2) as f32 * scale;
    let icon_y = y + ((lay.box_size - ICON_SIZE) / 2) as f32 * scale;
    let cat_color = effect.kind.color();

    if cfg.show_background {
        let bg = if effect.ambient {
            BACKGROUND_AMBIENT_SPRITE
        } else {
            BACKGROUND_SPRITE
        };
        if !draw.sprite(bg, [0.0, 0.0, 24.0, 24.0], [box_x, y, box_sz, box_sz], None) {
            draw.fill([box_x, y, box_sz, box_sz], 0xB020_2028);
            draw_outline(draw, box_x, y, box_sz, box_sz, 0xFF50_5060);
        }
    }

    let alpha = layout::icon_alpha(effect.duration, effect.infinite, cfg.warn_seconds, millis);
    let alpha_u8 = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
    let tint = (alpha_u8 << 24) | 0x00FF_FFFF;
    let sprite = effect.sprite_name();
    let drawn = draw.sprite(
        &sprite,
        [0.0, 0.0, 18.0, 18.0],
        [icon_x, icon_y, icon_sz, icon_sz],
        Some(tint),
    );
    if !drawn {
        // Clean colored badge fallback when a custom effect icon isn't in the HUD atlas.
        let fallback_rgb = cat_color & 0x00FF_FFFF;
        draw.fill(
            [icon_x + 2.0 * scale, icon_y + 2.0 * scale, icon_sz - 4.0 * scale, icon_sz - 4.0 * scale],
            (alpha_u8 << 24) | fallback_rgb,
        );
    }

    if cfg.duration_style.radial() && !effect.infinite {
        let rem = effect.remaining_fraction();
        let shade_a = (cfg.radial_opacity.clamp(0.0, 1.0) * 255.0).round() as u32;
        if shade_a > 0 {
            let shade_argb = shade_a << 24;
            let (from, to) = if cfg.radial_shade_remaining {
                (1.0 - rem, 1.0)
            } else {
                (0.0, 1.0 - rem)
            };
            let tris: Vec<[GuiVertex; 3]> =
                layout::radial_triangles(icon_x, icon_y, icon_sz, from, to)
                    .into_iter()
                    .map(|tri| {
                        [
                            GuiVertex {
                                pos: tri[0],
                                argb: shade_argb,
                            },
                            GuiVertex {
                                pos: tri[1],
                                argb: shade_argb,
                            },
                            GuiVertex {
                                pos: tri[2],
                                argb: shade_argb,
                            },
                        ]
                    })
                    .collect();
            if !tris.is_empty() {
                draw.triangles(&tris);
            }
        }
    }

    if cfg.category_border {
        draw_outline(draw, box_x, y, box_sz, box_sz, cat_color);
    }

    let numeral = if effect.amplifier > 0 {
        layout::roman(effect.amplifier + 1)
    } else {
        String::new()
    };

    if cfg.amplifier_style == AmplifierStyle::OnIcon && !numeral.is_empty() {
        let s = cfg.duration_text_scale * scale;
        let w = draw.text_width(&numeral) * s;
        draw.text_scaled(
            &numeral,
            [icon_x + icon_sz - w + scale, icon_y - scale],
            0xFFFF_FFFF,
            true,
            s,
        );
    }

    let duration_txt = layout::format_duration(effect.duration, effect.infinite, cfg.duration_format);
    if cfg.duration_style.text_on_icon() {
        let s = cfg.duration_text_scale * scale;
        let w = draw.text_width(&duration_txt) * s;
        let h = 8.0 * s;
        draw.text_scaled(
            &duration_txt,
            [icon_x + (icon_sz - w) * 0.5 + 0.5 * scale, icon_y + icon_sz - h],
            0xFFFF_FFFF,
            true,
            s,
        );
    }

    let mut text_y = y + box_sz;
    if cfg.show_names {
        let name = if cfg.amplifier_style == AmplifierStyle::InName && !numeral.is_empty() {
            format!("{} {numeral}", effect.name)
        } else {
            effect.name.clone()
        };
        let color = if cfg.color_code_names {
            cat_color
        } else {
            0xFFFF_FFFF
        };
        draw_centered_scaled(
            draw,
            &name,
            x,
            text_y + scale,
            cell_w,
            cfg.text_scale * scale,
            color,
        );
        text_y += lay.name_height as f32 * scale;
    }

    if cfg.duration_style == DurationStyle::TextBelow {
        draw_centered_scaled(
            draw,
            &duration_txt,
            x,
            text_y,
            cell_w,
            cfg.duration_text_scale * scale,
            COLOR_DURATION,
        );
    }
}

pub fn draw_outline(draw: &mut dyn DrawContext, x: f32, y: f32, w: f32, h: f32, argb: u32) {
    draw.fill([x, y, w, 1.0], argb);
    draw.fill([x, y + h - 1.0, w, 1.0], argb);
    draw.fill([x, y, 1.0, h], argb);
    draw.fill([x + w - 1.0, y, 1.0, h], argb);
}

fn draw_centered_scaled(
    draw: &mut dyn DrawContext,
    text: &str,
    cell_x: f32,
    y: f32,
    cell_w: f32,
    scale: f32,
    color: u32,
) {
    if scale <= 0.0 {
        return;
    }
    let max_w = cell_w / scale;
    let shown = truncate_to_width(draw, text, max_w);
    let w = draw.text_width(&shown) * scale;
    draw.text_scaled(&shown, [cell_x + (cell_w - w) * 0.5, y], color, true, scale);
}

fn truncate_to_width(draw: &dyn DrawContext, text: &str, max_w: f32) -> String {
    if draw.text_width(text) <= max_w {
        return text.to_owned();
    }
    let ellipsis = "…";
    let avail = (max_w - draw.text_width(ellipsis)).max(0.0);
    let mut out = String::new();
    for ch in text.chars() {
        out.push(ch);
        if draw.text_width(&out) > avail {
            out.pop();
            break;
        }
    }
    out.push_str(ellipsis);
    out
}
