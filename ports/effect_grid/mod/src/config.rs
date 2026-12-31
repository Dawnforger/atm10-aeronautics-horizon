//! Effect Grid configuration matching upstream `config/effectgrid.json`.
//!
//! Zero external dependencies so builds work cleanly offline and in pure-Rust logic tests.

use std::collections::BTreeMap;

/// Screen edge/corner anchor for the effect grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl Anchor {
    pub const ALL: [Anchor; 9] = [
        Anchor::TopLeft,
        Anchor::TopCenter,
        Anchor::TopRight,
        Anchor::CenterLeft,
        Anchor::Center,
        Anchor::CenterRight,
        Anchor::BottomLeft,
        Anchor::BottomCenter,
        Anchor::BottomRight,
    ];

    pub fn fx(self) -> f32 {
        match self {
            Anchor::TopLeft | Anchor::CenterLeft | Anchor::BottomLeft => 0.0,
            Anchor::TopCenter | Anchor::Center | Anchor::BottomCenter => 0.5,
            Anchor::TopRight | Anchor::CenterRight | Anchor::BottomRight => 1.0,
        }
    }

    pub fn fy(self) -> f32 {
        match self {
            Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => 0.0,
            Anchor::CenterLeft | Anchor::Center | Anchor::CenterRight => 0.5,
            Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => 1.0,
        }
    }

    pub fn nearest(fx: f32, fy: f32) -> Self {
        let col = if fx < 1.0 / 3.0 {
            0
        } else if fx < 2.0 / 3.0 {
            1
        } else {
            2
        };
        let row = if fy < 1.0 / 3.0 {
            0
        } else if fy < 2.0 / 3.0 {
            1
        } else {
            2
        };
        Self::ALL[row * 3 + col]
    }

    pub fn label(self) -> &'static str {
        match self {
            Anchor::TopLeft => "Top Left",
            Anchor::TopCenter => "Top",
            Anchor::TopRight => "Top Right",
            Anchor::CenterLeft => "Left",
            Anchor::Center => "Center",
            Anchor::CenterRight => "Right",
            Anchor::BottomLeft => "Bottom Left",
            Anchor::BottomCenter => "Bottom",
            Anchor::BottomRight => "Bottom Right",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Anchor::TopLeft => "TOP_LEFT",
            Anchor::TopCenter => "TOP_CENTER",
            Anchor::TopRight => "TOP_RIGHT",
            Anchor::CenterLeft => "CENTER_LEFT",
            Anchor::Center => "CENTER",
            Anchor::CenterRight => "CENTER_RIGHT",
            Anchor::BottomLeft => "BOTTOM_LEFT",
            Anchor::BottomCenter => "BOTTOM_CENTER",
            Anchor::BottomRight => "BOTTOM_RIGHT",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "TOP_LEFT" | "TOPLEFT" => Some(Anchor::TopLeft),
            "TOP_CENTER" | "TOP" => Some(Anchor::TopCenter),
            "TOP_RIGHT" | "TOPRIGHT" => Some(Anchor::TopRight),
            "CENTER_LEFT" | "LEFT" => Some(Anchor::CenterLeft),
            "CENTER" => Some(Anchor::Center),
            "CENTER_RIGHT" | "RIGHT" => Some(Anchor::CenterRight),
            "BOTTOM_LEFT" | "BOTTOMLEFT" => Some(Anchor::BottomLeft),
            "BOTTOM_CENTER" | "BOTTOM" => Some(Anchor::BottomCenter),
            "BOTTOM_RIGHT" | "BOTTOMRIGHT" => Some(Anchor::BottomRight),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&a| a == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// How buffs, neutral effects, and debuffs are grouped in rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grouping {
    SeparateRows,
    BeneficialFirst,
    HarmfulFirst,
    Mixed,
}

