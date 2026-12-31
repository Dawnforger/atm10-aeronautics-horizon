//! Pure-Rust layout, sorting, duration tracking, formatting, and radial wipe geometry
//! for Effect Grid. Shared directly between the Horizon mod and `tests/logic`.

use crate::config::{DurationFormat, DurationStyle, EffectGridConfig, Grouping, SortMode};
use std::collections::{BTreeMap, BTreeSet};

pub const ICON_SIZE: i32 = 18;
pub const COLOR_BENEFICIAL: u32 = 0xFF55_FF55;
pub const COLOR_HARMFUL: u32 = 0xFFFF_5555;
pub const COLOR_NEUTRAL: u32 = 0xFF7F_B2FF;
pub const COLOR_DURATION: u32 = 0xFFE0_E0E0;

/// Mob effect classification matching vanilla `MobEffectCategory`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    Beneficial,
    Harmful,
    Neutral,
}

impl EffectKind {
    pub fn color(self) -> u32 {
        match self {
            EffectKind::Beneficial => COLOR_BENEFICIAL,
            EffectKind::Harmful => COLOR_HARMFUL,
            EffectKind::Neutral => COLOR_NEUTRAL,
        }
    }
}

/// Snapshot of one active (or sample preview) mob effect.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectView {
    pub id: String,
    pub name: String,
    pub kind: EffectKind,
    pub amplifier: i32,
    pub duration: i32,
    pub max_duration: i32,
    pub infinite: bool,
    pub ambient: bool,
    pub show_icon: bool,
}

impl EffectView {
    /// Fraction of the initial observed duration still remaining (`0.0..=1.0`).
    /// Infinite effects always report `1.0`.
    pub fn remaining_fraction(&self) -> f32 {
        if self.infinite || self.max_duration <= 0 {
            return 1.0;
        }
        (self.duration as f32 / self.max_duration as f32).clamp(0.0, 1.0)
    }

    pub fn sprite_name(&self) -> String {
        if let Some((ns, path)) = self.id.split_once(':') {
            if ns == "minecraft" {
                format!("minecraft:mob_effect/{path}")
            } else {
                format!("{ns}:mob_effect/{path}")
            }
        } else {
            format!("minecraft:mob_effect/{}", self.id)
        }
    }
}

/// Tracks the largest observed duration for each active effect so the radial sweep
/// can display remaining fraction (vanilla servers only send remaining ticks).
#[derive(Clone, Debug, Default)]
pub struct DurationTracker {
    max_by_effect: BTreeMap<String, i32>,
}

impl DurationTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records `duration` for `id`, resetting the baseline when an effect is re-applied
    /// with a longer duration than previously observed.
    pub fn max_for(&mut self, id: &str, duration: i32) -> i32 {
        if duration < 0 {
            self.max_by_effect.remove(id);
            return -1;
        }
        let entry = self.max_by_effect.entry(id.to_owned()).or_insert(duration);
        if duration > *entry {
            *entry = duration;
        }
        *entry
    }

    pub fn retain_only(&mut self, active: &BTreeSet<String>) {
        self.max_by_effect.retain(|k, _| active.contains(k));
    }

    pub fn clear(&mut self) {
        self.max_by_effect.clear();
    }

    pub fn len(&self) -> usize {
        self.max_by_effect.len()
    }

    pub fn is_empty(&self) -> bool {
        self.max_by_effect.is_empty()
    }
}

/// Screen-space rectangle occupied by the scaled grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Bounds {
    pub fn contains(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx < self.x + self.width && my >= self.y && my < self.y + self.height
    }
}

/// One placed cell inside the grid before flipping for RTL / upward rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub effect: EffectView,
    pub col: i32,
    pub row: i32,
}

/// Complete computed grid layout in unscaled grid pixels plus scaled screen bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub cells: Vec<Cell>,
    pub cols: i32,
    pub rows: i32,
    pub cell_width: i32,
    pub cell_height: i32,
    pub box_size: i32,
    pub name_height: i32,
    pub duration_height: i32,
    pub bounds: Bounds,
}

impl Layout {
    pub fn unscaled_width(&self, cfg: &EffectGridConfig) -> i32 {
        self.cols * self.cell_width + (self.cols - 1).max(0) * cfg.spacing_x
    }

    pub fn unscaled_height(&self, cfg: &EffectGridConfig) -> i32 {
        self.rows * self.cell_height + (self.rows - 1).max(0) * cfg.spacing_y
    }

