//! Pure domain rules for Colorful Hearts (zero Horizon types; unit-tested in tests/logic).
//!
//! Clean-room Rust port matching `terrails.colorfulhearts` (MIT, version 10.5.9):
//! - Exact default color palettes (`Configuration.Health` & `Configuration.Absorption`)
//! - Exact single-row heart tier wrapping (`HeartUtils.calculateHearts`)
//! - Exact health/blink/jitter/regeneration timing (`HeartRenderer.renderPlayerHearts` + vanilla HUD)
//! - Exact Photoshop Overlay + Screen color blending (`ImageUtils`)
//! - Zero-dependency TOML config parser & serializer (`config/colorfulhearts.toml`)
//! - Pure-Rust command parser for `/colorfulhearts`

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "colorfulhearts";

/// Config file path relative to the game's `config/` directory.
pub const CONFIG_FILE: &str = "colorfulhearts.toml";

/// Default 10 extra health colors (every 10 hearts after the default red row).
pub const DEFAULT_HEALTH_COLORS: [u32; 10] = [
    0xF06E14, 0xF5DC23, 0x2DB928, 0x1EAFBE, 0x7346E1,
    0xFA7DEB, 0xEB375A, 0xFF8278, 0xAAFFFA, 0xEBEBFF,
];

/// Default single health color while poisoned (matches vanilla poisoned heart).
pub const DEFAULT_HEALTH_POISONED_COLOR: u32 = 0x739B00;
/// Default single health color while withered (matches vanilla withered heart).
pub const DEFAULT_HEALTH_WITHERED_COLOR: u32 = 0x0F0F0F;
/// Default single health color while frozen (matches vanilla frozen heart).
pub const DEFAULT_HEALTH_FROZEN_COLOR: u32 = 0x3E70E6;

/// Default 10 extra absorption colors (every 10 hearts after the default gold row).
pub const DEFAULT_ABSORPTION_COLORS: [u32; 10] = [
    0xE1FA9B, 0xA0FFAF, 0xAAFFFA, 0xAACDFF, 0xD7B4FF,
    0xFAA5FF, 0xFFB4B4, 0xFFAA7D, 0xD7F0FF, 0xEBFFFA,
];

/// Default alternating absorption colors while poisoned.
pub const DEFAULT_ABSORPTION_POISONED_COLORS: [u32; 2] = [0xBFF230, 0x7AA15A];
/// Default alternating absorption colors while withered.
pub const DEFAULT_ABSORPTION_WITHERED_COLORS: [u32; 2] = [0x787061, 0x73625C];
/// Default alternating absorption colors while frozen.
pub const DEFAULT_ABSORPTION_FROZEN_COLORS: [u32; 2] = [0x90D136, 0x36D183];

/// Validate a mod or resource identifier segment.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Heart status effect matching Minecraft's `Gui.HeartType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeartEffect {
    Normal,
    Poisoned,
    Withered,
    Frozen,
}

impl HeartEffect {
    pub fn as_str(self) -> &'static str {
        match self {
            HeartEffect::Normal => "normal",
            HeartEffect::Poisoned => "poisoned",
            HeartEffect::Withered => "withered",
            HeartEffect::Frozen => "frozen",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "normal" => Some(HeartEffect::Normal),
            "poisoned" | "poison" => Some(HeartEffect::Poisoned),
            "withered" | "wither" => Some(HeartEffect::Withered),
            "frozen" | "freeze" => Some(HeartEffect::Frozen),
            _ => None,
        }
    }
}

/// Parse a `#RRGGBB` or `RRGGBB` hex color string into `0xRRGGBB`.
pub fn parse_hex_color(s: &str) -> Option<u32> {
    let hex = s.trim().strip_prefix('#').unwrap_or(s.trim());
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

/// Format an `0xRRGGBB` color as `#RRGGBB` uppercase.
pub fn format_hex_color(rgb: u32) -> String {
    format!("#{:06X}", rgb & 0x00FF_FFFF)
}

/// Upstream `ImageUtils.getColorOverlayOperator` for a single pixel.
pub fn overlay_blend_pixel(rgba: [u8; 4], rgb: u32) -> [u8; 4] {
    let a = rgba[3] as i32;
    if a == 0 {
        return rgba;
    }
    let kr = ((rgb >> 16) & 0xFF) as i32;
    let kg = ((rgb >> 8) & 0xFF) as i32;
    let kb = (rgb & 0xFF) as i32;

    let ov = |c: i32, k: i32| -> u8 {
        let v = if c < 128 {
            2 * ((c * k) / 255)
        } else {
            255 - (2 * (255 - c) * (a - k)) / 255
        };
        v.clamp(0, 255) as u8
    };

    [
        ov(rgba[0] as i32, kr),
        ov(rgba[1] as i32, kg),
        ov(rgba[2] as i32, kb),
        rgba[3],
    ]
}

/// Upstream `ImageUtils.blendScreen` for a single pixel.
pub fn screen_blend_pixel(base: [u8; 4], top: [u8; 4]) -> [u8; 4] {
    if base[3] == 0 {
        return top;
    }
    if top[3] == 0 {
        return base;
    }
    let ch = |b: u8, t: u8| -> u8 {
        let v = 255 - ((255 - b as i32) * (255 - t as i32)) / 255;
        v.clamp(0, 255) as u8
    };
    [
        ch(base[0], top[0]),
        ch(base[1], top[1]),
        ch(base[2], top[2]),
        base[3].max(top[3]),
    ]
}

/// Complete configuration matching upstream `terrails.colorfulhearts.config.Configuration`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorfulConfig {
    pub enabled: bool,
    pub health_vanilla_hearts: bool,
    pub health_colors: Vec<u32>,
    pub health_poisoned_colors: Vec<u32>,
    pub health_withered_colors: Vec<u32>,
    pub health_frozen_colors: Vec<u32>,
    pub absorption_vanilla_hearts: bool,
    pub absorption_colors: Vec<u32>,
    pub absorption_poisoned_colors: Vec<u32>,
    pub absorption_withered_colors: Vec<u32>,
    pub absorption_frozen_colors: Vec<u32>,
}

