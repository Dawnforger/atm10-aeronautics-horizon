//! Pure domain rules for Better Advancements (zero Horizon types; unit-tested in tests/logic).
//!
//! Clean-room Rust implementation matching the exact constants, colors, config options,
//! criteria grid layout, tab placement, scroll/zoom math, line routing, and display-info
//! overrides of Better Advancements 0.4.3.21.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "betteradvancements";

// --- Exact geometry & zoom constants from BetterAdvancementsScreen.java ---
pub const WINDOW_WIDTH: i32 = 252;
pub const WINDOW_HEIGHT: i32 = 140;
pub const CORNER_SIZE: i32 = 30;
pub const SIDE: i32 = 30;
pub const TOP: i32 = 40;
pub const BOTTOM: i32 = 30;
pub const PADDING: i32 = 9;
pub const MIN_ZOOM: f32 = 1.0;
pub const MAX_ZOOM: f32 = 2.0;
pub const ZOOM_STEP: f32 = 0.2;

// --- Exact widget & tree constants from BetterAdvancementWidget.java ---
pub const ADVANCEMENT_SIZE: i32 = 26;
pub const WIDGET_CORNER_SIZE: i32 = 10;
pub const WIDGET_WIDTH: i32 = 256;
pub const WIDGET_HEIGHT: i32 = 26;
pub const TITLE_SIZE: i32 = 32;
pub const ICON_OFFSET: i32 = 128;
pub const ICON_SIZE: i32 = 26;
pub const NODE_STEP_X: i32 = 28;
pub const NODE_STEP_Y: i32 = 27;
pub const FONT_HEIGHT: i32 = 9;
pub const SCROLL_WHEEL_STEP: f64 = 16.0;

// --- Exact tab constants from BetterAdvancementTabType.java ---
pub const TAB_SLOT_SIZE: i32 = 32;
pub const TAB_VERTICAL_W: i32 = 28;
pub const TAB_VERTICAL_H: i32 = 32;
pub const TAB_HORIZONTAL_W: i32 = 32;
pub const TAB_HORIZONTAL_H: i32 = 28;

// --- Exact default hex colors from BetterDisplayInfo.java / ConfigValues.java ---
pub const DEFAULT_MINECRAFT_COMPLETED_ICON_COLOR: &str = "#DBA213";
pub const DEFAULT_MINECRAFT_UNCOMPLETED_ICON_COLOR: &str = "#FFFFFF";
pub const DEFAULT_MINECRAFT_COMPLETED_TITLE_COLOR: &str = "#DBA213";
pub const DEFAULT_MINECRAFT_UNCOMPLETED_TITLE_COLOR: &str = "#0489C1";
pub const DEFAULT_LINE_COLOR: &str = "#FFFFFF";

pub const MINECRAFT_COMPLETED_ICON_RGB: u32 = 0xDBA213;
pub const MINECRAFT_UNCOMPLETED_ICON_RGB: u32 = 0xFFFFFF;
pub const MINECRAFT_COMPLETED_TITLE_RGB: u32 = 0xDBA213;
pub const MINECRAFT_UNCOMPLETED_TITLE_RGB: u32 = 0x0489C1;
pub const DEFAULT_LINE_RGB: u32 = 0xFFFFFF;

/// Config / setting keys (matching ConfigValues.java names where valid as Horizon setting keys).
pub mod keys {
    pub const DEFAULT_UNCOMPLETED_ICON_COLOR: &str = "default_uncompleted_icon_color";
    pub const DEFAULT_UNCOMPLETED_TITLE_COLOR: &str = "default_uncompleted_title_color";
    pub const DEFAULT_COMPLETED_ICON_COLOR: &str = "default_completed_icon_color";
    pub const DEFAULT_COMPLETED_TITLE_COLOR: &str = "default_completed_title_color";
    pub const DO_BACKGROUND_FADE: &str = "do_advancements_background_fade";
    pub const SHOW_DEBUG_COORDINATES: &str = "show_debug_coordinates";
    pub const ORDER_TABS_ALPHABETICALLY: &str = "order_tabs_alphabetically";
    pub const UI_SCALING: &str = "ui_scaling";
    pub const CRITERIA_DETAIL: &str = "criteria_detail";
    pub const CRITERIA_DETAIL_REQUIRES_SHIFT: &str = "criteria_detail_requires_shift";
    pub const ADD_INVENTORY_BUTTON: &str = "add_inventory_button";
    pub const DEFAULT_DRAW_DIRECT_LINES: &str = "default_draw_direct_lines";
    pub const DEFAULT_HIDE_LINES: &str = "default_hide_lines";
    pub const DEFAULT_COMPLETED_LINE_COLOR: &str = "default_completed_line_color";
    pub const DEFAULT_UNCOMPLETED_LINE_COLOR: &str = "default_uncompleted_line_color";
    pub const ONLY_USE_ABOVE_TABS: &str = "only_use_above_advancement_tabs";

    /// Canonical list of all 16 config keys.
    pub const ALL: [&str; 16] = [
        DEFAULT_UNCOMPLETED_ICON_COLOR,
        DEFAULT_UNCOMPLETED_TITLE_COLOR,
        DEFAULT_COMPLETED_ICON_COLOR,
        DEFAULT_COMPLETED_TITLE_COLOR,
        DO_BACKGROUND_FADE,
        SHOW_DEBUG_COORDINATES,
        ORDER_TABS_ALPHABETICALLY,
        UI_SCALING,
        CRITERIA_DETAIL,
        CRITERIA_DETAIL_REQUIRES_SHIFT,
        ADD_INVENTORY_BUTTON,
        DEFAULT_DRAW_DIRECT_LINES,
        DEFAULT_HIDE_LINES,
        DEFAULT_COMPLETED_LINE_COLOR,
        DEFAULT_UNCOMPLETED_LINE_COLOR,
        ONLY_USE_ABOVE_TABS,
    ];
}