    /// Computes unscaled `(x, y)` top-left position for `cell` honoring RTL / upward row toggles.
    pub fn cell_origin(&self, cell: &Cell, cfg: &EffectGridConfig) -> (i32, i32) {
        let col = if cfg.flow_right_to_left {
            self.cols - 1 - cell.col
        } else {
            cell.col
        };
        let row = if cfg.rows_upward {
            self.rows - 1 - cell.row
        } else {
            cell.row
        };
        (
            col * (self.cell_width + cfg.spacing_x),
            row * (self.cell_height + cfg.spacing_y),
        )
    }
}

pub fn line_height(scale: f32) -> i32 {
    (9.0 * scale).ceil() as i32 + 1
}

fn category_rank(kind: EffectKind, grouping: Grouping) -> i32 {
    match grouping {
        Grouping::Mixed => 0,
        Grouping::HarmfulFirst => match kind {
            EffectKind::Harmful => 0,
            EffectKind::Neutral => 1,
            EffectKind::Beneficial => 2,
        },
        Grouping::SeparateRows | Grouping::BeneficialFirst => match kind {
            EffectKind::Beneficial => 0,
            EffectKind::Neutral => 1,
            EffectKind::Harmful => 2,
        },
    }
}

fn sort_duration(v: &EffectView) -> i32 {
    if v.infinite { i32::MAX } else { v.duration }
}

/// Filters, sorts, groups, and places `effects` into screen space.
/// Returns `None` if `effects` is empty.
pub fn compute_layout(
    effects: &[EffectView],
    cfg: &EffectGridConfig,
    screen_w: f32,
    screen_h: f32,
) -> Option<Layout> {
    if effects.is_empty() {
        return None;
    }

    let mut sorted: Vec<EffectView> = effects.to_vec();
    sorted.sort_by(|a, b| {
        let rank_cmp = category_rank(a.kind, cfg.grouping).cmp(&category_rank(b.kind, cfg.grouping));
        if rank_cmp != std::cmp::Ordering::Equal {
            return rank_cmp;
        }
        match cfg.sort {
            SortMode::DurationDesc => sort_duration(b).cmp(&sort_duration(a)),
            SortMode::DurationAsc => sort_duration(a).cmp(&sort_duration(b)),
            SortMode::Name => a
                .name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase()),
            SortMode::None => std::cmp::Ordering::Equal,
        }
    });

    let mut cells = Vec::with_capacity(sorted.len());
    let mut col = 0i32;
    let mut row = 0i32;
    let mut max_col = 0i32;
    let mut last_rank = i32::MIN;
    let columns = cfg.columns.max(1);

    for view in sorted {
        let rank = category_rank(view.kind, cfg.grouping);
        let group_break = cfg.grouping == Grouping::SeparateRows && rank != last_rank && col > 0;
        if col >= columns || group_break {
            col = 0;
            row += 1;
        }
        cells.push(Cell {
            effect: view,
            col,
            row,
        });
        if col > max_col {
            max_col = col;
        }
        last_rank = rank;
        col += 1;
    }

    let box_size = if cfg.show_background { 24 } else { ICON_SIZE };
    let name_height = if cfg.show_names {
        line_height(cfg.text_scale)
    } else {
        0
    };
    let duration_height = if cfg.duration_style == DurationStyle::TextBelow {
        line_height(cfg.duration_text_scale)
    } else {
        0
    };
    let has_text_below = name_height > 0 || duration_height > 0;
    let cell_width = if has_text_below {
        box_size.max(cfg.cell_width)
    } else {
        box_size
    };
    let cell_height = box_size + name_height + duration_height;
    let cols = max_col + 1;
    let rows = row + 1;

    let unscaled_w = cols * cell_width + (cols - 1).max(0) * cfg.spacing_x;
    let unscaled_h = rows * cell_height + (rows - 1).max(0) * cfg.spacing_y;
    let w = unscaled_w as f32 * cfg.scale;
    let h = unscaled_h as f32 * cfg.scale;
    let mut x = cfg.anchor.fx() * screen_w + cfg.offset_x as f32 - cfg.anchor.fx() * w;
    let mut y = cfg.anchor.fy() * screen_h + cfg.offset_y as f32 - cfg.anchor.fy() * h;
    x = x.clamp(0.0, (screen_w - w).max(0.0));
    y = y.clamp(0.0, (screen_h - h).max(0.0));

    Some(Layout {
        cells,
        cols,
        rows,
        cell_width,
        cell_height,
        box_size,
        name_height,
        duration_height,
        bounds: Bounds {
            x,
            y,
            width: w,
            height: h,
        },
    })
}