impl Default for ColorfulConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            health_vanilla_hearts: true,
            health_colors: DEFAULT_HEALTH_COLORS.to_vec(),
            health_poisoned_colors: vec![DEFAULT_HEALTH_POISONED_COLOR],
            health_withered_colors: vec![DEFAULT_HEALTH_WITHERED_COLOR],
            health_frozen_colors: vec![DEFAULT_HEALTH_FROZEN_COLOR],
            absorption_vanilla_hearts: true,
            absorption_colors: DEFAULT_ABSORPTION_COLORS.to_vec(),
            absorption_poisoned_colors: DEFAULT_ABSORPTION_POISONED_COLORS.to_vec(),
            absorption_withered_colors: DEFAULT_ABSORPTION_WITHERED_COLORS.to_vec(),
            absorption_frozen_colors: DEFAULT_ABSORPTION_FROZEN_COLORS.to_vec(),
        }
    }
}

impl ColorfulConfig {
    /// Parse `config/colorfulhearts.toml`, falling back to defaults for missing/invalid keys.
    pub fn parse_toml(input: &str) -> Self {
        let mut cfg = Self::default();
        let mut section = "";
        let mut active_key: Option<String> = None;
        let mut array_buf = String::new();

        for raw_line in input.lines() {
            let line = strip_toml_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if let Some(key) = active_key.take() {
                array_buf.push(' ');
                array_buf.push_str(line);
                if array_buf.contains(']') {
                    cfg.apply_kv(section, &key, &array_buf);
                    array_buf.clear();
                } else {
                    active_key = Some(key);
                }
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            if val.starts_with('[') && !val.contains(']') {
                active_key = Some(key.to_owned());
                array_buf.clear();
                array_buf.push_str(val);
            } else {
                cfg.apply_kv(section, key, val);
            }
        }
        cfg
    }

    fn apply_kv(&mut self, section: &str, key: &str, val: &str) {
        let full_key = if section.is_empty() {
            key.to_owned()
        } else {
            format!("{section}.{key}")
        };
        match full_key.as_str() {
            "enabled" => {
                if let Some(b) = parse_toml_bool(val) {
                    self.enabled = b;
                }
            }
            "health.vanillaHearts" | "health.vanilla_hearts" => {
                if let Some(b) = parse_toml_bool(val) {
                    self.health_vanilla_hearts = b;
                }
            }
            "absorption.vanillaHearts" | "absorption.vanilla_hearts" => {
                if let Some(b) = parse_toml_bool(val) {
                    self.absorption_vanilla_hearts = b;
                }
            }
            "health.colors" => assign_nonempty(&mut self.health_colors, parse_hex_array(val)),
            "health.poisonedColors" | "health.poisoned_colors" => {
                assign_nonempty(&mut self.health_poisoned_colors, parse_hex_array(val))
            }
            "health.witheredColors" | "health.withered_colors" => {
                assign_nonempty(&mut self.health_withered_colors, parse_hex_array(val))
            }
            "health.frozenColors" | "health.frozen_colors" => {
                assign_nonempty(&mut self.health_frozen_colors, parse_hex_array(val))
            }
            "absorption.colors" => {
                assign_nonempty(&mut self.absorption_colors, parse_hex_array(val))
            }
            "absorption.poisonedColors" | "absorption.poisoned_colors" => {
                assign_nonempty(&mut self.absorption_poisoned_colors, parse_hex_array(val))
            }
            "absorption.witheredColors" | "absorption.withered_colors" => {
                assign_nonempty(&mut self.absorption_withered_colors, parse_hex_array(val))
            }
            "absorption.frozenColors" | "absorption.frozen_colors" => {
                assign_nonempty(&mut self.absorption_frozen_colors, parse_hex_array(val))
            }
            _ => {}
        }
    }

    /// Serialize to upstream-compatible TOML format.
    pub fn to_toml(&self) -> String {
        let mut out = String::new();
        out.push_str("# Colorful Hearts configuration (Horizon port)\n");
        out.push_str(&format!("enabled = {}\n\n", self.enabled));
        out.push_str("[health]\n");
        out.push_str("# Render vanilla red hearts for the first 10 hearts\n");
        out.push_str(&format!("vanillaHearts = {}\n", self.health_vanilla_hearts));
        out.push_str("# Colors for every 10 hearts (hex '#RRGGBB')\n");
        out.push_str(&format!("colors = {}\n", format_hex_array(&self.health_colors)));
        out.push_str(&format!(
            "poisonedColors = {}\n",
            format_hex_array(&self.health_poisoned_colors)
        ));
        out.push_str(&format!(
            "witheredColors = {}\n",
            format_hex_array(&self.health_withered_colors)
        ));
        out.push_str(&format!(
            "frozenColors = {}\n\n",
            format_hex_array(&self.health_frozen_colors)
        ));
        out.push_str("[absorption]\n");
        out.push_str("# Render vanilla golden hearts for the first absorption row\n");
        out.push_str(&format!(
            "vanillaHearts = {}\n",
            self.absorption_vanilla_hearts
        ));
        out.push_str(&format!(
            "colors = {}\n",
            format_hex_array(&self.absorption_colors)
        ));
        out.push_str(&format!(
            "poisonedColors = {}\n",
            format_hex_array(&self.absorption_poisoned_colors)
        ));
        out.push_str(&format!(
            "witheredColors = {}\n",
            format_hex_array(&self.absorption_withered_colors)
        ));
        out.push_str(&format!(
            "frozenColors = {}\n",
            format_hex_array(&self.absorption_frozen_colors)
        ));
        out
    }

    /// Resolve the active health heart drawing palette for a status effect.
    pub fn health_drawings(&self, effect: HeartEffect) -> Vec<HeartPaint> {
        match effect {
            HeartEffect::Normal => {
                let mut list = Vec::with_capacity(self.health_colors.len() + 1);
                if self.health_vanilla_hearts {
                    list.push(HeartPaint::Vanilla {
                        effect: HeartEffect::Normal,
                        absorbing: false,
                    });
                }
                for &rgb in &self.health_colors {
                    list.push(paint_for_health_color(HeartEffect::Normal, rgb));
                }
                if list.is_empty() {
                    list.push(HeartPaint::Vanilla {
                        effect: HeartEffect::Normal,
                        absorbing: false,
                    });
                }
                list
            }
            HeartEffect::Poisoned => effect_health_drawings(
                HeartEffect::Poisoned,
                &self.health_poisoned_colors,
                DEFAULT_HEALTH_POISONED_COLOR,
            ),
            HeartEffect::Withered => effect_health_drawings(
                HeartEffect::Withered,
                &self.health_withered_colors,
                DEFAULT_HEALTH_WITHERED_COLOR,
            ),
            HeartEffect::Frozen => effect_health_drawings(
                HeartEffect::Frozen,
                &self.health_frozen_colors,
                DEFAULT_HEALTH_FROZEN_COLOR,
            ),
        }
    }

    /// Resolve the active absorption heart drawing palette for a status effect.
    pub fn absorption_drawings(&self, effect: HeartEffect) -> Vec<HeartPaint> {
        match effect {
            HeartEffect::Normal => {
                let mut list = Vec::with_capacity(self.absorption_colors.len() + 1);
                if self.absorption_vanilla_hearts {
                    list.push(HeartPaint::Vanilla {
                        effect: HeartEffect::Normal,
                        absorbing: true,
                    });
                }
                for &rgb in &self.absorption_colors {
                    list.push(paint_for_absorption_color(HeartEffect::Normal, rgb));
                }
                if list.is_empty() {
                    list.push(HeartPaint::Vanilla {
                        effect: HeartEffect::Normal,
                        absorbing: true,
                    });
                }
                list
            }
            HeartEffect::Poisoned => effect_absorption_drawings(
                HeartEffect::Poisoned,
                &self.absorption_poisoned_colors,
                &DEFAULT_ABSORPTION_POISONED_COLORS,
            ),
            HeartEffect::Withered => effect_absorption_drawings(
                HeartEffect::Withered,
                &self.absorption_withered_colors,
                &DEFAULT_ABSORPTION_WITHERED_COLORS,
            ),
            HeartEffect::Frozen => effect_absorption_drawings(
                HeartEffect::Frozen,
                &self.absorption_frozen_colors,
                &DEFAULT_ABSORPTION_FROZEN_COLORS,
            ),
        }
    }

    /// Set one color slot by 1-based index (or 0-based internally via `index - 1`).
    pub fn set_color(&mut self, absorption: bool, effect: HeartEffect, index: usize, rgb: u32) -> bool {
        let rgb = rgb & 0x00FF_FFFF;
        let list = match (absorption, effect) {
            (false, HeartEffect::Normal) => &mut self.health_colors,
            (false, HeartEffect::Poisoned) => &mut self.health_poisoned_colors,
            (false, HeartEffect::Withered) => &mut self.health_withered_colors,
            (false, HeartEffect::Frozen) => &mut self.health_frozen_colors,
            (true, HeartEffect::Normal) => &mut self.absorption_colors,
            (true, HeartEffect::Poisoned) => &mut self.absorption_poisoned_colors,
            (true, HeartEffect::Withered) => &mut self.absorption_withered_colors,
            (true, HeartEffect::Frozen) => &mut self.absorption_frozen_colors,
        };
        if index < list.len() {
            list[index] = rgb;
            true
        } else {
            false
        }
    }

    /// Build a compact status summary string for commands.
    pub fn summary(&self) -> String {
        format!(
            "Colorful Hearts: enabled={}, healthVanilla={}, absorptionVanilla={}, healthColors={}, absorptionColors={}",
            self.enabled,
            self.health_vanilla_hearts,
            self.absorption_vanilla_hearts,
            self.health_colors.len(),
            self.absorption_colors.len()
        )
    }
}

fn assign_nonempty(dst: &mut Vec<u32>, parsed: Vec<u32>) {
    if !parsed.is_empty() {
        *dst = parsed;
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut prev_escape = false;
    for (idx, ch) in line.char_indices() {
        if in_quotes {
            if prev_escape {
                prev_escape = false;
            } else if ch == '\\' {
                prev_escape = true;
            } else if ch == '"' {
                in_quotes = false;
            }
        } else if ch == '"' {
            in_quotes = true;
        } else if ch == '#' {
            return &line[..idx];
        }
    }
    line
}

fn parse_toml_bool(val: &str) -> Option<bool> {
    match val.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn parse_hex_array(val: &str) -> Vec<u32> {
    let trimmed = val.trim();
    let inner = trimmed
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(trimmed);
    let mut out = Vec::new();
    for part in inner.split(',') {
        let token = part.trim().trim_matches('"').trim_matches('\'');
        if let Some(rgb) = parse_hex_color(token) {
            out.push(rgb);
        }
    }
    out
}

fn format_hex_array(colors: &[u32]) -> String {
    let items: Vec<String> = colors
        .iter()
        .map(|&c| format!("\"{}\"", format_hex_color(c)))
        .collect();
    format!("[{}]", items.join(", "))
}

fn effect_health_drawings(effect: HeartEffect, colors: &[u32], vanilla_hex: u32) -> Vec<HeartPaint> {
    if colors.is_empty() || (colors.len() == 1 && colors[0] == vanilla_hex) {
        return vec![HeartPaint::Vanilla {
            effect,
            absorbing: false,
        }];
    }
    colors
        .iter()
        .map(|&rgb| paint_for_health_color(effect, rgb))
        .collect()
}

fn effect_absorption_drawings(
    effect: HeartEffect,
    colors: &[u32],
    defaults: &[u32; 2],
) -> Vec<HeartPaint> {
    if colors.is_empty() {
        return defaults
            .iter()
            .enumerate()
            .map(|(i, _)| HeartPaint::BakedSprite {
                slug: absorption_slug(effect),
                index: i,
            })
            .collect();
    }
    colors
        .iter()
        .map(|&rgb| paint_for_absorption_color(effect, rgb))
        .collect()
}

fn health_slug(effect: HeartEffect) -> &'static str {
    match effect {
        HeartEffect::Normal => "health",
        HeartEffect::Poisoned => "health_poisoned",
        HeartEffect::Withered => "health_withered",
        HeartEffect::Frozen => "health_frozen",
    }
}

fn health_category(effect: HeartEffect) -> &'static str {
    match effect {
        HeartEffect::Normal => "health",
        HeartEffect::Poisoned => "health/poisoned",
        HeartEffect::Withered => "health/withered",
        HeartEffect::Frozen => "health/frozen",
    }
}

fn absorption_slug(effect: HeartEffect) -> &'static str {
    match effect {
        HeartEffect::Normal => "absorbing",
        HeartEffect::Poisoned => "absorbing_poisoned",
        HeartEffect::Withered => "absorbing_withered",
        HeartEffect::Frozen => "absorbing_frozen",
    }
}