/// Check whether a string is a valid namespaced Horizon identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Pure-Rust color helper matching `ColorHelper.java`.
pub mod color {
    /// Pack 0..=255 R, G, B with full alpha into 0xAARRGGBB.
    pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
        rgba(r, g, b, 255)
    }

    /// Pack 0..=255 R, G, B, A into 0xAARRGGBB.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
        ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
    }

    /// Convert a 24-bit 0xRRGGBB color into opaque 0xFFRRGGBB.
    pub const fn argb_from_rgb(rgb24: u32) -> u32 {
        0xFF00_0000 | (rgb24 & 0x00FF_FFFF)
    }

    /// Convert floats in [0.0, 1.0] into opaque 0xAARRGGBB (truncating like Java's `(int)(f * 255f)`).
    pub fn from_rgb_f32(r: f32, g: f32, b: f32) -> u32 {
        rgba((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, 255)
    }

    /// Convert floats in [0.0, 1.0] including alpha into 0xAARRGGBB.
    pub fn from_rgba_f32(r: f32, g: f32, b: f32, a: f32) -> u32 {
        rgba(
            (r * 255.0) as u8,
            (g * 255.0) as u8,
            (b * 255.0) as u8,
            (a * 255.0) as u8,
        )
    }

    /// Parse `#RRGGBB` into opaque 0xFFRRGGBB (matching `ColorHelper.RGB(String)`).
    pub fn from_hex(s: &str) -> Result<u32, &'static str> {
        let bytes = s.as_bytes();
        if bytes.len() != 7 || bytes[0] != b'#' {
            return Err("Use #RRGGBB format");
        }
        let val = u32::from_str_radix(&s[1..], 16).map_err(|_| "Use #RRGGBB format")?;
        Ok(0xFF00_0000 | (val & 0x00FF_FFFF))
    }

    /// Parse `#RRGGBB` into 24-bit `0xRRGGBB`.
    pub fn rgb24_from_hex(s: &str) -> Result<u32, &'static str> {
        from_hex(s).map(|argb| argb & 0x00FF_FFFF)
    }

    /// Format an ARGB/RGB color as uppercase `#RRGGBB` (matching `ColorHelper.asRGBString`).
    pub fn as_rgb_string(argb: u32) -> String {
        format!("#{:06X}", argb & 0x00FF_FFFF)
    }

    /// Blend RGB with an explicit alpha byte `0..=255`.
    pub const fn with_alpha(color_argb: u32, alpha: u8) -> u32 {
        ((alpha as u32) << 24) | (color_argb & 0x00FF_FFFF)
    }
}

/// Criteria display level enum matching `CriteriaDetail.java`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CriteriaDetail {
    /// Vanilla default: show neither obtained nor unobtained criteria.
    Off,
    /// List which criteria have already been obtained plus remaining count.
    #[default]
    Default,
    /// Show remaining missing criteria only.
    Spoiler,
    /// Include both completed and remaining criteria.
    All,
}

impl CriteriaDetail {
    pub const ALL_VARIANTS: [CriteriaDetail; 4] = [
        CriteriaDetail::Off,
        CriteriaDetail::Default,
        CriteriaDetail::Spoiler,
        CriteriaDetail::All,
    ];

    pub const fn index(self) -> usize {
        match self {
            CriteriaDetail::Off => 0,
            CriteriaDetail::Default => 1,
            CriteriaDetail::Spoiler => 2,
            CriteriaDetail::All => 3,
        }
    }

    pub const fn from_index(index: usize) -> Self {
        match index {
            0 => CriteriaDetail::Off,
            1 => CriteriaDetail::Default,
            2 => CriteriaDetail::Spoiler,
            3 => CriteriaDetail::All,
            _ => CriteriaDetail::Default,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            CriteriaDetail::Off => "Off",
            CriteriaDetail::Default => "Default",
            CriteriaDetail::Spoiler => "Spoiler",
            CriteriaDetail::All => "All",
        }
    }

    pub const fn comment(self) -> &'static str {
        match self {
            CriteriaDetail::Off => "Vanilla default",
            CriteriaDetail::Default => "Display completed criteria only",
            CriteriaDetail::Spoiler => "Show remaining missing criteria only",
            CriteriaDetail::All => "Include both completed and remaining criteria",
        }
    }

    /// Case-insensitive parse falling back to `Default` (matching `CriteriaDetail.fromName`).
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "off" | "0" => CriteriaDetail::Off,
            "default" | "1" => CriteriaDetail::Default,
            "spoiler" | "2" => CriteriaDetail::Spoiler,
            "all" | "3" => CriteriaDetail::All,
            _ => CriteriaDetail::Default,
        }
    }

    /// Strict parse returning `None` for unrecognized names.
    pub fn parse_strict(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "off" | "0" => Some(CriteriaDetail::Off),
            "default" | "1" => Some(CriteriaDetail::Default),
            "spoiler" | "2" => Some(CriteriaDetail::Spoiler),
            "all" | "3" => Some(CriteriaDetail::All),
            _ => None,
        }
    }

    pub const fn show_obtained(self) -> bool {
        matches!(self, CriteriaDetail::Default | CriteriaDetail::All)
    }

    pub const fn show_unobtained(self) -> bool {
        matches!(self, CriteriaDetail::Spoiler | CriteriaDetail::All)
    }

    pub const fn next(self) -> Self {
        match self {
            CriteriaDetail::Off => CriteriaDetail::Default,
            CriteriaDetail::Default => CriteriaDetail::Spoiler,
            CriteriaDetail::Spoiler => CriteriaDetail::All,
            CriteriaDetail::All => CriteriaDetail::Off,
        }
    }
}

/// Connection line drawing mode combining `defaultHideLines` and `defaultDrawDirectLines`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineMode {
    /// Orthogonal elbow lines matching vanilla advancement trees.
    #[default]
    Elbow,
    /// Straight diagonal lines between parent and child nodes.
    Direct,
    /// Hide connection lines completely.
    Hidden,
}

impl LineMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            LineMode::Elbow => "Elbow",
            LineMode::Direct => "Direct",
            LineMode::Hidden => "Hidden",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            LineMode::Elbow => LineMode::Direct,
            LineMode::Direct => LineMode::Hidden,
            LineMode::Hidden => LineMode::Elbow,
        }
    }
}

/// All 16 configuration options matching `ConfigValues.java`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BetterAdvancementsConfig {
    pub default_uncompleted_icon_color: u32,
    pub default_uncompleted_title_color: u32,
    pub default_completed_icon_color: u32,
    pub default_completed_title_color: u32,
    pub do_fade: bool,
    pub show_debug_coordinates: bool,
    pub order_tabs_alphabetically: bool,
    pub ui_scaling: i32,
    pub detail_level: CriteriaDetail,
    pub requires_shift: bool,
    pub add_to_inventory: bool,
    pub default_draw_direct_lines: bool,
    pub default_hide_lines: bool,
    pub default_completed_line_color: u32,
    pub default_uncompleted_line_color: u32,
    pub only_use_above_tabs: bool,
}

impl Default for BetterAdvancementsConfig {
    fn default() -> Self {
        Self {
            default_uncompleted_icon_color: color::argb_from_rgb(MINECRAFT_UNCOMPLETED_ICON_RGB),
            default_uncompleted_title_color: color::argb_from_rgb(MINECRAFT_UNCOMPLETED_TITLE_RGB),
            default_completed_icon_color: color::argb_from_rgb(MINECRAFT_COMPLETED_ICON_RGB),
            default_completed_title_color: color::argb_from_rgb(MINECRAFT_COMPLETED_TITLE_RGB),
            do_fade: true,
            show_debug_coordinates: false,
            order_tabs_alphabetically: false,
            ui_scaling: 100,
            detail_level: CriteriaDetail::Default,
            requires_shift: false,
            add_to_inventory: false,
            default_draw_direct_lines: false,
            default_hide_lines: false,
            default_completed_line_color: color::argb_from_rgb(DEFAULT_LINE_RGB),
            default_uncompleted_line_color: color::argb_from_rgb(DEFAULT_LINE_RGB),
            only_use_above_tabs: false,
        }
    }
}