/// Computes the nearest anchor and signed pixel offsets when dragging the grid's top-left to `(x, y)`.
pub fn snap_anchor(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    screen_w: f32,
    screen_h: f32,
) -> (crate::config::Anchor, i32, i32) {
    let cx = x.clamp(0.0, (screen_w - w).max(0.0));
    let cy = y.clamp(0.0, (screen_h - h).max(0.0));
    let fx = if screen_w > 0.0 {
        (cx + w * 0.5) / screen_w
    } else {
        1.0
    };
    let fy = if screen_h > 0.0 {
        (cy + h * 0.5) / screen_h
    } else {
        0.0
    };
    let anchor = crate::config::Anchor::nearest(fx, fy);
    let offset_x = (cx + anchor.fx() * w - anchor.fx() * screen_w).round() as i32;
    let offset_y = (cy + anchor.fy() * h - anchor.fy() * screen_h).round() as i32;
    (anchor, offset_x, offset_y)
}

/// Formats remaining duration in Compact (`45s`, `3m`, `1h`) or Clock (`0:45`, `1:02:00`) style.
pub fn format_duration(duration_ticks: i32, infinite: bool, fmt: DurationFormat) -> String {
    if infinite || duration_ticks < 0 {
        return "∞".to_owned();
    }
    let seconds = (duration_ticks.saturating_add(19)) / 20;
    match fmt {
        DurationFormat::Compact => {
            if seconds < 60 {
                format!("{seconds}s")
            } else if seconds < 3600 {
                format!("{}m", seconds / 60)
            } else {
                format!("{}h", seconds / 3600)
            }
        }
        DurationFormat::Clock => {
            let h = seconds / 3600;
            let m = (seconds / 60) % 60;
            let s = seconds % 60;
            if h > 0 {
                format!("{h}:{m:02}:{s:02}")
            } else {
                format!("{m}:{s:02}")
            }
        }
    }
}

/// Converts a positive level (1..39) to Roman numerals, matching upstream `EffectGridRenderer.roman`.
pub fn roman(n: i32) -> String {
    if n <= 0 || n >= 40 {
        return n.to_string();
    }
    const TENS: [&str; 4] = ["", "X", "XX", "XXX"];
    const ONES: [&str; 10] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX"];
    format!("{}{}", TENS[(n / 10) as usize], ONES[(n % 10) as usize])
}

/// Computes the pulsing alpha for icons close to expiring.
pub fn icon_alpha(duration_ticks: i32, infinite: bool, warn_seconds: i32, millis: u64) -> f32 {
    if infinite || warn_seconds <= 0 || duration_ticks > warn_seconds * 20 {
        return 1.0;
    }
    let t = (millis as f32) / 1000.0;
    let urgency = (1.0 - duration_ticks as f32 / (warn_seconds as f32 * 20.0)).clamp(0.0, 1.0);
    let speed = 4.0 + urgency * 8.0;
    0.55 + 0.45 * (t * speed).cos()
}

/// Computes clockwise square-edge radial sweep triangles matching upstream `RadialShade.java`.
///
/// `from` and `to` are fractions of a full clockwise turn starting at 12 o'clock (`0.0` = top,
/// `0.25` = right, `0.5` = bottom, `0.75` = left, `1.0` = top).
pub fn radial_triangles(x: f32, y: f32, size: f32, from: f32, to: f32) -> Vec<[[f32; 2]; 3]> {
    let f = from.clamp(0.0, 1.0);
    let t = to.clamp(0.0, 1.0);
    if t - f <= 0.001 || size <= 0.0 {
        return Vec::new();
    }
    let half = size * 0.5;
    let cx = x + half;
    let cy = y + half;
    let start = -90.0 + 360.0 * f;
    let end = -90.0 + 360.0 * t;

    let mut ring = Vec::with_capacity(6);
    ring.push(edge_vertex(cx, cy, half, start));
    for corner in [-45.0_f32, 45.0, 135.0, 225.0] {
        if corner > start && corner < end {
            ring.push(edge_vertex(cx, cy, half, corner));
        }
    }
    ring.push(edge_vertex(cx, cy, half, end));

    let mut tris = Vec::with_capacity(ring.len().saturating_sub(1));
    for w in ring.windows(2) {
        tris.push([[cx, cy], w[0], w[1]]);
    }
    tris
}