fn absorption_category(effect: HeartEffect) -> &'static str {
    match effect {
        HeartEffect::Normal => "absorbing",
        HeartEffect::Poisoned => "absorbing/poisoned",
        HeartEffect::Withered => "absorbing/withered",
        HeartEffect::Frozen => "absorbing/frozen",
    }
}

fn paint_for_health_color(effect: HeartEffect, rgb: u32) -> HeartPaint {
    let rgb = rgb & 0x00FF_FFFF;
    let found = match effect {
        HeartEffect::Normal => DEFAULT_HEALTH_COLORS.iter().position(|&c| c == rgb),
        HeartEffect::Poisoned => (rgb == DEFAULT_HEALTH_POISONED_COLOR).then_some(0),
        HeartEffect::Withered => (rgb == DEFAULT_HEALTH_WITHERED_COLOR).then_some(0),
        HeartEffect::Frozen => (rgb == DEFAULT_HEALTH_FROZEN_COLOR).then_some(0),
    };
    match found {
        Some(index) => HeartPaint::BakedSprite {
            slug: health_slug(effect),
            index,
        },
        None => HeartPaint::TintedTexture {
            category: health_category(effect),
            rgb,
        },
    }
}

fn paint_for_absorption_color(effect: HeartEffect, rgb: u32) -> HeartPaint {
    let rgb = rgb & 0x00FF_FFFF;
    let found = match effect {
        HeartEffect::Normal => DEFAULT_ABSORPTION_COLORS.iter().position(|&c| c == rgb),
        HeartEffect::Poisoned => DEFAULT_ABSORPTION_POISONED_COLORS
            .iter()
            .position(|&c| c == rgb),
        HeartEffect::Withered => DEFAULT_ABSORPTION_WITHERED_COLORS
            .iter()
            .position(|&c| c == rgb),
        HeartEffect::Frozen => DEFAULT_ABSORPTION_FROZEN_COLORS
            .iter()
            .position(|&c| c == rgb),
    };
    match found {
        Some(index) => HeartPaint::BakedSprite {
            slug: absorption_slug(effect),
            index,
        },
        None => HeartPaint::TintedTexture {
            category: absorption_category(effect),
            rgb,
        },
    }
}