impl Grouping {
    pub const ALL: [Grouping; 4] = [
        Grouping::SeparateRows,
        Grouping::BeneficialFirst,
        Grouping::HarmfulFirst,
        Grouping::Mixed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Grouping::SeparateRows => "Buffs / Debuffs Rows",
            Grouping::BeneficialFirst => "Buffs First",
            Grouping::HarmfulFirst => "Debuffs First",
            Grouping::Mixed => "Mixed",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Grouping::SeparateRows => "SEPARATE_ROWS",
            Grouping::BeneficialFirst => "BENEFICIAL_FIRST",
            Grouping::HarmfulFirst => "HARMFUL_FIRST",
            Grouping::Mixed => "MIXED",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "SEPARATE_ROWS" | "SEPARATE" => Some(Grouping::SeparateRows),
            "BENEFICIAL_FIRST" | "BUFFS_FIRST" => Some(Grouping::BeneficialFirst),
            "HARMFUL_FIRST" | "DEBUFFS_FIRST" => Some(Grouping::HarmfulFirst),
            "MIXED" => Some(Grouping::Mixed),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&g| g == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// Sort order within each group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortMode {
    DurationDesc,
    DurationAsc,
    Name,
    None,
}

impl SortMode {
    pub const ALL: [SortMode; 4] = [
        SortMode::DurationDesc,
        SortMode::DurationAsc,
        SortMode::Name,
        SortMode::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SortMode::DurationDesc => "Longest First",
            SortMode::DurationAsc => "Shortest First",
            SortMode::Name => "Name",
            SortMode::None => "Vanilla",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            SortMode::DurationDesc => "DURATION_DESC",
            SortMode::DurationAsc => "DURATION_ASC",
            SortMode::Name => "NAME",
            SortMode::None => "NONE",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "DURATION_DESC" | "LONGEST" => Some(SortMode::DurationDesc),
            "DURATION_ASC" | "SHORTEST" => Some(SortMode::DurationAsc),
            "NAME" => Some(SortMode::Name),
            "NONE" | "VANILLA" => Some(SortMode::None),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&m| m == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// Where the Roman-numeral amplifier is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmplifierStyle {
    Hidden,
    OnIcon,
    InName,
}

impl AmplifierStyle {
    pub const ALL: [AmplifierStyle; 3] = [
        AmplifierStyle::Hidden,
        AmplifierStyle::OnIcon,
        AmplifierStyle::InName,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AmplifierStyle::Hidden => "Hidden",
            AmplifierStyle::OnIcon => "On Icon",
            AmplifierStyle::InName => "In Name",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AmplifierStyle::Hidden => "HIDDEN",
            AmplifierStyle::OnIcon => "ON_ICON",
            AmplifierStyle::InName => "IN_NAME",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "HIDDEN" => Some(AmplifierStyle::Hidden),
            "ON_ICON" | "ICON" => Some(AmplifierStyle::OnIcon),
            "IN_NAME" | "NAME" => Some(AmplifierStyle::InName),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&a| a == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// How remaining effect duration is displayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DurationStyle {
    Hidden,
    TextOnIcon,
    TextBelow,
    Radial,
    RadialAndText,
}

impl DurationStyle {
    pub const ALL: [DurationStyle; 5] = [
        DurationStyle::Hidden,
        DurationStyle::TextOnIcon,
        DurationStyle::TextBelow,
        DurationStyle::Radial,
        DurationStyle::RadialAndText,
    ];

    pub fn radial(self) -> bool {
        matches!(self, DurationStyle::Radial | DurationStyle::RadialAndText)
    }