fn edge_vertex(cx: f32, cy: f32, half: f32, degrees: f32) -> [f32; 2] {
    let rad = degrees.to_radians();
    let dx = rad.cos();
    let dy = rad.sin();
    let scale = half / dx.abs().max(dy.abs());
    [cx + dx * scale, cy + dy * scale]
}

/// Converts a namespaced effect ID (`minecraft:night_vision`) into a human-readable title.
pub fn pretty_effect_name(id: &str) -> String {
    let path = id.split_once(':').map_or(id, |(_, p)| p);
    match path {
        "speed" => "Speed".to_owned(),
        "slowness" => "Slowness".to_owned(),
        "haste" => "Haste".to_owned(),
        "mining_fatigue" => "Mining Fatigue".to_owned(),
        "strength" => "Strength".to_owned(),
        "instant_health" => "Instant Health".to_owned(),
        "instant_damage" => "Instant Damage".to_owned(),
        "jump_boost" => "Jump Boost".to_owned(),
        "nausea" => "Nausea".to_owned(),
        "regeneration" => "Regeneration".to_owned(),
        "resistance" => "Resistance".to_owned(),
        "fire_resistance" => "Fire Resistance".to_owned(),
        "water_breathing" => "Water Breathing".to_owned(),
        "invisibility" => "Invisibility".to_owned(),
        "blindness" => "Blindness".to_owned(),
        "night_vision" => "Night Vision".to_owned(),
        "hunger" => "Hunger".to_owned(),
        "weakness" => "Weakness".to_owned(),
        "poison" => "Poison".to_owned(),
        "wither" => "Wither".to_owned(),
        "health_boost" => "Health Boost".to_owned(),
        "absorption" => "Absorption".to_owned(),
        "saturation" => "Saturation".to_owned(),
        "glowing" => "Glowing".to_owned(),
        "levitation" => "Levitation".to_owned(),
        "luck" => "Luck".to_owned(),
        "unluck" => "Bad Luck".to_owned(),
        "slow_falling" => "Slow Falling".to_owned(),
        "conduit_power" => "Conduit Power".to_owned(),
        "dolphins_grace" => "Dolphin's Grace".to_owned(),
        "bad_omen" => "Bad Omen".to_owned(),
        "hero_of_the_village" => "Hero of the Village".to_owned(),
        "darkness" => "Darkness".to_owned(),
        _ => path
            .split('_')
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut cs = w.chars();
                match cs.next() {
                    Some(first) => format!("{}{}", first.to_ascii_uppercase(), cs.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// Animated sample effects shown in the Position/Config preview screens.
pub fn sample_effects(millis: u64) -> Vec<EffectView> {
    let ticks = (millis / 50) as i32;
    let fake = |id: &str, name: &str, kind: EffectKind, amp: i32, max: i32| EffectView {
        id: id.to_owned(),
        name: name.to_owned(),
        kind,
        amplifier: amp,
        duration: max - (ticks % max),
        max_duration: max,
        infinite: false,
        ambient: false,
        show_icon: true,
    };
    vec![
        fake("minecraft:speed", "Speed", EffectKind::Beneficial, 1, 1200),
        fake(
            "minecraft:strength",
            "Strength",
            EffectKind::Beneficial,
            0,
            900,
        ),
        fake(
            "minecraft:regeneration",
            "Regeneration",
            EffectKind::Beneficial,
            1,
            400,
        ),
        EffectView {
            id: "minecraft:night_vision".to_owned(),
            name: "Night Vision".to_owned(),
            kind: EffectKind::Beneficial,
            amplifier: 0,
            duration: -1,
            max_duration: -1,
            infinite: true,
            ambient: false,
            show_icon: true,
        },
        fake(
            "minecraft:fire_resistance",
            "Fire Resistance",
            EffectKind::Beneficial,
            0,
            3600,
        ),
        fake(
            "minecraft:poison",
            "Poison",
            EffectKind::Harmful,
            0,
            500,
        ),
        fake(
            "minecraft:slowness",
            "Slowness",
            EffectKind::Harmful,
            1,
            260,
        ),
        fake(
            "minecraft:weakness",
            "Weakness",
            EffectKind::Harmful,
            0,
            1800,
        ),
        fake(
            "minecraft:glowing",
            "Glowing",
            EffectKind::Neutral,
            0,
            700,
        ),
    ]
}