/// How a single heart layer is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeartPaint {
    /// Empty full heart container (`hud/heart/container*`).
    Container,
    /// Empty half heart container (`colorfulhearts:heart/container_half*`).
    ContainerHalf,
    /// Vanilla Minecraft sprite (`hud/heart/*`).
    Vanilla { effect: HeartEffect, absorbing: bool },
    /// Pixel-exact pre-baked Overlay+Screen sprite in the GUI atlas.
    BakedSprite { slug: &'static str, index: usize },
    /// Runtime-tinted standalone PNG texture for user-customized hex colors.
    TintedTexture { category: &'static str, rgb: u32 },
}

/// A single heart layer inside a heart slot (back-to-front order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeartLayer {
    pub paint: HeartPaint,
    pub half: bool,
    pub force_no_blink: bool,
}

/// One slot in the compact 20-slot (max 2 rows) heart array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeartStack {
    /// Layers rendered back-to-front.
    pub layers: Vec<HeartLayer>,
}

impl HeartStack {
    fn container_only(paint: HeartPaint) -> Self {
        Self {
            layers: vec![HeartLayer {
                paint,
                half: false,
                force_no_blink: false,
            }],
        }
    }

    fn single_over(container: HeartPaint, paint: HeartPaint, half: bool) -> Self {
        Self {
            layers: vec![
                HeartLayer {
                    paint: container,
                    half: false,
                    force_no_blink: false,
                },
                HeartLayer {
                    paint,
                    half,
                    force_no_blink: false,
                },
            ],
        }
    }

    fn half_over(top: HeartPaint, bottom: HeartPaint) -> Self {
        Self {
            layers: vec![
                HeartLayer {
                    paint: HeartPaint::Container,
                    half: false,
                    force_no_blink: false,
                },
                HeartLayer {
                    paint: bottom,
                    half: false,
                    force_no_blink: false,
                },
                HeartLayer {
                    paint: top,
                    half: true,
                    force_no_blink: false,
                },
            ],
        }
    }
}