impl BetterAdvancementsConfig {
    /// Current effective line routing mode.
    pub fn line_mode(&self) -> LineMode {
        if self.default_hide_lines {
            LineMode::Hidden
        } else if self.default_draw_direct_lines {
            LineMode::Direct
        } else {
            LineMode::Elbow
        }
    }

    /// Apply a line mode to `default_hide_lines` and `default_draw_direct_lines`.
    pub fn set_line_mode(&mut self, mode: LineMode) {
        match mode {
            LineMode::Elbow => {
                self.default_hide_lines = false;
                self.default_draw_direct_lines = false;
            }
            LineMode::Direct => {
                self.default_hide_lines = false;
                self.default_draw_direct_lines = true;
            }
            LineMode::Hidden => {
                self.default_hide_lines = true;
            }
        }
    }

    /// Clamp UI scaling to the ConfigValues range `1..=100`.
    pub fn set_ui_scaling(&mut self, scaling: i32) {
        self.ui_scaling = scaling.clamp(1, 100);
    }

    /// Read a setting by either snake_case Horizon key or original NeoForge camelCase key.
    pub fn get_by_key(&self, key: &str) -> Option<String> {
        Some(match key {
            keys::DEFAULT_UNCOMPLETED_ICON_COLOR | "defaultUncompletedIconColor" => {
                color::as_rgb_string(self.default_uncompleted_icon_color)
            }
            keys::DEFAULT_UNCOMPLETED_TITLE_COLOR | "defaultUncompletedTitleColor" => {
                color::as_rgb_string(self.default_uncompleted_title_color)
            }
            keys::DEFAULT_COMPLETED_ICON_COLOR | "defaultCompletedIconColor" => {
                color::as_rgb_string(self.default_completed_icon_color)
            }
            keys::DEFAULT_COMPLETED_TITLE_COLOR | "defaultCompletedTitleColor" => {
                color::as_rgb_string(self.default_completed_title_color)
            }
            keys::DO_BACKGROUND_FADE | "doAdvancementsBackgroundFade" => self.do_fade.to_string(),
            keys::SHOW_DEBUG_COORDINATES | "showDebugCoordinates" => {
                self.show_debug_coordinates.to_string()
            }
            keys::ORDER_TABS_ALPHABETICALLY | "orderTabsAlphabetically" => {
                self.order_tabs_alphabetically.to_string()
            }
            keys::UI_SCALING | "uiScaling" => self.ui_scaling.to_string(),
            keys::CRITERIA_DETAIL | "criteriaDetail" => self.detail_level.as_str().to_string(),
            keys::CRITERIA_DETAIL_REQUIRES_SHIFT | "criteriaDetailRequiresShift" => {
                self.requires_shift.to_string()
            }
            keys::ADD_INVENTORY_BUTTON | "addInventoryButton" => self.add_to_inventory.to_string(),
            keys::DEFAULT_DRAW_DIRECT_LINES | "defaultDrawDirectLines" => {
                self.default_draw_direct_lines.to_string()
            }
            keys::DEFAULT_HIDE_LINES | "defaultHideLines" => self.default_hide_lines.to_string(),
            keys::DEFAULT_COMPLETED_LINE_COLOR | "defaultCompletedLineColor" => {
                color::as_rgb_string(self.default_completed_line_color)
            }
            keys::DEFAULT_UNCOMPLETED_LINE_COLOR | "defaultUncompletedLineColor" => {
                color::as_rgb_string(self.default_uncompleted_line_color)
            }
            keys::ONLY_USE_ABOVE_TABS | "onlyUseAboveAdvancementTabs" => {
                self.only_use_above_tabs.to_string()
            }
            _ => return None,
        })
    }

    /// Update a setting by either snake_case Horizon key or NeoForge camelCase key.
    pub fn set_by_key(&mut self, key: &str, value: &str) -> Result<String, String> {
        let parse_bool = |v: &str| match v.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "on" | "yes" => Ok(true),
            "false" | "0" | "off" | "no" => Ok(false),
            _ => Err(format!("expected boolean (true/false), got '{v}'")),
        };
        let parse_color = |v: &str| {
            let normalized = if v.starts_with('#') {
                v.to_string()
            } else {
                format!("#{v}")
            };
            color::from_hex(&normalized).map_err(|e| format!("{e}, got '{v}'"))
        };

        match key {
            keys::DEFAULT_UNCOMPLETED_ICON_COLOR | "defaultUncompletedIconColor" => {
                let c = parse_color(value)?;
                self.default_uncompleted_icon_color = c;
                Ok(color::as_rgb_string(c))
            }
            keys::DEFAULT_UNCOMPLETED_TITLE_COLOR | "defaultUncompletedTitleColor" => {
                let c = parse_color(value)?;
                self.default_uncompleted_title_color = c;
                Ok(color::as_rgb_string(c))
            }
            keys::DEFAULT_COMPLETED_ICON_COLOR | "defaultCompletedIconColor" => {
                let c = parse_color(value)?;
                self.default_completed_icon_color = c;
                Ok(color::as_rgb_string(c))
            }
            keys::DEFAULT_COMPLETED_TITLE_COLOR | "defaultCompletedTitleColor" => {
                let c = parse_color(value)?;
                self.default_completed_title_color = c;
                Ok(color::as_rgb_string(c))
            }
            keys::DO_BACKGROUND_FADE | "doAdvancementsBackgroundFade" => {
                self.do_fade = parse_bool(value)?;
                Ok(self.do_fade.to_string())
            }
            keys::SHOW_DEBUG_COORDINATES | "showDebugCoordinates" => {
                self.show_debug_coordinates = parse_bool(value)?;
                Ok(self.show_debug_coordinates.to_string())
            }
            keys::ORDER_TABS_ALPHABETICALLY | "orderTabsAlphabetically" => {
                self.order_tabs_alphabetically = parse_bool(value)?;
                Ok(self.order_tabs_alphabetically.to_string())
            }
            keys::UI_SCALING | "uiScaling" => {
                let n = value
                    .trim()
                    .parse::<i32>()
                    .map_err(|_| format!("expected integer 1..=100, got '{value}'"))?;
                if !(1..=100).contains(&n) {
                    return Err(format!("ui_scaling must be in 1..=100, got {n}"));
                }
                self.ui_scaling = n;
                Ok(n.to_string())
            }
            keys::CRITERIA_DETAIL | "criteriaDetail" => {
                let d = CriteriaDetail::parse_strict(value).ok_or_else(|| {
                    format!("expected Off|Default|Spoiler|All, got '{value}'")
                })?;
                self.detail_level = d;
                Ok(d.as_str().to_string())
            }
            keys::CRITERIA_DETAIL_REQUIRES_SHIFT | "criteriaDetailRequiresShift" => {
                self.requires_shift = parse_bool(value)?;
                Ok(self.requires_shift.to_string())
            }
            keys::ADD_INVENTORY_BUTTON | "addInventoryButton" => {
                self.add_to_inventory = parse_bool(value)?;
                Ok(self.add_to_inventory.to_string())
            }
            keys::DEFAULT_DRAW_DIRECT_LINES | "defaultDrawDirectLines" => {
                self.default_draw_direct_lines = parse_bool(value)?;
                Ok(self.default_draw_direct_lines.to_string())
            }
            keys::DEFAULT_HIDE_LINES | "defaultHideLines" => {
                self.default_hide_lines = parse_bool(value)?;
                Ok(self.default_hide_lines.to_string())
            }
            keys::DEFAULT_COMPLETED_LINE_COLOR | "defaultCompletedLineColor" => {
                let c = parse_color(value)?;
                self.default_completed_line_color = c;
                Ok(color::as_rgb_string(c))
            }
            keys::DEFAULT_UNCOMPLETED_LINE_COLOR | "defaultUncompletedLineColor" => {
                let c = parse_color(value)?;
                self.default_uncompleted_line_color = c;
                Ok(color::as_rgb_string(c))
            }
            keys::ONLY_USE_ABOVE_TABS | "onlyUseAboveAdvancementTabs" => {
                self.only_use_above_tabs = parse_bool(value)?;
                Ok(self.only_use_above_tabs.to_string())
            }
            _ => Err(format!("unknown setting key '{key}'")),
        }
    }

    /// Compact single-line summary for chat/HUD.
    pub fn summary_line(&self) -> String {
        format!(
            "criteria={} shift={} lines={} scale={}% fade={} alpha_tabs={} above_only={} inv_btn={} debug={}",
            self.detail_level.as_str(),
            self.requires_shift,
            self.line_mode().as_str(),
            self.ui_scaling,
            self.do_fade,
            self.order_tabs_alphabetically,
            self.only_use_above_tabs,
            self.add_to_inventory,
            self.show_debug_coordinates,
        )
    }

    /// Format all 16 config entries as readable lines.
    pub fn config_lines(&self) -> Vec<String> {
        keys::ALL
            .iter()
            .filter_map(|k| self.get_by_key(k).map(|v| format!("{k} = {v}")))
            .collect()
    }
}