    pub fn text_on_icon(self) -> bool {
        matches!(
            self,
            DurationStyle::TextOnIcon | DurationStyle::RadialAndText
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            DurationStyle::Hidden => "Hidden",
            DurationStyle::TextOnIcon => "Text on Icon",
            DurationStyle::TextBelow => "Text Below",
            DurationStyle::Radial => "Radial Sweep",
            DurationStyle::RadialAndText => "Sweep + Text",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            DurationStyle::Hidden => "HIDDEN",
            DurationStyle::TextOnIcon => "TEXT_ON_ICON",
            DurationStyle::TextBelow => "TEXT_BELOW",
            DurationStyle::Radial => "RADIAL",
            DurationStyle::RadialAndText => "RADIAL_AND_TEXT",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "HIDDEN" => Some(DurationStyle::Hidden),
            "TEXT_ON_ICON" | "TEXT" => Some(DurationStyle::TextOnIcon),
            "TEXT_BELOW" | "BELOW" => Some(DurationStyle::TextBelow),
            "RADIAL" | "SWEEP" => Some(DurationStyle::Radial),
            "RADIAL_AND_TEXT" | "BOTH" => Some(DurationStyle::RadialAndText),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&d| d == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

/// Time text formatting mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DurationFormat {
    Compact,
    Clock,
}

impl DurationFormat {
    pub const ALL: [DurationFormat; 2] = [DurationFormat::Compact, DurationFormat::Clock];

    pub fn label(self) -> &'static str {
        match self {
            DurationFormat::Compact => "45s / 3m",
            DurationFormat::Clock => "0:45 / 3:12",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            DurationFormat::Compact => "COMPACT",
            DurationFormat::Clock => "CLOCK",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "COMPACT" => Some(DurationFormat::Compact),
            "CLOCK" => Some(DurationFormat::Clock),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        match self {
            DurationFormat::Compact => DurationFormat::Clock,
            DurationFormat::Clock => DurationFormat::Compact,
        }
    }
}

/// Full user-facing Effect Grid configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectGridConfig {
    // General
    pub enabled: bool,
    pub hide_vanilla_hud: bool,
    pub show_ambient: bool,
    pub show_hidden_icons: bool,

    // Layout
    pub anchor: Anchor,
    pub offset_x: i32,
    pub offset_y: i32,
    pub scale: f32,
    pub columns: i32,
    pub cell_width: i32,
    pub spacing_x: i32,
    pub spacing_y: i32,
    pub flow_right_to_left: bool,
    pub rows_upward: bool,
    pub grouping: Grouping,
    pub sort: SortMode,

    // Icons & Text
    pub show_background: bool,
    pub category_border: bool,
    pub show_names: bool,
    pub text_scale: f32,
    pub color_code_names: bool,
    pub amplifier_style: AmplifierStyle,

    // Duration
    pub duration_style: DurationStyle,
    pub duration_format: DurationFormat,
    pub duration_text_scale: f32,
    pub radial_opacity: f32,
    pub radial_shade_remaining: bool,
    pub warn_seconds: i32,
}

impl Default for EffectGridConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            hide_vanilla_hud: true,
            show_ambient: true,
            show_hidden_icons: false,

            anchor: Anchor::TopRight,
            offset_x: -4,
            offset_y: 4,
            scale: 1.0,
            columns: 6,
            cell_width: 42,
            spacing_x: 2,
            spacing_y: 2,
            flow_right_to_left: true,
            rows_upward: false,
            grouping: Grouping::SeparateRows,
            sort: SortMode::DurationDesc,

            show_background: true,
            category_border: false,
            show_names: true,
            text_scale: 0.6,
            color_code_names: true,
            amplifier_style: AmplifierStyle::OnIcon,

            duration_style: DurationStyle::RadialAndText,
            duration_format: DurationFormat::Compact,
            duration_text_scale: 0.75,
            radial_opacity: 0.6,
            radial_shade_remaining: false,
            warn_seconds: 10,
        }
    }
}

impl EffectGridConfig {
    /// Clamps all numeric values to valid ranges matching upstream `sanitize()`.
    pub fn sanitize(&mut self) {
        self.scale = sanitize_float(self.scale, 0.25, 4.0, 1.0);
        self.columns = self.columns.clamp(1, 20);
        self.cell_width = self.cell_width.clamp(18, 120);
        self.spacing_x = self.spacing_x.clamp(0, 20);
        self.spacing_y = self.spacing_y.clamp(0, 20);
        self.text_scale = sanitize_float(self.text_scale, 0.3, 2.0, 0.6);
        self.duration_text_scale = sanitize_float(self.duration_text_scale, 0.3, 2.0, 0.75);
        self.radial_opacity = sanitize_float(self.radial_opacity, 0.0, 1.0, 0.6);
        self.warn_seconds = self.warn_seconds.clamp(0, 60);
    }