/// Vanilla sprite suffix for `(hardcore, half, blink)`.
pub fn heart_variant(hardcore: bool, half: bool, blink: bool) -> &'static str {
    match (hardcore, half, blink) {
        (false, false, false) => "full",
        (false, false, true) => "full_blinking",
        (false, true, false) => "half",
        (false, true, true) => "half_blinking",
        (true, false, false) => "hardcore_full",
        (true, false, true) => "hardcore_full_blinking",
        (true, true, false) => "hardcore_half",
        (true, true, true) => "hardcore_half_blinking",
    }
}

/// Resolve the sprite key or texture path + ARGB tint for a single `HeartLayer`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedDraw {
    Sprite {
        sprite: String,
        color: u32,
    },
    Texture {
        namespace: &'static str,
        path: String,
        tex_size: [i32; 2],
        color: u32,
    },
}

impl HeartPaint {
    pub fn resolve(self, hardcore: bool, half: bool, blink: bool) -> ResolvedDraw {
        match self {
            HeartPaint::Container => {
                let s = match (hardcore, blink) {
                    (false, false) => "hud/heart/container",
                    (false, true) => "hud/heart/container_blinking",
                    (true, false) => "hud/heart/container_hardcore",
                    (true, true) => "hud/heart/container_hardcore_blinking",
                };
                ResolvedDraw::Sprite {
                    sprite: s.to_owned(),
                    color: 0xFFFF_FFFF,
                }
            }
            HeartPaint::ContainerHalf => {
                let s = match (hardcore, blink) {
                    (false, false) => "colorfulhearts:heart/container_half",
                    (false, true) => "colorfulhearts:heart/container_half_blinking",
                    (true, false) => "colorfulhearts:heart/container_hardcore_half",
                    (true, true) => "colorfulhearts:heart/container_hardcore_half_blinking",
                };
                ResolvedDraw::Sprite {
                    sprite: s.to_owned(),
                    color: 0xFFFF_FFFF,
                }
            }
            HeartPaint::Vanilla { effect, absorbing } => {
                let variant = heart_variant(hardcore, half, blink);
                let s = if absorbing {
                    format!("hud/heart/absorbing_{variant}")
                } else {
                    match effect {
                        HeartEffect::Normal => format!("hud/heart/{variant}"),
                        HeartEffect::Poisoned => format!("hud/heart/poisoned_{variant}"),
                        HeartEffect::Withered => format!("hud/heart/withered_{variant}"),
                        HeartEffect::Frozen => format!("hud/heart/frozen_{variant}"),
                    }
                };
                ResolvedDraw::Sprite {
                    sprite: s,
                    color: 0xFFFF_FFFF,
                }
            }
            HeartPaint::BakedSprite { slug, index } => {
                let variant = heart_variant(hardcore, half, blink);
                ResolvedDraw::Sprite {
                    sprite: format!("colorfulhearts:heart/baked/{slug}_{index}_{variant}"),
                    color: 0xFFFF_FFFF,
                }
            }
            HeartPaint::TintedTexture { category, rgb } => {
                let variant = heart_variant(hardcore, half, blink);
                ResolvedDraw::Texture {
                    namespace: MOD_ID,
                    path: format!("textures/heart/{category}/{variant}.png"),
                    tex_size: [9, 9],
                    color: 0xFF00_0000 | (rgb & 0x00FF_FFFF),
                }
            }
        }
    }
}

/// Exact upstream formula for maximum absorption HP displayed across the compact rows.
pub fn max_absorption_row(max_health: i32) -> i32 {
    if max_health >= 19 {
        20
    } else {
        (40 - max_health - (max_health % 2)).max(0)
    }
}