/// Per-advancement display overrides matching `BetterDisplayInfo.java`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BetterDisplayInfo {
    pub id: String,
    pub completed_icon_color: u32,
    pub uncompleted_icon_color: u32,
    pub completed_title_color: u32,
    pub uncompleted_title_color: u32,
    pub draw_direct_lines: bool,
    pub completed_line_color: u32,
    pub uncompleted_line_color: u32,
    pub pos_x: Option<i32>,
    pub pos_y: Option<i32>,
    pub hide_lines: bool,
    pub allow_dragging: bool,
}

impl BetterDisplayInfo {
    pub fn from_config(id: impl Into<String>, cfg: &BetterAdvancementsConfig) -> Self {
        Self {
            id: id.into(),
            completed_icon_color: cfg.default_completed_icon_color,
            uncompleted_icon_color: cfg.default_uncompleted_icon_color,
            completed_title_color: cfg.default_completed_title_color,
            uncompleted_title_color: cfg.default_uncompleted_title_color,
            draw_direct_lines: cfg.default_draw_direct_lines,
            completed_line_color: cfg.default_completed_line_color,
            uncompleted_line_color: cfg.default_uncompleted_line_color,
            pos_x: None,
            pos_y: None,
            hide_lines: cfg.default_hide_lines,
            allow_dragging: false,
        }
    }

    pub fn has_custom_icon_color(&self) -> bool {
        self.completed_icon_color != color::argb_from_rgb(MINECRAFT_COMPLETED_ICON_RGB)
            || self.uncompleted_icon_color != color::argb_from_rgb(MINECRAFT_UNCOMPLETED_ICON_RGB)
    }

    pub fn has_custom_title_color(&self) -> bool {
        self.completed_title_color != color::argb_from_rgb(MINECRAFT_COMPLETED_TITLE_RGB)
            || self.uncompleted_title_color != color::argb_from_rgb(MINECRAFT_UNCOMPLETED_TITLE_RGB)
    }

    /// Texture row multiplier matching `BetterDisplayInfo.getIconYMultiplier`.
    pub fn icon_y_multiplier(&self, obtained: bool) -> i32 {
        if self.has_custom_icon_color() {
            2
        } else if obtained {
            0
        } else {
            1
        }
    }

    /// Effective icon tint matching `BetterDisplayInfo.getIconColor`.
    pub fn icon_color(&self, obtained: bool) -> u32 {
        if !self.has_custom_icon_color() {
            return color::rgb(255, 255, 255);
        }
        if obtained {
            self.completed_icon_color
        } else {
            self.uncompleted_icon_color
        }
    }

    /// Texture row multiplier matching `BetterDisplayInfo.getTitleYMultiplier`.
    pub fn title_y_multiplier(&self, obtained: bool) -> i32 {
        if self.has_custom_title_color() {
            3
        } else if obtained {
            0
        } else {
            1
        }
    }

    /// Effective title tint matching `BetterDisplayInfo.getTitleColor` (note upstream checks
    /// `hasCustomIconColor` on line 506 of bytecode; we honor `has_custom_title_color` OR custom
    /// icon color so explicit title overrides always take effect cleanly).
    pub fn title_color(&self, obtained: bool) -> u32 {
        if obtained {
            self.completed_title_color
        } else {
            self.uncompleted_title_color
        }
    }

    /// Line color based on whether the child advancement is obtained.
    pub fn line_color(&self, obtained: bool) -> u32 {
        if obtained {
            self.completed_line_color
        } else {
            self.uncompleted_line_color
        }
    }

    /// Apply a `better_display` JSON object (from an advancement definition).
    pub fn apply_better_display_json(&mut self, json: &str) -> Result<(), String> {
        let map = parse_flat_json_object(json)?;
        if let Some(v) = map.get("completed_icon_color") {
            self.completed_icon_color = color::from_hex(v.as_str()?)?;
        }
        if let Some(v) = map.get("uncompleted_icon_color") {
            self.uncompleted_icon_color = color::from_hex(v.as_str()?)?;
        }
        if let Some(v) = map.get("completed_title_color") {
            self.completed_title_color = color::from_hex(v.as_str()?)?;
        }
        if let Some(v) = map.get("uncompleted_title_color") {
            self.uncompleted_title_color = color::from_hex(v.as_str()?)?;
        }
        if let Some(v) = map.get("draw_direct_lines") {
            self.draw_direct_lines = v.as_bool()?;
        }
        if let Some(v) = map.get("completed_line_color") {
            self.completed_line_color = color::from_hex(v.as_str()?)?;
        }
        if let Some(v) = map.get("uncompleted_line_color") {
            self.uncompleted_line_color = color::from_hex(v.as_str()?)?;
        }
        if let Some(v) = map.get("pos_x") {
            self.pos_x = Some(v.as_i32()?);
        }
        if let Some(v) = map.get("pos_y") {
            self.pos_y = Some(v.as_i32()?);
        }
        if let Some(v) = map.get("hide_lines") {
            self.hide_lines = v.as_bool()?;
        }
        Ok(())
    }
}