    /// Serializes to pretty-printed JSON matching upstream `effectgrid.json` keys.
    pub fn to_json(&self) -> String {
        format!(
            concat!(
                "{{\n",
                "  \"enabled\": {},\n",
                "  \"hideVanillaHud\": {},\n",
                "  \"showAmbient\": {},\n",
                "  \"showHiddenIcons\": {},\n",
                "  \"anchor\": \"{}\",\n",
                "  \"offsetX\": {},\n",
                "  \"offsetY\": {},\n",
                "  \"scale\": {:.4},\n",
                "  \"columns\": {},\n",
                "  \"cellWidth\": {},\n",
                "  \"spacingX\": {},\n",
                "  \"spacingY\": {},\n",
                "  \"flowRightToLeft\": {},\n",
                "  \"rowsUpward\": {},\n",
                "  \"grouping\": \"{}\",\n",
                "  \"sort\": \"{}\",\n",
                "  \"showBackground\": {},\n",
                "  \"categoryBorder\": {},\n",
                "  \"showNames\": {},\n",
                "  \"textScale\": {:.4},\n",
                "  \"colorCodeNames\": {},\n",
                "  \"amplifierStyle\": \"{}\",\n",
                "  \"durationStyle\": \"{}\",\n",
                "  \"durationFormat\": \"{}\",\n",
                "  \"durationTextScale\": {:.4},\n",
                "  \"radialOpacity\": {:.4},\n",
                "  \"radialShadeRemaining\": {},\n",
                "  \"warnSeconds\": {}\n",
                "}}\n"
            ),
            self.enabled,
            self.hide_vanilla_hud,
            self.show_ambient,
            self.show_hidden_icons,
            self.anchor.as_str(),
            self.offset_x,
            self.offset_y,
            self.scale,
            self.columns,
            self.cell_width,
            self.spacing_x,
            self.spacing_y,
            self.flow_right_to_left,
            self.rows_upward,
            self.grouping.as_str(),
            self.sort.as_str(),
            self.show_background,
            self.category_border,
            self.show_names,
            self.text_scale,
            self.color_code_names,
            self.amplifier_style.as_str(),
            self.duration_style.as_str(),
            self.duration_format.as_str(),
            self.duration_text_scale,
            self.radial_opacity,
            self.radial_shade_remaining,
            self.warn_seconds,
        )
    }

    /// Parses a flat JSON object into config fields, keeping defaults for missing/invalid keys.
    pub fn from_json(input: &str) -> Self {
        let mut cfg = Self::default();
        let map = parse_flat_json(input);
        for (k, v) in map {
            let _ = cfg.set_field(&k, &v);
        }
        cfg.sanitize();
        cfg
    }