/// Exact upstream `HeartUtils.calculateHearts(overlay, health, maxHealth, absorption)`.
pub fn calculate_hearts(
    config: &ColorfulConfig,
    effect: HeartEffect,
    health: i32,
    max_health: i32,
    absorption: i32,
) -> [Option<HeartStack>; 20] {
    let mut slots: [Option<HeartStack>; 20] = std::array::from_fn(|_| None);
    let health = health.max(0);
    let max_health = max_health.max(0);
    let absorption = absorption.max(0);

    let health_palette = config.health_drawings(effect);
    let absorb_palette = config.absorption_drawings(effect);

    let health_over_20 = if health > 20 { health % 20 } else { 0 };
    let health_tier = ((health as f32 / 20.0).floor() as i32 - 1).max(0) as usize;
    let h_idx = health_tier % health_palette.len();
    let h_top = health_palette[(h_idx + 1) % health_palette.len()];
    let h_bottom = health_palette[h_idx];

    let max_absorb = max_absorption_row(max_health);
    let absorb_over = if absorption > max_absorb && max_absorb > 0 {
        absorption % max_absorb
    } else {
        0
    };
    let absorb_tier = if max_absorb > 0 {
        ((absorption as f32 / max_absorb as f32).floor() as i32 - 1).max(0) as usize
    } else {
        0
    };
    let a_idx = absorb_tier % absorb_palette.len();
    let a_top = absorb_palette[(a_idx + 1) % absorb_palette.len()];
    let a_bottom = absorb_palette[a_idx];

    let capped_max_health = max_health.min(20);
    let capped_absorption = absorption.min(max_absorb);
    let health_slots_count = ((capped_max_health as f64) / 2.0).ceil() as i32;
    let health_offset = health_slots_count.min(10) as usize;
    let absorb_row_slots = ((max_absorb as f64) / 2.0).ceil() as i32;
    let loop_count = health_slots_count.max(absorb_row_slots);

    for i in 0..loop_count {
        let idx = i as usize;
        let hp = i * 2;

        // Health row (slots 0..health_offset)
        if idx < 20 {
            if hp < health_over_20 {
                if hp + 1 == health_over_20 {
                    // Heart.full(h_top, Heart.full(h_bottom)) -> [Container, h_bottom (full), h_top (half)]
                    slots[idx] = Some(HeartStack::half_over(h_top, h_bottom));
                } else {
                    slots[idx] = Some(HeartStack::single_over(HeartPaint::Container, h_top, false));
                }
            } else if hp < health {
                let is_half_container = hp + 1 == capped_max_health;
                let is_half_health = hp + 1 == health;
                if is_half_container {
                    // Heart.half(h_bottom) -> [ContainerHalf, h_bottom (half)]
                    slots[idx] = Some(HeartStack::single_over(
                        HeartPaint::ContainerHalf,
                        h_bottom,
                        true,
                    ));
                } else if is_half_health {
                    // Heart.full(h_bottom, Heart.CONTAINER_FULL) -> [Container, h_bottom (half)]
                    slots[idx] = Some(HeartStack::single_over(
                        HeartPaint::Container,
                        h_bottom,
                        true,
                    ));
                } else {
                    slots[idx] = Some(HeartStack::single_over(
                        HeartPaint::Container,
                        h_bottom,
                        false,
                    ));
                }
            } else if hp < capped_max_health {
                let is_half_container = hp + 1 == capped_max_health;
                slots[idx] = Some(HeartStack::container_only(if is_half_container {
                    HeartPaint::ContainerHalf
                } else {
                    HeartPaint::Container
                }));
            }
        }

        // Absorption row (starts at health_offset, stays within 20 total slots)
        let a_slot = idx + health_offset;
        if a_slot < 20 {
            if hp < absorb_over {
                if hp + 1 == absorb_over {
                    slots[a_slot] = Some(HeartStack::half_over(a_top, a_bottom));
                } else {
                    slots[a_slot] = Some(HeartStack::single_over(HeartPaint::Container, a_top, false));
                }
            } else if hp < capped_absorption {
                let is_half_absorb = hp + 1 == capped_absorption;
                if is_half_absorb {
                    // Heart.half(a_bottom) -> [ContainerHalf, a_bottom (half)]
                    slots[a_slot] = Some(HeartStack::single_over(
                        HeartPaint::ContainerHalf,
                        a_bottom,
                        true,
                    ));
                } else {
                    slots[a_slot] = Some(HeartStack::single_over(
                        HeartPaint::Container,
                        a_bottom,
                        false,
                    ));
                }
            }
        }
    }

    slots
}

/// Vanilla Java `Random` / Horizon `LegacyRandom` LCG for exact low-HP / hunger / bubble jitter.
#[derive(Clone, Copy, Debug)]
pub struct JavaLcg {
    seed: i64,
}

impl JavaLcg {
    const MULTIPLIER: i64 = 0x5DEE_CE66D;
    const ADDEND: i64 = 0xB;
    const MASK: i64 = (1_i64 << 48) - 1;

    pub fn new(seed: i64) -> Self {
        Self {
            seed: (seed ^ Self::MULTIPLIER) & Self::MASK,
        }
    }

    fn next_bits(&mut self, bits: u32) -> i32 {
        self.seed = (self
            .seed
            .wrapping_mul(Self::MULTIPLIER)
            .wrapping_add(Self::ADDEND))
            & Self::MASK;
        (self.seed >> (48 - bits)) as i32
    }

    pub fn next_int_bound(&mut self, bound: i32) -> i32 {
        if bound <= 0 {
            return 0;
        }
        if (bound & (bound - 1)) == 0 {
            return ((bound as i64 * self.next_bits(31) as i64) >> 31) as i32;
        }
        loop {
            let bits = self.next_bits(31);
            let val = bits % bound;
            if bits - val + (bound - 1) >= 0 {
                return val;
            }
        }
    }
}

/// Read-only HUD input snapshot (mirrors Horizon's `HealthInputs` without Horizon types).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HudSnapshot {
    pub tick: i32,
    pub millis: i64,
    pub health: f32,
    pub max_health: f32,
    pub absorption: f32,
    pub armor: i32,
    pub food: i32,
    pub saturation: f32,
    pub effect: HeartEffect,
    pub regeneration: bool,
    pub hunger: bool,
    pub hardcore: bool,
    pub damage_cooldown: bool,
    pub air: i32,
    pub max_air: i32,
    pub under_water: bool,
    pub vehicle_hearts: i32,
}

/// A single 9x9 sprite or texture draw emitted by [`HealthHudState::layout`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HudElement {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub draw: ResolvedDraw,
}

/// Mutable blink/display-health tracker mirroring Horizon's `HealthHud` + upstream `HeartRenderer`.
#[derive(Clone, Debug, Default)]
pub struct HealthHudState {
    pub last_health: i32,
    pub display_health: i32,
    pub last_health_time: i64,
    pub health_blink_time: i64,
    pub last_bubble_pop_sound: i32,
    pub bubble_pop_sound: Option<(f32, f32)>,
}