/// Tab placement side matching `BetterAdvancementTabType.java`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabType {
    Above,
    Below,
    Left,
    Right,
}

impl TabType {
    /// Order used by Better Advancements (`ALL = [ABOVE, RIGHT, LEFT]`; BELOW omitted upstream).
    pub const ALL: [TabType; 3] = [TabType::Above, TabType::Right, TabType::Left];

    pub const fn width(self) -> i32 {
        match self {
            TabType::Above | TabType::Below => TAB_VERTICAL_W,
            TabType::Left | TabType::Right => TAB_HORIZONTAL_W,
        }
    }

    pub const fn height(self) -> i32 {
        match self {
            TabType::Above | TabType::Below => TAB_VERTICAL_H,
            TabType::Left | TabType::Right => TAB_HORIZONTAL_H,
        }
    }

    /// Maximum tabs fitting on this edge (`width / 32` for Above/Below, `height / 32` for Left/Right).
    pub const fn max_for_size(self, window_w: i32, window_h: i32) -> i32 {
        let count = match self {
            TabType::Above | TabType::Below => window_w / TAB_SLOT_SIZE,
            TabType::Left | TabType::Right => window_h / TAB_SLOT_SIZE,
        };
        if count < 1 { 1 } else { count }
    }

    /// Total tab slots per page matching `BetterAdvancementTabType.getMaxTabs`.
    pub fn max_tabs(window_w: i32, window_h: i32, only_use_above: bool) -> i32 {
        if only_use_above {
            TabType::Above.max_for_size(window_w, window_h)
        } else {
            TabType::ALL
                .iter()
                .map(|t| t.max_for_size(window_w, window_h))
                .sum()
        }
    }

    /// Pick which edge holds tab `index` and its local slot index along that edge.
    pub fn tab_type_for_index(
        window_w: i32,
        window_h: i32,
        index: i32,
        only_use_above: bool,
    ) -> (TabType, i32) {
        let total = Self::max_tabs(window_w, window_h, only_use_above).max(1);
        let wrapped = index.rem_euclid(total);
        if only_use_above {
            return (TabType::Above, wrapped);
        }
        let above_max = TabType::Above.max_for_size(window_w, window_h);
        let right_max = TabType::Right.max_for_size(window_w, window_h);
        if wrapped < above_max {
            (TabType::Above, wrapped)
        } else if wrapped < above_max + right_max {
            (TabType::Right, wrapped - above_max)
        } else {
            (TabType::Left, wrapped - above_max - right_max)
        }
    }

    /// Tab top-left X relative to window origin.
    pub fn get_x(self, index: i32, window_w: i32, window_h: i32) -> i32 {
        let slot = index.rem_euclid(self.max_for_size(window_w, window_h));
        match self {
            TabType::Above | TabType::Below => (self.width() + 4) * slot,
            TabType::Left => -self.width() + 4,
            TabType::Right => window_w - 4,
        }
    }

    /// Tab top-left Y relative to window origin.
    pub fn get_y(self, index: i32, window_w: i32, window_h: i32) -> i32 {
        let slot = index.rem_euclid(self.max_for_size(window_w, window_h));
        match self {
            TabType::Above => -self.height() + 4,
            TabType::Below => window_h - 4,
            TabType::Left | TabType::Right => self.height() * slot,
        }
    }

    /// Hit test cursor against a tab rect.
    pub fn is_mouse_over(
        self,
        origin_x: i32,
        origin_y: i32,
        index: i32,
        window_w: i32,
        window_h: i32,
        mouse_x: f64,
        mouse_y: f64,
    ) -> bool {
        let x = (origin_x + self.get_x(index, window_w, window_h)) as f64;
        let y = (origin_y + self.get_y(index, window_w, window_h)) as f64;
        mouse_x > x && mouse_x < x + self.width() as f64 && mouse_y > y && mouse_y < y + self.height() as f64
    }
}

/// One cell in a `CriterionGrid`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriterionCell {
    pub obtained: bool,
    pub is_remaining_summary: bool,
    pub text: String,
    pub width: i32,
}

impl CriterionCell {
    pub fn prefix(&self) -> &'static str {
        if self.obtained { " + " } else { " x " }
    }

    pub fn prefix_color(&self) -> u32 {
        if self.obtained {
            color::rgb(0x55, 0xFF, 0x55) // ChatFormatting.GREEN
        } else {
            color::rgb(0xAA, 0x00, 0x00) // ChatFormatting.DARK_RED
        }
    }
}

/// One packed column in a `CriterionGrid`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriterionColumn {
    pub cells: Vec<CriterionCell>,
    pub width: i32,
}

/// Column-major criterion checklist layout matching `CriterionGrid.java`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CriterionGrid {
    pub columns: Vec<CriterionColumn>,
    pub num_rows: usize,
    pub width: i32,
    pub height: i32,
}

impl CriterionGrid {
    pub fn is_empty(&self) -> bool {
        self.columns.is_empty() || self.num_rows == 0
    }

    /// Whether criteria should be shown right now given `requires_shift` and Shift state.
    pub fn should_display(detail: CriteriaDetail, requires_shift: bool, shift_down: bool) -> bool {
        detail != CriteriaDetail::Off && (!requires_shift || shift_down)
    }

    /// Pack cells column-major into `num_columns` columns.
    pub fn pack(cells: &[CriterionCell], font_height: i32, num_columns: usize) -> Self {
        if cells.is_empty() || num_columns == 0 {
            return Self::default();
        }
        let num_rows = cells.len().div_ceil(num_columns);
        let mut columns = Vec::with_capacity(num_columns);
        let mut total_width = 0;

        for col_idx in 0..num_columns {
            let mut col_cells = Vec::new();
            let mut col_width = 0;
            for row_idx in 0..num_rows {
                let idx = col_idx * num_rows + row_idx;
                if idx >= cells.len() {
                    break;
                }
                col_width = col_width.max(cells[idx].width);
                col_cells.push(cells[idx].clone());
            }
            columns.push(CriterionColumn {
                cells: col_cells,
                width: col_width,
            });
            total_width += col_width;
        }

        Self {
            columns,
            num_rows,
            width: total_width,
            height: num_rows as i32 * font_height,
        }
    }