    /// Applies a single config option by either camelCase (JSON) or snake_case (CLI) name.
    pub fn set_field(&mut self, key: &str, value: &str) -> Result<(), String> {
        let k = key.trim().to_ascii_lowercase().replace('_', "");
        let v = value.trim().trim_matches('"');
        match k.as_str() {
            "enabled" => self.enabled = parse_bool(v)?,
            "hidevanillahud" | "hidevanilla" => self.hide_vanilla_hud = parse_bool(v)?,
            "showambient" => self.show_ambient = parse_bool(v)?,
            "showhiddenicons" | "showhidden" => self.show_hidden_icons = parse_bool(v)?,
            "anchor" => {
                self.anchor = Anchor::parse(v).ok_or_else(|| format!("invalid anchor: {v}"))?
            }
            "offsetx" => {
                self.offset_x = v
                    .parse::<i32>()
                    .map_err(|_| format!("invalid integer: {v}"))?
            }
            "offsety" => {
                self.offset_y = v
                    .parse::<i32>()
                    .map_err(|_| format!("invalid integer: {v}"))?
            }
            "scale" => {
                self.scale = v.parse::<f32>().map_err(|_| format!("invalid float: {v}"))?
            }
            "columns" => {
                self.columns = v
                    .parse::<i32>()
                    .map_err(|_| format!("invalid integer: {v}"))?
            }
            "cellwidth" => {
                self.cell_width = v
                    .parse::<i32>()
                    .map_err(|_| format!("invalid integer: {v}"))?
            }
            "spacingx" => {
                self.spacing_x = v
                    .parse::<i32>()
                    .map_err(|_| format!("invalid integer: {v}"))?
            }
            "spacingy" => {
                self.spacing_y = v
                    .parse::<i32>()
                    .map_err(|_| format!("invalid integer: {v}"))?
            }
            "flowrighttoleft" | "rtl" => self.flow_right_to_left = parse_bool(v)?,
            "rowsupward" => self.rows_upward = parse_bool(v)?,
            "grouping" => {
                self.grouping =
                    Grouping::parse(v).ok_or_else(|| format!("invalid grouping: {v}"))?
            }
            "sort" => {
                self.sort = SortMode::parse(v).ok_or_else(|| format!("invalid sort: {v}"))?
            }
            "showbackground" => self.show_background = parse_bool(v)?,
            "categoryborder" => self.category_border = parse_bool(v)?,
            "shownames" => self.show_names = parse_bool(v)?,
            "textscale" => {
                self.text_scale = v.parse::<f32>().map_err(|_| format!("invalid float: {v}"))?
            }
            "colorcodenames" => self.color_code_names = parse_bool(v)?,
            "amplifierstyle" => {
                self.amplifier_style =
                    AmplifierStyle::parse(v).ok_or_else(|| format!("invalid amplifierStyle: {v}"))?
            }
            "durationstyle" => {
                self.duration_style =
                    DurationStyle::parse(v).ok_or_else(|| format!("invalid durationStyle: {v}"))?
            }
            "durationformat" => {
                self.duration_format =
                    DurationFormat::parse(v).ok_or_else(|| format!("invalid durationFormat: {v}"))?
            }
            "durationtextscale" => {
                self.duration_text_scale =
                    v.parse::<f32>().map_err(|_| format!("invalid float: {v}"))?
            }
            "radialopacity" => {
                self.radial_opacity = v.parse::<f32>().map_err(|_| format!("invalid float: {v}"))?
            }
            "radialshaderemaining" => self.radial_shade_remaining = parse_bool(v)?,
            "warnseconds" => {
                self.warn_seconds = v
                    .parse::<i32>()
                    .map_err(|_| format!("invalid integer: {v}"))?
            }
            _ => return Err(format!("unknown config key: {key}")),
        }
        self.sanitize();
        Ok(())
    }
}

fn sanitize_float(v: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        fallback
    }
}

fn parse_bool(s: &str) -> Result<bool, String> {
    match s.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" | "yes" => Ok(true),
        "false" | "0" | "off" | "no" => Ok(false),
        _ => Err(format!("invalid boolean: {s}")),
    }
}

fn parse_flat_json(input: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let trimmed = input.trim();
    let inner = trimmed
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(trimmed);
    let mut chars = inner.chars().peekable();
    while chars.peek().is_some() {
        // skip whitespace and commas
        while matches!(chars.peek(), Some(c) if c.is_whitespace() || *c == ',') {
            chars.next();
        }
        if chars.peek() != Some(&'"') {
            chars.next();
            continue;
        }
        let key = read_json_string(&mut chars);
        while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
            chars.next();
        }
        if chars.peek() != Some(&':') {
            continue;
        }
        chars.next();
        while matches!(chars.peek(), Some(c) if c.is_whitespace()) {
            chars.next();
        }
        let val = if chars.peek() == Some(&'"') {
            read_json_string(&mut chars)
        } else {
            let mut raw = String::new();
            while let Some(&c) = chars.peek() {
                if c == ',' || c == '}' || c == '\n' {
                    break;
                }
                raw.push(c);
                chars.next();
            }
            raw.trim().to_owned()
        };
        if !key.is_empty() {
            out.insert(key, val);
        }
    }
    out
}

fn read_json_string(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut out = String::new();
    if chars.next() != Some('"') {
        return out;
    }
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => {
                if let Some(esc) = chars.next() {
                    out.push(esc);
                }
            }
            other => out.push(other),
        }
    }
    out
}