impl HealthHudState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn heart_blink(&self, tick: i32) -> bool {
        let tick = i64::from(tick);
        self.health_blink_time > tick && (self.health_blink_time - tick) / 3 % 2 == 1
    }

    /// Update blink and remembered-health state for the current frame.
    pub fn tick_health(&mut self, i: &HudSnapshot) -> bool {
        let blink = self.heart_blink(i.tick);
        let tick = i64::from(i.tick);
        let current = ceil_f32(i.health);
        if current < self.last_health && i.damage_cooldown {
            self.last_health_time = i.millis;
            self.health_blink_time = tick + 20;
        } else if current > self.last_health && i.damage_cooldown {
            self.last_health_time = i.millis;
            self.health_blink_time = tick + 10;
        }
        if i.millis - self.last_health_time > 1000 {
            self.display_health = current;
            self.last_health_time = i.millis;
        }
        self.last_health = current;
        blink
    }

    /// Number of heart rows occupied by compact Colorful Hearts layout (1 or 2).
    pub fn compact_rows(max_health: i32, absorption: i32) -> i32 {
        let max_health = max_health.max(0);
        let absorption = absorption.max(0);
        if absorption <= 0 {
            1
        } else {
            let health_slots = ((max_health.min(20) as f64) / 2.0).ceil() as i32;
            let absorb_slots = ((absorption.min(max_absorption_row(max_health)) as f64) / 2.0).ceil() as i32;
            if health_slots + absorb_slots > 10 {
                2
            } else {
                1
            }
        }
    }

    /// Build the full player status HUD draw list (armor, compact colored hearts, food, air bubbles).
    pub fn layout(
        &mut self,
        config: &ColorfulConfig,
        i: &HudSnapshot,
        w: i32,
        h: i32,
    ) -> Vec<HudElement> {
        self.bubble_pop_sound = None;
        let blink = self.tick_health(i);
        let current = ceil_f32(i.health);
        let old = self.display_health;
        let max_health_f = i.max_health.max(old.max(current) as f32);
        let max_health = ceil_f32(max_health_f);
        let absorption = ceil_f32(i.absorption);

        let mut random = JavaLcg::new(i64::from(i.tick.wrapping_mul(312_871)));
        let (x_left, x_right, y_base) = (w / 2 - 91, w / 2 + 91, h - 39);
        let rows = Self::compact_rows(max_health, absorption);
        let row_height = 10;

        let mut out = Vec::with_capacity(64);

        // Armor row sits directly above the 1- or 2-row compact health/absorption bar.
        if i.armor > 0 {
            let y = y_base - (rows - 1) * row_height - 10;
            for n in 0..10 {
                let x = x_left + n * 8;
                let s = if n * 2 + 1 < i.armor {
                    "hud/armor_full"
                } else if n * 2 + 1 == i.armor {
                    "hud/armor_half"
                } else {
                    "hud/armor_empty"
                };
                out.push(vanilla_sprite(s, x, y));
            }
        }

        // Compact single-row colorful hearts (+ absorption).
        let hearts = calculate_hearts(config, i.effect, current, max_health, absorption);
        let health_heart_count = ((max_health.min(20) as f64) / 2.0).ceil() as i32;
        let blink_heart_count = ((old.min(20) as f64) / 2.0).ceil() as i32;
        let regen_idx = if i.regeneration {
            i.tick % ceil_f32(max_health.min(20) as f32 + 5.0)
        } else {
            -1
        };

        for (slot_idx, maybe_stack) in hearts.iter().enumerate() {
            let s_idx = slot_idx as i32;
            let x = x_left + (s_idx % 10) * 8;
            let mut y = y_base - if s_idx > 9 { 10 } else { 0 };
            if current + absorption <= 4 {
                y += random.next_int_bound(2);
            }
            let Some(stack) = maybe_stack else {
                continue;
            };
            if s_idx < health_heart_count && s_idx == regen_idx {
                y -= 2;
            }
            let slot_blink = blink && s_idx < blink_heart_count;
            for (layer_idx, layer) in stack.layers.iter().enumerate() {
                let draw_blink = if layer_idx == 0 && matches!(layer.paint, HeartPaint::Container | HeartPaint::ContainerHalf) {
                    blink
                } else if layer.force_no_blink {
                    false
                } else {
                    slot_blink
                };
                let draw = layer.paint.resolve(i.hardcore, layer.half, draw_blink);
                out.push(HudElement {
                    x,
                    y,
                    w: 9,
                    h: 9,
                    draw,
                });
            }
        }

        // Vanilla food row (right side).
        if i.vehicle_hearts <= 0 {
            let (empty, half, full) = if i.hunger {
                (
                    "hud/food_empty_hunger",
                    "hud/food_half_hunger",
                    "hud/food_full_hunger",
                )
            } else {
                ("hud/food_empty", "hud/food_half", "hud/food_full")
            };
            for n in 0..10 {
                let mut y = y_base;
                if i.saturation <= 0.0 && i.tick % (i.food.max(0) * 3 + 1) == 0 {
                    y += random.next_int_bound(3) - 1;
                }
                let x = x_right - n * 8 - 9;
                out.push(vanilla_sprite(empty, x, y));
                if n * 2 + 1 < i.food {
                    out.push(vanilla_sprite(full, x, y));
                }
                if n * 2 + 1 == i.food {
                    out.push(vanilla_sprite(half, x, y));
                }
            }
        }

        // Vanilla air bubbles row (right side, above food / vehicle health).
        let max_air = i.max_air.max(1);
        let air = i.air.clamp(0, max_air);
        if i.under_water || air < max_air {
            let y = if i.vehicle_hearts <= 0 {
                y_base - 10
            } else {
                let v_rows = ((i.vehicle_hearts as f64) / 10.0).ceil() as i32;
                y_base.saturating_sub(v_rows.max(1).saturating_mul(10))
            };
            let bubble = |offset: i32| ceil_f32(((air + offset) * 10) as f32 / max_air as f32);
            let full = bubble(-2);
            let popping = bubble(0);
            let delay = i32::from(air != 0 && i.under_water);
            let empty = 10 - bubble(delay);
            if !i.under_water {
                self.last_bubble_pop_sound = 0;
            }
            for b in 1..=10 {
                let x = x_right - (b - 1) * 8 - 9;
                if b <= full {
                    out.push(vanilla_sprite("hud/air", x, y));
                } else if full != popping && b == popping && i.under_water {
                    out.push(vanilla_sprite("hud/air_bursting", x, y));
                    // Exact match to Horizon's Hud.playAirBubblePoppedSound.
                    if self.last_bubble_pop_sound != b {
                        let volume = 0.5 + 0.1 * (empty - 3 + 1).max(0) as f32;
                        let pitch = 1.0 + 0.1 * (empty - 5 + 1).max(0) as f32;
                        self.bubble_pop_sound = Some((volume, pitch));
                        self.last_bubble_pop_sound = b;
                    }
                } else if b > 10 - empty {
                    let wobble = if empty == 10 && i.tick % 2 == 0 {
                        random.next_int_bound(2)
                    } else {
                        0
                    };
                    out.push(vanilla_sprite("hud/air_empty", x, y + wobble));
                }
            }
        }

        out
    }
}