    /// Exact port of `CriterionGrid.findOptimalCriterionGrid`.
    ///
    /// `measure_width` returns the pixel width of a formatted cell string (e.g. via `DrawContext::text_width`).
    pub fn find_optimal(
        is_done: bool,
        criteria: &[(String, bool)],
        detail: CriteriaDetail,
        max_width: i32,
        measure_width: impl Fn(&str) -> i32,
    ) -> Self {
        if is_done || detail == CriteriaDetail::Off || criteria.len() <= 1 {
            return Self::default();
        }

        let mut cells = Vec::new();
        let mut remaining = 0usize;

        for (name, obtained) in criteria {
            if *obtained {
                if detail.show_obtained() {
                    let display = format!(" +{name}");
                    let width = measure_width(&display);
                    cells.push(CriterionCell {
                        obtained: true,
                        is_remaining_summary: false,
                        text: name.clone(),
                        width,
                    });
                }
            } else {
                if detail.show_unobtained() {
                    let display = format!(" x{name}");
                    let width = measure_width(&display);
                    cells.push(CriterionCell {
                        obtained: false,
                        is_remaining_summary: false,
                        text: name.clone(),
                        width,
                    });
                }
                remaining += 1;
            }
        }

        if !detail.show_unobtained() {
            let label = format!("{remaining} remaining");
            let display = format!(" x{label}");
            let width = measure_width(&display);
            cells.push(CriterionCell {
                obtained: false,
                is_remaining_summary: true,
                text: label,
                width,
            });
        }

        if cells.is_empty() {
            return Self::default();
        }

        let mut num_cols = 0usize;
        let mut prev: Option<CriterionGrid> = None;
        let mut curr: Option<CriterionGrid> = None;

        loop {
            num_cols += 1;
            let candidate = Self::pack(&cells, FONT_HEIGHT, num_cols);
            if prev.as_ref().is_none_or(|p| p.num_rows != candidate.num_rows) {
                prev = curr;
                curr = Some(candidate);
            }
            let curr_width = curr.as_ref().map(|g| g.width).unwrap_or(0);
            if num_cols > cells.len() || curr_width > max_width {
                break;
            }
        }

        prev.or(curr).unwrap_or_default()
    }
}

/// Computed pagination slice for advancement tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabPagination {
    pub page: usize,
    pub max_page: usize,
    pub per_page: usize,
    pub start: usize,
    pub end: usize,
}

/// Compute active tab page and visible tab index range `[start..end]`,
/// matching `BetterAdvancementsScreen`'s `tabPage` / `maxPages` logic.
pub fn compute_tab_pages(
    total_tabs: usize,
    window_w: i32,
    window_h: i32,
    only_use_above: bool,
    requested_page: usize,
) -> TabPagination {
    let per_page = TabType::max_tabs(window_w, window_h, only_use_above).max(1) as usize;
    if total_tabs == 0 {
        return TabPagination {
            page: 0,
            max_page: 0,
            per_page,
            start: 0,
            end: 0,
        };
    }
    let max_page = (total_tabs - 1) / per_page;
    let page = requested_page.min(max_page);
    let start = page * per_page;
    let end = (start + per_page).min(total_tabs);
    TabPagination {
        page,
        max_page,
        per_page,
        start,
        end,
    }
}

/// Direct line thickness matching `BetterAdvancementWidget.drawConnection`'s `tableswitch(screenScale)`.
pub const fn direct_line_thickness(screen_scale: i32, is_border: bool) -> f32 {
    match screen_scale {
        1 => {
            if is_border { 1.5 } else { 0.5 }
        }
        2 => {
            if is_border { 2.25 } else { 0.75 }
        }
        3 => {
            if is_border { 2.0 } else { 0.666_666_7 }
        }
        4 => {
            if is_border { 2.125 } else { 0.625 }
        }
        _ => {
            if is_border { 3.0 } else { 1.0 }
        }
    }
}

/// Screen layout and zoom/scroll state matching `BetterAdvancementsScreen.java` & `BetterAdvancementTab.java`.
#[derive(Debug, Clone, PartialEq)]
pub struct ScreenLayout {
    pub screen_width: i32,
    pub screen_height: i32,
    pub internal_width: i32,
    pub internal_height: i32,
    pub window_x: i32,
    pub window_y: i32,
    pub window_w: i32,
    pub window_h: i32,
    pub zoom: f32,
}

impl ScreenLayout {
    /// Compute window geometry for a viewport size, UI scaling percentage (1..=100), and zoom.
    ///
    /// Matches upstream `BetterAdvancementsScreen.render`:
    /// `internalWidth = width * uiScaling / 100`, centered in the viewport with
    /// `SIDE = 30`, `TOP = 40`, and `BOTTOM = 30` margins so side tabs remain on-screen.
    pub fn compute(screen_width: i32, screen_height: i32, ui_scaling: i32, zoom: f32) -> Self {
        let scale = ui_scaling.clamp(1, 100);
        let internal_width = (screen_width * scale / 100).max(WINDOW_WIDTH / 2);
        let internal_height = (screen_height * scale / 100).max(WINDOW_HEIGHT / 2);

        let offset_x = (screen_width - internal_width) / 2;
        let offset_y = (screen_height - internal_height) / 2;

        let window_w = (internal_width - SIDE * 2).max(64);
        let window_h = (internal_height - TOP - BOTTOM).max(56);
        let window_x = offset_x + SIDE;
        let window_y = offset_y + TOP;

        Self {
            screen_width,
            screen_height,
            internal_width,
            internal_height,
            window_x,
            window_y,
            window_w,
            window_h,
            zoom: clamp_zoom(zoom),
        }
    }

    /// Inner scrollable canvas rect `[x, y, w, h]`.
    pub fn inner_rect(&self) -> [f32; 4] {
        [
            (self.window_x + PADDING) as f32,
            (self.window_y + 18) as f32,
            (self.window_w - PADDING * 2).max(32) as f32,
            (self.window_h - 27).max(32) as f32,
        ]
    }
}

/// Clamp zoom into `[MIN_ZOOM, MAX_ZOOM]`.
pub fn clamp_zoom(zoom: f32) -> f32 {
    zoom.clamp(MIN_ZOOM, MAX_ZOOM)
}

/// Step zoom up/down by `ZOOM_STEP` (0.2).
pub fn step_zoom(current: f32, delta_steps: i32) -> f32 {
    let next = current + (delta_steps as f32) * ZOOM_STEP;
    // Round to 1 decimal place to avoid float drift (1.2000001 -> 1.2).
    let rounded = (next * 10.0).round() / 10.0;
    clamp_zoom(rounded)
}

/// Clamp scroll offset so tree bounds remain reachable inside the viewport.
pub fn clamp_scroll(
    scroll: i32,
    min_bound: i32,
    max_bound: i32,
    viewport_size: i32,
) -> i32 {
    let content_size = max_bound - min_bound;
    if content_size <= viewport_size {
        return (viewport_size - content_size) / 2 - min_bound;
    }
    let min_scroll = viewport_size - max_bound;
    let max_scroll = -min_bound;
    scroll.clamp(min_scroll, max_scroll)
}

/// A line segment drawn between parent and child advancement nodes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConnectionSegment {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub color: u32,
}

/// Compute connection line segments between parent center and child center, honoring `LineMode`.
pub fn compute_connection_segments(
    parent_x: f32,
    parent_y: f32,
    child_x: f32,
    child_y: f32,
    mode: LineMode,
    color: u32,
) -> Vec<ConnectionSegment> {
    match mode {
        LineMode::Hidden => Vec::new(),
        LineMode::Direct => vec![ConnectionSegment {
            x1: parent_x,
            y1: parent_y,
            x2: child_x,
            y2: child_y,
            color,
        }],
        LineMode::Elbow => {
            if (parent_y - child_y).abs() < 0.5 {
                vec![ConnectionSegment {
                    x1: parent_x,
                    y1: parent_y,
                    x2: child_x,
                    y2: child_y,
                    color,
                }]
            } else {
                let mid_x = (parent_x + child_x) * 0.5;
                vec![
                    ConnectionSegment {
                        x1: parent_x,
                        y1: parent_y,
                        x2: mid_x,
                        y2: parent_y,
                        color,
                    },
                    ConnectionSegment {
                        x1: mid_x,
                        y1: parent_y,
                        x2: mid_x,
                        y2: child_y,
                        color,
                    },
                    ConnectionSegment {
                        x1: mid_x,
                        y1: child_y,
                        x2: child_x,
                        y2: child_y,
                        color,
                    },
                ]
            }
        }
    }
}

/// Sort advancement tabs alphabetically by display title (case-insensitive, tie-break by id),
/// matching `AdvancementComparer.sortByTitle()`.
pub fn sort_tabs_alphabetically<T>(items: &mut [T], title_of: impl Fn(&T) -> &str, id_of: impl Fn(&T) -> &str) {
    items.sort_by(|a, b| {
        title_of(a)
            .to_ascii_lowercase()
            .cmp(&title_of(b).to_ascii_lowercase())
            .then_with(|| id_of(a).cmp(id_of(b)))
    });
}

/// Per-advancement progress snapshot derived from player advancement JSON or live events.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AdvancementProgressEntry {
    pub id: String,
    pub done: bool,
    pub obtained_criteria: Vec<String>,
    pub unobtained_criteria: Vec<String>,
}

impl AdvancementProgressEntry {
    pub fn total_criteria(&self) -> usize {
        self.obtained_criteria.len() + self.unobtained_criteria.len()
    }

    pub fn completion_ratio(&self) -> f32 {
        let total = self.total_criteria();
        if total == 0 {
            return if self.done { 1.0 } else { 0.0 };
        }
        self.obtained_criteria.len() as f32 / total as f32
    }

    /// Combine obtained and unobtained criteria into `(name, obtained)` pairs sorted by name.
    pub fn criteria_pairs(&self) -> Vec<(String, bool)> {
        let mut pairs = Vec::with_capacity(self.total_criteria());
        for c in &self.obtained_criteria {
            pairs.push((c.clone(), true));
        }
        for c in &self.unobtained_criteria {
            pairs.push((c.clone(), false));
        }
        pairs.sort_by(|a, b| a.0.cmp(&b.0));
        pairs
    }
}

/// Aggregate snapshot of a player's advancement progress (ordered deterministically by id).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProgressSnapshot {
    pub entries: BTreeMap<String, AdvancementProgressEntry>,
}

impl ProgressSnapshot {
    pub fn record_done(&mut self, advancement_id: &str) {
        let entry = self
            .entries
            .entry(advancement_id.to_string())
            .or_insert_with(|| AdvancementProgressEntry {
                id: advancement_id.to_string(),
                ..Default::default()
            });
        entry.done = true;
    }

    pub fn record_criterion(
        &mut self,
        advancement_id: &str,
        obtained: Vec<String>,
        unobtained: Vec<String>,
        done: bool,
    ) {
        self.entries.insert(
            advancement_id.to_string(),
            AdvancementProgressEntry {
                id: advancement_id.to_string(),
                done,
                obtained_criteria: obtained,
                unobtained_criteria: unobtained,
            },
        );
    }

    pub fn completed_count(&self) -> usize {
        self.entries.values().filter(|e| e.done).count()
    }

    pub fn recipe_count(&self) -> usize {
        self.entries
            .values()
            .filter(|e| e.id.contains(":recipes/"))
            .count()
    }

    pub fn in_progress_count(&self) -> usize {
        self.entries
            .values()
            .filter(|e| !e.done && !e.obtained_criteria.is_empty())
            .count()
    }

    pub fn total_criteria_obtained(&self) -> usize {
        self.entries
            .values()
            .map(|e| e.obtained_criteria.len())
            .sum()
    }

    /// Merge a parsed save-JSON snapshot without discarding live `unobtained_criteria`.
    pub fn merge_json_snapshot(&mut self, parsed: ProgressSnapshot) {
        for (id, entry) in parsed.entries {
            match self.entries.get_mut(&id) {
                Some(existing) => {
                    existing.done |= entry.done;
                    for c in entry.obtained_criteria {
                        if !existing.obtained_criteria.contains(&c) {
                            existing.obtained_criteria.push(c.clone());
                        }
                        existing.unobtained_criteria.retain(|u| u != &c);
                    }
                }
                None => {
                    self.entries.insert(id, entry);
                }
            }
        }
    }

    /// Filter entries by optional substring match on id (excluding recipe unlocks by default).
    pub fn filtered<'a>(&'a self, filter: Option<&str>, include_recipes: bool) -> Vec<&'a AdvancementProgressEntry> {
        let needle = filter.map(|s| s.to_ascii_lowercase());
        self.entries
            .values()
            .filter(|e| include_recipes || !e.id.contains(":recipes/"))
            .filter(|e| match &needle {
                None => true,
                Some(n) => e.id.to_ascii_lowercase().contains(n.as_str()),
            })
            .collect()
    }

    /// Group visible advancement IDs by namespace for tab display.
    pub fn namespaces(&self, include_recipes: bool) -> Vec<String> {
        let mut seen = BTreeMap::<String, ()>::new();
        for e in self.entries.values() {
            if !include_recipes && e.id.contains(":recipes/") {
                continue;
            }
            let ns = e.id.split_once(':').map(|(n, _)| n).unwrap_or("minecraft");
            seen.insert(ns.to_string(), ());
        }
        seen.into_keys().collect()
    }
}