fn vanilla_sprite(name: &str, x: i32, y: i32) -> HudElement {
    HudElement {
        x,
        y,
        w: 9,
        h: 9,
        draw: ResolvedDraw::Sprite {
            sprite: name.to_owned(),
            color: 0xFFFF_FFFF,
        },
    }
}

fn ceil_f32(v: f32) -> i32 {
    let i = v as i32;
    if v > i as f32 { i + 1 } else { i }
}

/// Format a human-readable preview of how a given HP/maxHP/absorption maps to heart tiers.
pub fn format_preview(
    config: &ColorfulConfig,
    effect: HeartEffect,
    health: i32,
    max_health: i32,
    absorption: i32,
) -> String {
    let rows = HealthHudState::compact_rows(max_health, absorption);
    let hearts = calculate_hearts(config, effect, health, max_health, absorption);
    let filled = hearts.iter().filter(|s| s.is_some()).count();
    let h_palette = config.health_drawings(effect);
    let tier = ((health.max(0) as f32 / 20.0).floor() as i32 - 1).max(0) as usize;
    let bottom_idx = tier % h_palette.len();
    let top_idx = (bottom_idx + 1) % h_palette.len();
    let health_over = if health > 20 { health % 20 } else { 0 };
    format!(
        "Preview {} HP / {} max / {} abs ({}): rows={}, slots={}, tier={}, bottom={:?}, top={:?}, over20={}",
        health,
        max_health,
        absorption,
        effect.as_str(),
        rows,
        filled,
        tier,
        h_palette[bottom_idx],
        h_palette[top_idx],
        health_over
    )
}

/// Parsed `/colorfulhearts` command action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandAction {
    Status,
    Toggle,
    Reset,
    SetVanilla { absorption: bool, enabled: bool },
    SetColor { absorption: bool, effect: HeartEffect, index: usize, rgb: u32 },
    Preview { health: i32, max_health: i32, absorption: i32 },
}

/// Parse a raw `/colorfulhearts ...` line (without leading slash) into a [`CommandAction`].
pub fn parse_command_line(line: &str) -> Option<Result<CommandAction, String>> {
    let mut parts = line.split_whitespace();
    let root = parts.next()?;
    if !root.eq_ignore_ascii_case("colorfulhearts") && !root.eq_ignore_ascii_case("ch") {
        return None;
    }
    let Some(sub) = parts.next() else {
        return Some(Ok(CommandAction::Status));
    };
    Some((|| -> Result<CommandAction, String> {
        match sub.to_ascii_lowercase().as_str() {
            "status" => Ok(CommandAction::Status),
            "toggle" => Ok(CommandAction::Toggle),
            "reset" => Ok(CommandAction::Reset),
            "vanilla" => {
                let section = parts.next().ok_or("Usage: /colorfulhearts vanilla <health|absorption> <true|false>")?;
                let absorption = match section.to_ascii_lowercase().as_str() {
                    "health" => false,
                    "absorption" | "absorb" => true,
                    _ => return Err("Section must be 'health' or 'absorption'.".to_owned()),
                };
                let val = parts.next().ok_or("Usage: /colorfulhearts vanilla <health|absorption> <true|false>")?;
                let enabled = parse_toml_bool(val).ok_or("Value must be 'true' or 'false'.")?;
                Ok(CommandAction::SetVanilla { absorption, enabled })
            }
            "color" => {
                let section = parts.next().ok_or("Usage: /colorfulhearts color <health|absorption> <effect> <slot> <#RRGGBB>")?;
                let absorption = match section.to_ascii_lowercase().as_str() {
                    "health" => false,
                    "absorption" | "absorb" => true,
                    _ => return Err("Section must be 'health' or 'absorption'.".to_owned()),
                };
                let effect_s = parts.next().ok_or("Missing effect (normal|poisoned|withered|frozen).")?;
                let effect = HeartEffect::parse(effect_s).ok_or("Invalid effect (normal|poisoned|withered|frozen).")?;
                let slot_s = parts.next().ok_or("Missing 1-based color slot index.")?;
                let slot_1: usize = slot_s.parse().map_err(|_| "Slot index must be a positive integer.")?;
                if slot_1 == 0 {
                    return Err("Slot index is 1-based (minimum 1).".to_owned());
                }
                let hex = parts.next().ok_or("Missing hex color (#RRGGBB).")?;
                let rgb = parse_hex_color(hex).ok_or("Invalid hex color (expected #RRGGBB).")?;
                Ok(CommandAction::SetColor {
                    absorption,
                    effect,
                    index: slot_1 - 1,
                    rgb,
                })
            }
            "preview" => {
                let hp: i32 = parts.next().unwrap_or("45").parse().map_err(|_| "Health must be an integer.")?;
                let max_hp: i32 = parts.next().unwrap_or("60").parse().map_err(|_| "Max health must be an integer.")?;
                let abs: i32 = parts.next().unwrap_or("12").parse().map_err(|_| "Absorption must be an integer.")?;
                Ok(CommandAction::Preview {
                    health: hp,
                    max_health: max_hp,
                    absorption: abs,
                })
            }
            other => Err(format!(
                "Unknown subcommand '{other}'. Try: status, toggle, vanilla, color, preview, reset."
            )),
        }
    })())
}