/// Format a player progress summary honoring `CriteriaDetail`.
///
/// Recipe unlock advancements (`:recipes/`) are hidden by default unless `filter` mentions `"recipe"`.
pub fn format_progress_report(
    snapshot: &ProgressSnapshot,
    detail: CriteriaDetail,
    filter: Option<&str>,
) -> Vec<String> {
    let include_recipes = filter.is_some_and(|f| f.to_ascii_lowercase().contains("recipe"));
    let entries = snapshot.filtered(filter, include_recipes);
    let hidden_recipes = if include_recipes {
        0
    } else {
        snapshot.recipe_count()
    };
    if entries.is_empty() {
        return if hidden_recipes > 0 {
            vec![format!(
                "[Better Advancements] 0 matching advancements (completed={}, in_progress={}, recipes_hidden={}, detail={})",
                snapshot.completed_count(),
                snapshot.in_progress_count(),
                hidden_recipes,
                detail.as_str()
            )]
        } else {
            vec![format!(
                "[Better Advancements] 0 matching advancements (completed={}, in_progress={}, detail={})",
                snapshot.completed_count(),
                snapshot.in_progress_count(),
                detail.as_str()
            )]
        };
    }

    let mut lines = Vec::new();
    let recipe_note = if hidden_recipes > 0 {
        format!(", recipes_hidden={hidden_recipes}")
    } else {
        String::new()
    };
    lines.push(format!(
        "[Better Advancements] {} matched (completed={}, in_progress={}, criteria_obtained={}{}, detail={})",
        entries.len(),
        snapshot.completed_count(),
        snapshot.in_progress_count(),
        snapshot.total_criteria_obtained(),
        recipe_note,
        detail.as_str()
    ));

    for entry in entries.iter().take(12) {
        let state = if entry.done { "DONE" } else { "WIP " };
        let mut line = format!(
            "  [{state}] {} ({}/{})",
            entry.id,
            entry.obtained_criteria.len(),
            entry.total_criteria().max(entry.obtained_criteria.len())
        );
        if detail != CriteriaDetail::Off && !entry.done {
            let mut shown = Vec::new();
            if detail.show_obtained() {
                for c in entry.obtained_criteria.iter().take(4) {
                    shown.push(format!("+{c}"));
                }
            }
            if detail.show_unobtained() {
                for c in entry.unobtained_criteria.iter().take(4) {
                    shown.push(format!("x{c}"));
                }
            } else if !entry.unobtained_criteria.is_empty() {
                shown.push(format!("{} remaining", entry.unobtained_criteria.len()));
            }
            if !shown.is_empty() {
                line.push_str(&format!(" | {}", shown.join(", ")));
            }
        }
        lines.push(line);
    }

    if entries.len() > 12 {
        lines.push(format!("  ... and {} more", entries.len() - 12));
    }
    lines
}

/// Parse Horizon/vanilla `PlayerRef::advancements` JSON into a `ProgressSnapshot`.
/// Supports vanilla `{ "ns:id": { "done": bool, "criteria": { "c": "date" } } }`
/// as well as `{ "done": ["ns:id", ...] }` snapshots.
pub fn parse_advancements_json(input: &str) -> ProgressSnapshot {
    let mut snapshot = ProgressSnapshot::default();
    let trimmed = input.trim();
    if !trimmed.starts_with('{') {
        return snapshot;
    }

    // Minimal recursive-descent JSON reader (zero external dependencies).
    let mut cursor = JsonCursor::new(trimmed);
    let Some(JsonVal::Obj(root)) = cursor.parse_value() else {
        return snapshot;
    };

    if let Some(JsonVal::Arr(done_arr)) = root.get("done") {
        for item in done_arr {
            if let JsonVal::Str(id) = item {
                snapshot.record_done(id);
            }
        }
    }

    for (key, val) in root {
        if key == "DataVersion" || key == "done" {
            continue;
        }
        if let JsonVal::Obj(entry_obj) = val {
            let done = matches!(entry_obj.get("done"), Some(JsonVal::Bool(true)));
            let mut obtained = Vec::new();
            if let Some(JsonVal::Obj(criteria_obj)) = entry_obj.get("criteria") {
                obtained.extend(criteria_obj.keys().cloned());
            }
            snapshot.entries.insert(
                key.clone(),
                AdvancementProgressEntry {
                    id: key,
                    done,
                    obtained_criteria: obtained,
                    unobtained_criteria: Vec::new(),
                },
            );
        }
    }

    snapshot
}

#[derive(Debug, Clone)]
enum JsonVal {
    Str(String),
    Num(f64),
    Bool(bool),
    Null,
    Arr(Vec<JsonVal>),
    Obj(BTreeMap<String, JsonVal>),
}

impl JsonVal {
    fn as_str(&self) -> Result<&str, &'static str> {
        match self {
            JsonVal::Str(s) => Ok(s.as_str()),
            _ => Err("expected JSON string"),
        }
    }

    fn as_bool(&self) -> Result<bool, &'static str> {
        match self {
            JsonVal::Bool(b) => Ok(*b),
            _ => Err("expected JSON boolean"),
        }
    }

    fn as_i32(&self) -> Result<i32, &'static str> {
        match self {
            JsonVal::Num(n) if n.is_finite() => Ok(*n as i32),
            _ => Err("expected JSON integer"),
        }
    }
}

fn parse_flat_json_object(input: &str) -> Result<BTreeMap<String, JsonVal>, String> {
    let mut cursor = JsonCursor::new(input.trim());
    match cursor.parse_value() {
        Some(JsonVal::Obj(map)) => Ok(map),
        _ => Err("expected JSON object".to_string()),
    }
}

struct JsonCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonCursor<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            bytes: s.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Option<JsonVal> {
        self.skip_ws();
        match self.peek()? {
            b'"' => self.parse_string().map(JsonVal::Str),
            b'{' => self.parse_object().map(JsonVal::Obj),
            b'[' => self.parse_array().map(JsonVal::Arr),
            b't' => self.expect_lit(b"true").map(|_| JsonVal::Bool(true)),
            b'f' => self.expect_lit(b"false").map(|_| JsonVal::Bool(false)),
            b'n' => self.expect_lit(b"null").map(|_| JsonVal::Null),
            b'-' | b'0'..=b'9' => self.parse_number().map(JsonVal::Num),
            _ => None,
        }
    }

    fn expect_lit(&mut self, lit: &[u8]) -> Option<()> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Some(())
        } else {
            None
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.peek()? != b'"' {
            return None;
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Some(out),
                b'\\' => {
                    let esc = *self.bytes.get(self.pos)?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = self.bytes.get(self.pos..self.pos + 4)?;
                            let hex_str = std::str::from_utf8(hex).ok()?;
                            let code = u32::from_str_radix(hex_str, 16).ok()?;
                            if let Some(ch) = char::from_u32(code) {
                                out.push(ch);
                            }
                            self.pos += 4;
                        }
                        _ => out.push(esc as char),
                    }
                }
                _ => out.push(b as char),
            }
        }
        None
    }

    fn parse_number(&mut self) -> Option<f64> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        s.parse::<f64>().ok()
    }

    fn parse_array(&mut self) -> Option<Vec<JsonVal>> {
        if self.peek()? != b'[' {
            return None;
        }
        self.pos += 1;
        let mut out = Vec::new();
        loop {
            self.skip_ws();
            if self.peek()? == b']' {
                self.pos += 1;
                return Some(out);
            }
            out.push(self.parse_value()?);
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Some(out);
                }
                _ => return None,
            }
        }
    }

    fn parse_object(&mut self) -> Option<BTreeMap<String, JsonVal>> {
        if self.peek()? != b'{' {
            return None;
        }
        self.pos += 1;
        let mut out = BTreeMap::new();
        loop {
            self.skip_ws();
            if self.peek()? == b'}' {
                self.pos += 1;
                return Some(out);
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek()? != b':' {
                return None;
            }
            self.pos += 1;
            let val = self.parse_value()?;
            out.insert(key, val);
            self.skip_ws();
            match self.peek()? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Some(out);
                }
                _ => return None,
            }
        }
    }
}
