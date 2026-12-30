//! Pure domain rules for Retro Factory Manager (`retrofactorymanager`).
//!
//! Clean-room Rust rewrite matching upstream `retrofactorymanager-1.21.1-1.0.4` behavior
//! (MIT licensed by Saereth). Contains zero Horizon types and is unit-tested in `tests/logic`.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "retrofactorymanager";

/// Embedded blueprint graph comment line prefix in SFML program strings.
pub const GRAPH_MARKER: &str = "-- rfm:graph:v1 ";

/// SFM text editor registry ID registered by upstream Retro Factory Manager.
pub const BLUEPRINT_EDITOR_ID: &str = "retrofactorymanager:blueprint";

/// Known upstream SFM built-in editor IDs for the editor switcher.
pub const KNOWN_EDITOR_IDS: [&str; 4] = [
    BLUEPRINT_EDITOR_ID,
    "sfm:v1",
    "sfm:v2",
    "sfm:draw",
];

/// Server minimum timer interval in ticks (unless all downstream IO is energy-only).
pub const MIN_TIMER_INTERVAL_TICKS: i32 = 20;

/// Undo/redo history depth cap.
pub const MAX_HISTORY: usize = 64;

/// Grid snap increment in canvas units.
pub const SNAP_STEP: f64 = 16.0;

/// Canvas zoom bounds & multiplier step.
pub const MIN_ZOOM: f64 = 0.25;
pub const MAX_ZOOM: f64 = 3.0;
pub const ZOOM_STEP: f64 = 1.15;

/// Grid rendering constants.
pub const BASE_GRID_STEP: f64 = 32.0;
pub const MAJOR_GRID_INTERVAL: i32 = 5;
pub const MIN_GRID_PIXEL_STEP: f64 = 12.0;

/// Wire click hit-test radius in pixels.
pub const WIRE_HIT_DISTANCE: f64 = 6.0;

/// Auto-layout spacing used by the SFML importer.
pub const TRIGGER_SPACING_Y: f64 = 220.0;
pub const NODE_SPACING_X: f64 = 240.0;
pub const BRANCH_SPACING_Y: f64 = 110.0;

/// Node layout dimensions (from upstream `NodeLayout`).
pub const NODE_HEADER_HEIGHT: f64 = 14.0;
pub const NODE_LINE_HEIGHT: f64 = 11.0;
pub const NODE_PIN_ROW_HEIGHT: f64 = 13.0;
pub const NODE_MIN_WIDTH: f64 = 90.0;
pub const NODE_MAX_WIDTH: f64 = 240.0;

/// Editor layout panel limits.
pub const PALETTE_WIDTH: i32 = 150;
pub const PALETTE_HEADER_HEIGHT: i32 = 15;
pub const PALETTE_ROW_HEIGHT: i32 = 13;
pub const DOCK_WIDTH: i32 = 220;
pub const LABEL_ROW_HEIGHT: i32 = 13;
pub const MAX_VISIBLE_LABEL_ROWS: usize = 6;
pub const MAX_VISIBLE_RESOURCE_ROWS: usize = 4;
pub const MAX_LIMIT_GROUPS: usize = 6;
pub const CONDITION_ROW_HEIGHT: i32 = 58;
pub const MAX_CONDITION_ROWS: usize = 4;
pub const SUGGESTION_ROW_HEIGHT: i32 = 20;
pub const MAX_SUGGESTIONS: usize = 8;

/// ARGB color palette matching upstream `RFMBlueprintEditorScreen`.
pub mod theme {
    pub const BACKGROUND: u32 = 0xFF15181E;
    pub const GRID_MINOR: u32 = 0xFF1E222B;
    pub const GRID_MAJOR: u32 = 0xFF2A313C;
    pub const NODE_BODY: u32 = 0xFF1C202B;
    pub const NODE_BORDER: u32 = 0xFF39414F;
    pub const NODE_BORDER_SELECTED: u32 = 0xFF60A5FA;
    pub const TEXT_PRIMARY: u32 = 0xFFE6EDF3;
    pub const TEXT_MUTED: u32 = 0xFFA7B3BD;
    pub const TEXT_STATUS_ERROR: u32 = 0xFFFF6B6B;
    pub const TEXT_STATUS_WARN: u32 = 0xFFE8A33D;
    pub const PIN_BORDER: u32 = 0xFF10131A;
    pub const PIN_EXEC: u32 = 0xFFE6EDF3;
    pub const PIN_TRUE: u32 = 0xFF5FBF7F;
    pub const PIN_FALSE: u32 = 0xFFC96A6A;
    pub const WIRE_EXEC: u32 = 0xFFCBD5E1;
    pub const WIRE_HOVER: u32 = 0xFFFF6B6B;
    pub const BOX_FILL: u32 = 0x3060A5FA;
    pub const BOX_BORDER: u32 = 0xFF60A5FA;
    pub const PANEL_BACKGROUND: u32 = 0xFF181C26;
    pub const PANEL_BORDER: u32 = 0xFF4B5563;
    pub const PALETTE_BACKGROUND: u32 = 0xFF202633;
    pub const PALETTE_ROW_HOVER: u32 = 0xFF2E3747;
    pub const CHECKBOX_BORDER: u32 = 0xFF6B7284;
}

/// Validates a lowercase Horizon-style identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Formats a deterministic UUID v4-style lowercase string from a 64-bit sequence counter.
pub fn deterministic_uuid(counter: u64) -> String {
    // Mix counter so ids look well-distributed while staying 100% deterministic.
    let mut x = counter.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xBF58_476D_1CE4_E5B9;
    let a = x;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB).rotate_left(17) ^ counter;
    let b = x;
    let p1 = (a >> 32) as u32;
    let p2 = (a >> 16) as u16;
    let p3 = ((a as u16) & 0x0FFF) | 0x4000;
    let p4 = (((b >> 48) as u16) & 0x3FFF) | 0x8000;
    let p5 = b & 0xFFFF_FFFF_FFFF;
    format!("{p1:08x}-{p2:04x}-{p3:04x}-{p4:04x}-{p5:012x}")
}

/// Validates and canonicalizes a standard hyphenated UUID string (`8-4-4-4-12` hex).
pub fn normalize_uuid(raw: &str) -> Option<String> {
    let s = raw.trim();
    let bytes = s.as_bytes();
    if bytes.len() != 36 {
        return None;
    }
    for (i, &b) in bytes.iter().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            if b != b'-' {
                return None;
            }
        } else if !b.is_ascii_hexdigit() {
            return None;
        }
    }
    Some(s.to_ascii_lowercase())
}

// ============================================================================
// Enums
// ============================================================================

/// Palette grouping of blueprint nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NodeCategory {
    Trigger,
    Io,
    Flow,
    Misc,
}

/// Connection pin role on a blueprint node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PinRole {
    ExecIn,
    ExecOut,
    TrueOut,
    FalseOut,
    AfterOut,
}

impl PinRole {
    /// True for outgoing execution pins (`EXEC_OUT`, `TRUE_OUT`, `FALSE_OUT`, `AFTER_OUT`).
    pub fn is_output(self) -> bool {
        !matches!(self, Self::ExecIn)
    }

    /// Translation key shown beside labeled output pins, if any.
    pub fn label_key(self) -> Option<&'static str> {
        match self {
            Self::TrueOut => Some("pin.retrofactorymanager.true"),
            Self::FalseOut => Some("pin.retrofactorymanager.false"),
            Self::AfterOut => Some("pin.retrofactorymanager.after"),
            Self::ExecIn | Self::ExecOut => None,
        }
    }

    /// Human-readable short English pin label.
    pub fn display_label(self) -> Option<&'static str> {
        match self {
            Self::TrueOut => Some("True"),
            Self::FalseOut => Some("False"),
            Self::AfterOut => Some("After"),
            Self::ExecIn | Self::ExecOut => None,
        }
    }

    /// True if this pin renders a text label on the node body.
    pub fn has_label(self) -> bool {
        self.label_key().is_some()
    }

    /// Parses a user-entered pin alias (for `/rfm connect`).
    pub fn parse_alias(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "exec" | "exec_out" | "out" => Some(Self::ExecOut),
            "true" | "true_out" => Some(Self::TrueOut),
            "false" | "false_out" => Some(Self::FalseOut),
            "after" | "after_out" => Some(Self::AfterOut),
            "in" | "exec_in" => Some(Self::ExecIn),
            _ => None,
        }
    }
}

/// Supported blueprint node kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NodeType {
    TimerTrigger,
    RedstoneTrigger,
    Input,
    Output,
    If,
    Forget,
    Comment,
}

impl NodeType {
    /// All node types in palette order.
    pub const ALL: [Self; 7] = [
        Self::TimerTrigger,
        Self::RedstoneTrigger,
        Self::Input,
        Self::Output,
        Self::If,
        Self::Forget,
        Self::Comment,
    ];

    /// Upstream English display name.
    pub fn display_name(self) -> &'static str {
        match self {
            Self::TimerTrigger => "Timer",
            Self::RedstoneTrigger => "Redstone Pulse",
            Self::Input => "Input",
            Self::Output => "Output",
            Self::If => "If",
            Self::Forget => "Forget",
            Self::Comment => "Comment",
        }
    }

    /// Upstream translation key (`node.retrofactorymanager.*`).
    pub fn translation_key(self) -> &'static str {
        match self {
            Self::TimerTrigger => "node.retrofactorymanager.timer_trigger",
            Self::RedstoneTrigger => "node.retrofactorymanager.redstone_trigger",
            Self::Input => "node.retrofactorymanager.input",
            Self::Output => "node.retrofactorymanager.output",
            Self::If => "node.retrofactorymanager.if",
            Self::Forget => "node.retrofactorymanager.forget",
            Self::Comment => "node.retrofactorymanager.comment",
        }
    }

    /// Palette category.
    pub fn category(self) -> NodeCategory {
        match self {
            Self::TimerTrigger | Self::RedstoneTrigger => NodeCategory::Trigger,
            Self::Input | Self::Output => NodeCategory::Io,
            Self::If | Self::Forget => NodeCategory::Flow,
            Self::Comment => NodeCategory::Misc,
        }
    }

    /// All pins on this node type.
    pub fn pins(self) -> &'static [PinRole] {
        match self {
            Self::TimerTrigger | Self::RedstoneTrigger => &[PinRole::ExecOut],
            Self::Input | Self::Output | Self::Forget | Self::Comment => {
                &[PinRole::ExecIn, PinRole::ExecOut]
            }
            Self::If => &[
                PinRole::ExecIn,
                PinRole::TrueOut,
                PinRole::FalseOut,
                PinRole::AfterOut,
            ],
        }
    }

    /// Output pins only, in visual top-to-bottom order.
    pub fn output_pins(self) -> &'static [PinRole] {
        match self {
            Self::TimerTrigger | Self::RedstoneTrigger => &[PinRole::ExecOut],
            Self::Input | Self::Output | Self::Forget | Self::Comment => &[PinRole::ExecOut],
            Self::If => &[PinRole::TrueOut, PinRole::FalseOut, PinRole::AfterOut],
        }
    }

    /// True if this node type defines `pin`.
    pub fn has_pin(self, pin: PinRole) -> bool {
        self.pins().contains(&pin)
    }

    /// True for trigger entry-point nodes.
    pub fn is_trigger(self) -> bool {
        self.category() == NodeCategory::Trigger
    }

    /// Pin followed after emitting this node's statement (`AFTER_OUT` for `If`, else `EXEC_OUT`).
    pub fn continuation_pin(self) -> PinRole {
        if self == Self::If {
            PinRole::AfterOut
        } else {
            PinRole::ExecOut
        }
    }
}

/// Block side qualifier matching upstream `IoSide` and SFM AST.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IoSide {
    North,
    East,
    South,
    West,
    Top,
    Bottom,
    Left,
    Right,
    Front,
    Back,
}

impl IoSide {
    pub const ALL: [Self; 10] = [
        Self::North,
        Self::East,
        Self::South,
        Self::West,
        Self::Top,
        Self::Bottom,
        Self::Left,
        Self::Right,
        Self::Front,
        Self::Back,
    ];

    /// Short display label used on node cards.
    pub fn short_name(self) -> &'static str {
        match self {
            Self::North => "N",
            Self::East => "E",
            Self::South => "S",
            Self::West => "W",
            Self::Top => "Top",
            Self::Bottom => "Bot",
            Self::Left => "L",
            Self::Right => "R",
            Self::Front => "Fr",
            Self::Back => "Bk",
        }
    }

    /// Exact uppercase SFML keyword name.
    pub fn sfml_name(self) -> &'static str {
        match self {
            Self::North => "NORTH",
            Self::East => "EAST",
            Self::South => "SOUTH",
            Self::West => "WEST",
            Self::Top => "TOP",
            Self::Bottom => "BOTTOM",
            Self::Left => "LEFT",
            Self::Right => "RIGHT",
            Self::Front => "FRONT",
            Self::Back => "BACK",
        }
    }

    /// Upstream translation key (`side.retrofactorymanager.*`).
    pub fn translation_key(self) -> &'static str {
        match self {
            Self::North => "side.retrofactorymanager.north",
            Self::East => "side.retrofactorymanager.east",
            Self::South => "side.retrofactorymanager.south",
            Self::West => "side.retrofactorymanager.west",
            Self::Top => "side.retrofactorymanager.top",
            Self::Bottom => "side.retrofactorymanager.bottom",
            Self::Left => "side.retrofactorymanager.left",
            Self::Right => "side.retrofactorymanager.right",
            Self::Front => "side.retrofactorymanager.front",
            Self::Back => "side.retrofactorymanager.back",
        }
    }

    /// Case-insensitive parser for SFML side names.
    pub fn from_sfml(word: &str) -> Option<Self> {
        match word.to_ascii_uppercase().as_str() {
            "NORTH" => Some(Self::North),
            "EAST" => Some(Self::East),
            "SOUTH" => Some(Self::South),
            "WEST" => Some(Self::West),
            "TOP" => Some(Self::Top),
            "BOTTOM" => Some(Self::Bottom),
            "LEFT" => Some(Self::Left),
            "RIGHT" => Some(Self::Right),
            "FRONT" => Some(Self::Front),
            "BACK" => Some(Self::Back),
            _ => None,
        }
    }
}

/// Round-robin distribution mode for `Input` and `Output` nodes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RoundRobinMode {
    #[default]
    None,
    ByLabel,
    ByBlock,
}

impl RoundRobinMode {
    /// SFML fragment emitted when enabled.
    pub fn sfml(self) -> &'static str {
        match self {
            Self::None => "",
            Self::ByLabel => "ROUND ROBIN BY LABEL",
            Self::ByBlock => "ROUND ROBIN BY BLOCK",
        }
    }

    /// Upstream translation key (`round_robin.retrofactorymanager.*`).
    pub fn translation_key(self) -> &'static str {
        match self {
            Self::None => "round_robin.retrofactorymanager.none",
            Self::ByLabel => "round_robin.retrofactorymanager.by_label",
            Self::ByBlock => "round_robin.retrofactorymanager.by_block",
        }
    }

    /// Cycles `None -> ByLabel -> ByBlock -> None`.
    pub fn next(self) -> Self {
        match self {
            Self::None => Self::ByLabel,
            Self::ByLabel => Self::ByBlock,
            Self::ByBlock => Self::None,
        }
    }
}

/// Tag filter mode on a `LimitEntry`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TagMode {
    #[default]
    None,
    With,
    Without,
}

impl TagMode {
    /// Uppercase SFML keyword (`WITH` / `WITHOUT`), or empty for `None`.
    pub fn sfml_name(self) -> &'static str {
        match self {
            Self::None => "",
            Self::With => "WITH",
            Self::Without => "WITHOUT",
        }
    }

    /// Upstream translation key (`tag_mode.retrofactorymanager.*`).
    pub fn translation_key(self) -> &'static str {
        match self {
            Self::None => "tag_mode.retrofactorymanager.none",
            Self::With => "tag_mode.retrofactorymanager.with",
            Self::Without => "tag_mode.retrofactorymanager.without",
        }
    }

    /// Cycles `None -> With -> Without -> None`.
    pub fn next(self) -> Self {
        match self {
            Self::None => Self::With,
            Self::With => Self::Without,
            Self::Without => Self::None,
        }
    }
}

// ============================================================================
// ConditionRow & LimitEntry
// ============================================================================

/// Single condition clause row inside an `If` node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConditionRow {
    #[serde(default)]
    pub redstone: bool,
    #[serde(default)]
    pub negate: bool,
    #[serde(default)]
    pub set_op: String,
    #[serde(default)]
    pub label: String,
    #[serde(default = "default_comparison")]
    pub comparison: String,
    #[serde(default)]
    pub amount: i32,
    #[serde(default)]
    pub resource: String,
}

fn default_comparison() -> String {
    ">".to_string()
}

impl ConditionRow {
    /// Allowed comparison operators in upstream `ConditionRow.COMPARISONS`.
    pub const COMPARISONS: [&'static str; 5] = [">", "<", "=", ">=", "<="];

    /// Allowed set quantifiers in upstream `ConditionRow.SET_OPS`.
    pub const SET_OPS: [&'static str; 7] =
        ["", "OVERALL", "SOME", "EVERY", "EACH", "ONE", "LONE"];

    /// Default redstone comparison row (`REDSTONE > 0`).
    pub fn default_redstone() -> Self {
        Self {
            redstone: true,
            negate: false,
            set_op: String::new(),
            label: String::new(),
            comparison: ">".to_string(),
            amount: 0,
            resource: String::new(),
        }
    }

    /// Default label inventory check row (`_unset HAS > 0`).
    pub fn default_label() -> Self {
        Self {
            redstone: false,
            negate: false,
            set_op: String::new(),
            label: String::new(),
            comparison: ">".to_string(),
            amount: 0,
            resource: String::new(),
        }
    }

    /// Formats this row as an SFML condition clause (without leading `NOT`).
    pub fn to_sfml(&self) -> String {
        if self.redstone {
            return format!("REDSTONE {} {}", self.comparison, self.amount);
        }
        let mut out = String::new();
        if !self.set_op.is_empty() {
            out.push_str(&self.set_op);
            out.push(' ');
        }
        let label = if self.label.is_empty() {
            "_unset"
        } else {
            &self.label
        };
        out.push_str(&sfml_gen::quote_label(label));
        out.push_str(" HAS ");
        out.push_str(&self.comparison);
        out.push(' ');
        out.push_str(&self.amount.to_string());
        if !self.resource.trim().is_empty() {
            out.push(' ');
            out.push_str(self.resource.trim());
        }
        out
    }
}

/// Resource transfer/retention limit filter group inside `Input`/`Output` nodes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LimitEntry {
    #[serde(default = "neg_one")]
    pub quantity: i32,
    #[serde(default = "neg_one")]
    pub retain: i32,
    #[serde(default)]
    pub resources: Vec<String>,
    #[serde(default)]
    pub tag_mode: TagMode,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub tags_or: bool,
}

fn neg_one() -> i32 {
    -1
}

impl Default for LimitEntry {
    fn default() -> Self {
        Self::empty()
    }
}

impl LimitEntry {
    /// An unrestricted empty limit entry.
    pub fn empty() -> Self {
        Self {
            quantity: -1,
            retain: -1,
            resources: Vec::new(),
            tag_mode: TagMode::None,
            tags: Vec::new(),
            tags_or: false,
        }
    }

    /// Creates a limit entry matching upstream 3-arg constructor.
    pub fn new(quantity: i32, retain: i32, resources: Vec<String>) -> Self {
        Self {
            quantity,
            retain,
            resources,
            tag_mode: TagMode::None,
            tags: Vec::new(),
            tags_or: false,
        }
    }

    /// True if no quantity, retain, resource, or tag filter is configured.
    pub fn is_empty(&self) -> bool {
        self.quantity < 0
            && self.retain < 0
            && self.resources.is_empty()
            && !self.has_tag_filter()
    }

    /// True if a `WITH`/`WITHOUT` tag filter is active and non-empty.
    pub fn has_tag_filter(&self) -> bool {
        self.tag_mode != TagMode::None && !self.tags.is_empty()
    }

    pub fn with_tag_added(&self, tag: impl Into<String>) -> Self {
        let tag = tag.into();
        if self.tags.contains(&tag) {
            return self.clone();
        }
        let mut next = self.clone();
        next.tags.push(tag);
        if next.tag_mode == TagMode::None {
            next.tag_mode = TagMode::With;
        }
        next
    }

    pub fn with_tag_removed(&self, idx: usize) -> Self {
        let mut next = self.clone();
        if idx < next.tags.len() {
            next.tags.remove(idx);
        }
        next
    }

    pub fn with_resource_added(&self, res: impl Into<String>) -> Self {
        let res = res.into();
        if self.resources.contains(&res) {
            return self.clone();
        }
        let mut next = self.clone();
        next.resources.push(res);
        next
    }

    pub fn with_resource_removed(&self, idx: usize) -> Self {
        let mut next = self.clone();
        if idx < next.resources.len() {
            next.resources.remove(idx);
        }
        next
    }

    /// Formats the `WITH (#a AND #b)` / `WITHOUT (#a OR #b)` clause.
    pub fn tags_sfml(&self) -> String {
        if !self.has_tag_filter() {
            return String::new();
        }
        let sep = if self.tags_or { " OR " } else { " AND " };
        let body = self
            .tags
            .iter()
            .map(|t| {
                let trimmed = t.trim().trim_start_matches('#');
                format!("#{trimmed}")
            })
            .collect::<Vec<_>>()
            .join(sep);
        format!("{} ({body})", self.tag_mode.sfml_name())
    }

    /// Formats this limit entry as SFML.
    pub fn to_sfml(&self) -> String {
        let mut parts = Vec::new();
        if self.quantity >= 0 {
            parts.push(self.quantity.to_string());
        }
        if self.retain >= 0 {
            parts.push(format!("RETAIN {}", self.retain));
        }
        if !self.resources.is_empty() {
            parts.push(self.resources.join(" OR "));
        }
        let tags = self.tags_sfml();
        if !tags.is_empty() {
            parts.push(tags);
        }
        parts.join(" ")
    }

    /// Summary string matching upstream `LimitEntry.summary()`.
    pub fn summary(&self) -> String {
        self.to_sfml()
    }

    /// True if this limit entry explicitly restricts to Forge Energy (`fe:` / `forge_energy`).
    pub fn is_energy_only(&self) -> bool {
        !self.resources.is_empty()
            && self.resources.iter().all(|r| {
                let low = r.trim().to_ascii_lowercase();
                low == "fe:" || low.starts_with("fe::") || low.contains("forge_energy")
            })
    }
}

// ============================================================================
// NodeSettings (with legacy field fallback decoding matching upstream DFU)
// ============================================================================

/// Shared accessor for `Input` and `Output` settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IoSettings {
    pub labels: Vec<String>,
    pub each: bool,
    pub empty_slots_only: bool,
    pub limits: Vec<LimitEntry>,
    pub except: Vec<String>,
    pub round_robin: RoundRobinMode,
    pub sides: Vec<IoSide>,
    pub each_side: bool,
    pub slots: String,
}

impl Default for IoSettings {
    fn default() -> Self {
        Self {
            labels: Vec::new(),
            each: false,
            empty_slots_only: false,
            limits: Vec::new(),
            except: Vec::new(),
            round_robin: RoundRobinMode::None,
            sides: Vec::new(),
            each_side: false,
            slots: String::new(),
        }
    }
}

impl IoSettings {
    /// Returns only non-empty limit entries.
    pub fn active_limits(&self) -> Vec<&LimitEntry> {
        self.limits.iter().filter(|l| !l.is_empty()).collect()
    }

    /// Returns the limit entry at `idx` or an empty entry if out of bounds.
    pub fn limit_at(&self, idx: usize) -> LimitEntry {
        self.limits.get(idx).cloned().unwrap_or_default()
    }

    /// Sets or appends limit entry at `idx`.
    pub fn set_limit_at(&mut self, idx: usize, entry: LimitEntry) {
        while self.limits.len() <= idx {
            self.limits.push(LimitEntry::empty());
        }
        self.limits[idx] = entry;
    }

    /// True if all active limits strictly target Forge Energy.
    pub fn is_energy_only(&self) -> bool {
        let active = self.active_limits();
        !active.is_empty() && active.iter().all(|l| l.is_energy_only())
    }
}

/// Polymorphic settings payload for a `BlueprintNode`.
///
/// Serializes with `"type": "<ENUM_NAME>"` matching Mojang DFU `Codec.dispatch`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeSettings {
    Timer {
        amount: i32,
        seconds: bool,
        global: bool,
        offset: i32,
    },
    RedstonePulse,
    Input(IoSettings),
    Output(IoSettings),
    If {
        condition: String,
        rows: Vec<ConditionRow>,
        join_or: bool,
        use_text: bool,
    },
    Forget {
        labels: Vec<String>,
    },
    Comment {
        text: String,
    },
}

impl NodeSettings {
    /// Upstream `NodeSettings.defaultFor(type)`.
    pub fn default_for(kind: NodeType) -> Self {
        match kind {
            NodeType::TimerTrigger => Self::Timer {
                amount: MIN_TIMER_INTERVAL_TICKS,
                seconds: false,
                global: false,
                offset: 0,
            },
            NodeType::RedstoneTrigger => Self::RedstonePulse,
            NodeType::Input => Self::Input(IoSettings::default()),
            NodeType::Output => Self::Output(IoSettings::default()),
            NodeType::If => Self::If {
                condition: String::new(),
                rows: vec![ConditionRow::default_redstone()],
                join_or: false,
                use_text: false,
            },
            NodeType::Forget => Self::Forget { labels: Vec::new() },
            NodeType::Comment => Self::Comment {
                text: "comment".to_string(),
            },
        }
    }

    /// Node type discriminator for these settings.
    pub fn node_type(&self) -> NodeType {
        match self {
            Self::Timer { .. } => NodeType::TimerTrigger,
            Self::RedstonePulse => NodeType::RedstoneTrigger,
            Self::Input(_) => NodeType::Input,
            Self::Output(_) => NodeType::Output,
            Self::If { .. } => NodeType::If,
            Self::Forget { .. } => NodeType::Forget,
            Self::Comment { .. } => NodeType::Comment,
        }
    }

    /// Returns a reference to IO settings for `Input` and `Output` nodes.
    pub fn as_io(&self) -> Option<&IoSettings> {
        match self {
            Self::Input(io) | Self::Output(io) => Some(io),
            _ => None,
        }
    }

    /// Returns a mutable reference to IO settings for `Input` and `Output` nodes.
    pub fn as_io_mut(&mut self) -> Option<&mut IoSettings> {
        match self {
            Self::Input(io) | Self::Output(io) => Some(io),
            _ => None,
        }
    }

    /// Evaluates the SFML condition string for an `If` node.
    pub fn if_condition_sfml(
        condition: &str,
        rows: &[ConditionRow],
        join_or: bool,
        use_text: bool,
    ) -> String {
        if use_text {
            let stripped = condition.trim();
            return if stripped.is_empty() {
                "TRUE".to_string()
            } else {
                stripped.to_string()
            };
        }
        if rows.is_empty() {
            return "TRUE".to_string();
        }
        let joiner = if join_or { " OR " } else { " AND " };
        rows.iter()
            .map(|r| {
                let prefix = if r.negate { "NOT " } else { "" };
                format!("{prefix}{}", r.to_sfml())
            })
            .collect::<Vec<_>>()
            .join(joiner)
    }

    /// Timer interval expressed in ticks (`seconds * 20` or raw `ticks`).
    pub fn timer_interval_ticks(amount: i32, seconds: bool) -> i64 {
        if seconds {
            (amount as i64).saturating_mul(20)
        } else {
            amount as i64
        }
    }
}

#[derive(Serialize, Deserialize)]
struct RawSettings {
    #[serde(rename = "type")]
    kind: NodeType,
    // Timer
    #[serde(default)]
    amount: Option<i32>,
    #[serde(default)]
    seconds: bool,
    #[serde(default)]
    global: bool,
    #[serde(default)]
    offset: i32,
    // IO (Input / Output)
    #[serde(default)]
    labels: Vec<String>,
    #[serde(default)]
    each: bool,
    #[serde(default)]
    empty_slots_only: bool,
    #[serde(default)]
    limits: Vec<LimitEntry>,
    #[serde(default)]
    except: Vec<String>,
    #[serde(default)]
    round_robin: RoundRobinMode,
    #[serde(default)]
    sides: Vec<IoSide>,
    #[serde(default)]
    each_side: bool,
    #[serde(default)]
    slots: String,
    // Legacy v0 IO fields
    #[serde(default)]
    quantity: Option<i32>,
    #[serde(default)]
    retain: Option<i32>,
    #[serde(default)]
    resources: Vec<String>,
    // If
    #[serde(default)]
    condition: String,
    #[serde(default)]
    rows: Vec<ConditionRow>,
    #[serde(default)]
    join_or: bool,
    #[serde(default = "default_true")]
    use_text: bool,
    // Comment
    #[serde(default)]
    text: String,
}

fn default_true() -> bool {
    true
}

impl Serialize for NodeSettings {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct TimerJson {
            #[serde(rename = "type")]
            kind: NodeType,
            amount: i32,
            seconds: bool,
            global: bool,
            offset: i32,
        }
        #[derive(Serialize)]
        struct EmptyJson {
            #[serde(rename = "type")]
            kind: NodeType,
        }
        #[derive(Serialize)]
        struct InputJson<'a> {
            #[serde(rename = "type")]
            kind: NodeType,
            labels: &'a [String],
            each: bool,
            limits: &'a [LimitEntry],
            except: &'a [String],
            round_robin: RoundRobinMode,
            sides: &'a [IoSide],
            each_side: bool,
            slots: &'a str,
        }
        #[derive(Serialize)]
        struct OutputJson<'a> {
            #[serde(rename = "type")]
            kind: NodeType,
            labels: &'a [String],
            each: bool,
            empty_slots_only: bool,
            limits: &'a [LimitEntry],
            except: &'a [String],
            round_robin: RoundRobinMode,
            sides: &'a [IoSide],
            each_side: bool,
            slots: &'a str,
        }
        #[derive(Serialize)]
        struct IfJson<'a> {
            #[serde(rename = "type")]
            kind: NodeType,
            condition: &'a str,
            rows: &'a [ConditionRow],
            join_or: bool,
            use_text: bool,
        }
        #[derive(Serialize)]
        struct ForgetJson<'a> {
            #[serde(rename = "type")]
            kind: NodeType,
            labels: &'a [String],
        }
        #[derive(Serialize)]
        struct CommentJson<'a> {
            #[serde(rename = "type")]
            kind: NodeType,
            text: &'a str,
        }

        match self {
            Self::Timer {
                amount,
                seconds,
                global,
                offset,
            } => TimerJson {
                kind: NodeType::TimerTrigger,
                amount: *amount,
                seconds: *seconds,
                global: *global,
                offset: *offset,
            }
            .serialize(serializer),
            Self::RedstonePulse => EmptyJson {
                kind: NodeType::RedstoneTrigger,
            }
            .serialize(serializer),
            Self::Input(io) => InputJson {
                kind: NodeType::Input,
                labels: &io.labels,
                each: io.each,
                limits: &io.limits,
                except: &io.except,
                round_robin: io.round_robin,
                sides: &io.sides,
                each_side: io.each_side,
                slots: &io.slots,
            }
            .serialize(serializer),
            Self::Output(io) => OutputJson {
                kind: NodeType::Output,
                labels: &io.labels,
                each: io.each,
                empty_slots_only: io.empty_slots_only,
                limits: &io.limits,
                except: &io.except,
                round_robin: io.round_robin,
                sides: &io.sides,
                each_side: io.each_side,
                slots: &io.slots,
            }
            .serialize(serializer),
            Self::If {
                condition,
                rows,
                join_or,
                use_text,
            } => IfJson {
                kind: NodeType::If,
                condition,
                rows,
                join_or: *join_or,
                use_text: *use_text,
            }
            .serialize(serializer),
            Self::Forget { labels } => ForgetJson {
                kind: NodeType::Forget,
                labels,
            }
            .serialize(serializer),
            Self::Comment { text } => CommentJson {
                kind: NodeType::Comment,
                text,
            }
            .serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for NodeSettings {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawSettings::deserialize(deserializer)?;
        let fold_legacy_limits = |mut limits: Vec<LimitEntry>, q: Option<i32>, r: Option<i32>, res: Vec<String>| {
            if limits.is_empty() {
                let entry = LimitEntry::new(q.unwrap_or(-1), r.unwrap_or(-1), res);
                if !entry.is_empty() {
                    limits.push(entry);
                }
            }
            limits
        };
        Ok(match raw.kind {
            NodeType::TimerTrigger => Self::Timer {
                amount: raw.amount.unwrap_or(MIN_TIMER_INTERVAL_TICKS),
                seconds: raw.seconds,
                global: raw.global,
                offset: raw.offset,
            },
            NodeType::RedstoneTrigger => Self::RedstonePulse,
            NodeType::Input => Self::Input(IoSettings {
                labels: raw.labels,
                each: raw.each,
                empty_slots_only: false,
                limits: fold_legacy_limits(raw.limits, raw.quantity, raw.retain, raw.resources),
                except: raw.except,
                round_robin: raw.round_robin,
                sides: raw.sides,
                each_side: raw.each_side,
                slots: raw.slots,
            }),
            NodeType::Output => Self::Output(IoSettings {
                labels: raw.labels,
                each: raw.each,
                empty_slots_only: raw.empty_slots_only,
                limits: fold_legacy_limits(raw.limits, raw.quantity, raw.retain, raw.resources),
                except: raw.except,
                round_robin: raw.round_robin,
                sides: raw.sides,
                each_side: raw.each_side,
                slots: raw.slots,
            }),
            NodeType::If => Self::If {
                condition: raw.condition,
                rows: raw.rows,
                join_or: raw.join_or,
                use_text: raw.use_text,
            },
            NodeType::Forget => Self::Forget { labels: raw.labels },
            NodeType::Comment => Self::Comment { text: raw.text },
        })
    }
}

// ============================================================================
// Graph model (BlueprintNode, BlueprintEdge, BlueprintGraph)
// ============================================================================

/// A positioned node on the blueprint canvas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlueprintNode {
    pub id: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    pub settings: NodeSettings,
}

impl BlueprintNode {
    /// Creates a node with default settings for `kind`.
    pub fn create(id: impl Into<String>, kind: NodeType, x: f64, y: f64) -> Self {
        Self {
            id: id.into(),
            x,
            y,
            settings: NodeSettings::default_for(kind),
        }
    }

    /// Type of this node.
    pub fn node_type(&self) -> NodeType {
        self.settings.node_type()
    }
}

/// Directed execution wire connecting an output pin to a node's `EXEC_IN`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlueprintEdge {
    pub from_node: String,
    pub from_pin: PinRole,
    pub to_node: String,
    pub to_pin: PinRole,
}

impl BlueprintEdge {
    pub fn touches(&self, node_id: &str) -> bool {
        self.from_node == node_id || self.to_node == node_id
    }

    pub fn touches_pin(&self, node_id: &str, pin: PinRole) -> bool {
        (self.from_node == node_id && self.from_pin == pin)
            || (self.to_node == node_id && self.to_pin == pin)
    }
}

/// Connection error translation keys matching upstream `BlueprintGraph.connect`.
pub mod connect_error {
    pub const NODE_MISSING: &str = "error.retrofactorymanager.node_missing";
    pub const SELF_CONNECT: &str = "error.retrofactorymanager.self_connect";
    pub const INVALID_SOURCE: &str = "error.retrofactorymanager.invalid_source";
    pub const NO_INPUT_PIN: &str = "error.retrofactorymanager.no_input_pin";
    pub const CYCLE: &str = "error.retrofactorymanager.cycle";
}

/// Full visual blueprint graph. Stores nodes in insertion order (matching upstream `LinkedHashMap`)
/// using a `BTreeMap` + `Vec` so iteration order is strictly deterministic.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlueprintGraph {
    pub name: String,
    nodes: BTreeMap<String, BlueprintNode>,
    order: Vec<String>,
    edges: Vec<BlueprintEdge>,
    next_id: u64,
}

impl BlueprintGraph {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            nodes: BTreeMap::new(),
            order: Vec::new(),
            edges: Vec::new(),
            next_id: 1,
        }
    }

    /// Generates the next deterministic UUID for this graph.
    pub fn alloc_id(&mut self) -> String {
        loop {
            let candidate = deterministic_uuid(self.next_id);
            self.next_id = self.next_id.saturating_add(1);
            if !self.nodes.contains_key(&candidate) {
                return candidate;
            }
        }
    }

    pub fn from_parts(
        name: impl Into<String>,
        nodes: Vec<BlueprintNode>,
        edges: Vec<BlueprintEdge>,
    ) -> Self {
        let mut g = Self::new(name);
        for node in nodes {
            g.add_node(node);
        }
        // Only retain edges whose endpoints exist and define the referenced pins (mirrors upstream).
        g.edges = edges
            .into_iter()
            .filter(|e| {
                let Some(src) = g.nodes.get(&e.from_node) else {
                    return false;
                };
                let Some(dst) = g.nodes.get(&e.to_node) else {
                    return false;
                };
                src.node_type().has_pin(e.from_pin) && dst.node_type().has_pin(e.to_pin)
            })
            .collect();
        g.next_id = (g.nodes.len() as u64).saturating_add(1);
        g
    }

    pub fn copy(&self) -> Self {
        self.clone()
    }

    pub fn restore_from(&mut self, other: &Self) {
        self.name = other.name.clone();
        self.nodes = other.nodes.clone();
        self.order = other.order.clone();
        self.edges = other.edges.clone();
        self.next_id = other.next_id;
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    pub fn node(&self, id: &str) -> Option<&BlueprintNode> {
        self.nodes.get(id)
    }

    pub fn node_mut(&mut self, id: &str) -> Option<&mut BlueprintNode> {
        self.nodes.get_mut(id)
    }

    pub fn nodes(&self) -> impl Iterator<Item = &BlueprintNode> {
        self.order.iter().filter_map(|id| self.nodes.get(id))
    }

    pub fn nodes_vec(&self) -> Vec<&BlueprintNode> {
        self.nodes().collect()
    }

    /// Returns the 1-based node id in insertion order for human-friendly CLI indexing.
    pub fn node_id_at_index(&self, one_based: usize) -> Option<String> {
        if one_based == 0 {
            return None;
        }
        self.order.get(one_based - 1).cloned()
    }

    /// Returns the 1-based insertion-order index for `id`, if present.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.order.iter().position(|k| k == id).map(|i| i + 1)
    }

    pub fn edges(&self) -> &[BlueprintEdge] {
        &self.edges
    }

    pub fn add_node(&mut self, node: BlueprintNode) {
        let id = node.id.clone();
        if self.nodes.insert(id.clone(), node).is_none() {
            self.order.push(id);
        }
    }

    pub fn add_new_node(&mut self, kind: NodeType, x: f64, y: f64) -> String {
        let id = self.alloc_id();
        self.add_node(BlueprintNode::create(id.clone(), kind, x, y));
        id
    }

    pub fn remove_nodes(&mut self, ids: &[String]) {
        let set: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
        self.nodes.retain(|id, _| !set.contains(id.as_str()));
        self.order.retain(|id| !set.contains(id.as_str()));
        self.edges
            .retain(|e| !set.contains(e.from_node.as_str()) && !set.contains(e.to_node.as_str()));
    }

    pub fn edge_from(&self, node_id: &str, pin: PinRole) -> Option<&BlueprintEdge> {
        self.edges
            .iter()
            .find(|e| e.from_node == node_id && e.from_pin == pin)
    }

    pub fn edge_into(&self, node_id: &str) -> Option<&BlueprintEdge> {
        self.edges.iter().find(|e| e.to_node == node_id)
    }

    pub fn disconnect(&mut self, node_id: &str, pin: PinRole) -> bool {
        let before = self.edges.len();
        self.edges.retain(|e| !e.touches_pin(node_id, pin));
        self.edges.len() != before
    }

    pub fn remove_edge(&mut self, edge: &BlueprintEdge) -> bool {
        if let Some(pos) = self.edges.iter().position(|e| e == edge) {
            self.edges.remove(pos);
            true
        } else {
            false
        }
    }

    /// Connects `(from_node, from_pin)` to `(to_node, EXEC_IN)`.
    ///
    /// Replaces any existing wire leaving `(from_node, from_pin)` or entering `to_node`.
    /// Returns `Err(translation_key)` matching upstream `BlueprintGraph.connect`.
    pub fn connect(
        &mut self,
        from_node: &str,
        from_pin: PinRole,
        to_node: &str,
    ) -> Result<(), &'static str> {
        let Some(src) = self.nodes.get(from_node) else {
            return Err(connect_error::NODE_MISSING);
        };
        let Some(dst) = self.nodes.get(to_node) else {
            return Err(connect_error::NODE_MISSING);
        };
        if from_node == to_node {
            return Err(connect_error::SELF_CONNECT);
        }
        if !from_pin.is_output() || !src.node_type().has_pin(from_pin) {
            return Err(connect_error::INVALID_SOURCE);
        }
        if !dst.node_type().has_pin(PinRole::ExecIn) {
            return Err(connect_error::NO_INPUT_PIN);
        }
        if self.reaches(to_node, from_node) {
            return Err(connect_error::CYCLE);
        }
        self.edges
            .retain(|e| !(e.from_node == from_node && e.from_pin == from_pin) && e.to_node != to_node);
        self.edges.push(BlueprintEdge {
            from_node: from_node.to_string(),
            from_pin,
            to_node: to_node.to_string(),
            to_pin: PinRole::ExecIn,
        });
        Ok(())
    }

    fn reaches(&self, start: &str, target: &str) -> bool {
        let mut visited = BTreeSet::new();
        let mut stack = vec![start];
        while let Some(curr) = stack.pop() {
            if curr == target {
                return true;
            }
            if !visited.insert(curr) {
                continue;
            }
            for e in &self.edges {
                if e.from_node == curr {
                    stack.push(e.to_node.as_str());
                }
            }
        }
        false
    }

    /// Trigger nodes (`TIMER_TRIGGER` / `REDSTONE_TRIGGER`) in deterministic insertion order.
    pub fn triggers(&self) -> Vec<&BlueprintNode> {
        self.nodes()
            .filter(|n| n.node_type().is_trigger())
            .collect()
    }
}

#[derive(Serialize, Deserialize)]
struct GraphWire {
    #[serde(default)]
    name: String,
    #[serde(default)]
    nodes: Vec<BlueprintNode>,
    #[serde(default)]
    edges: Vec<BlueprintEdge>,
}

impl Serialize for BlueprintGraph {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let nodes: Vec<BlueprintNode> = self.nodes().cloned().collect();
        GraphWire {
            name: self.name.clone(),
            nodes,
            edges: self.edges.clone(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for BlueprintGraph {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = GraphWire::deserialize(deserializer)?;
        Ok(Self::from_parts(wire.name, wire.nodes, wire.edges))
    }
}

// ============================================================================
// SFML Generator (mirrors upstream `SfmlGenerator`)
// ============================================================================

pub mod sfml_gen {
    use super::*;

    const INDENT: &str = "    ";

    /// Exact 64 reserved SFML keywords from upstream `SfmlGenerator.KEYWORDS`.
    pub const KEYWORDS: [&str; 64] = [
        "IF", "THEN", "ELSE", "HAS", "OVERALL", "SOME", "ONE", "LONE", "TRUE", "FALSE", "NOT",
        "AND", "OR", "GT", "LT", "EQ", "LE", "GE", "FROM", "TO", "INPUT", "OUTPUT", "WHERE",
        "SLOTS", "SLOT", "RETAIN", "EACH", "EXCEPT", "FORGET", "EMPTY", "IN", "WITHOUT", "WITH",
        "TAG", "ROUND", "ROBIN", "BY", "LABEL", "BLOCK", "TOP", "BOTTOM", "NORTH", "EAST", "SOUTH",
        "WEST", "SIDE", "LEFT", "RIGHT", "FRONT", "BACK", "NULL", "TICKS", "TICK", "SECONDS",
        "SECOND", "GLOBAL", "G", "PLUS", "REDSTONE", "PULSE", "DO", "END", "NAME", "EVERY",
    ];

    /// Generated SFML output paired with 1-based line-to-node-id ownership map.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Generated {
        pub text: String,
        pub line_owners: BTreeMap<usize, String>,
    }

    struct Emitter {
        buf: String,
        owners: BTreeMap<usize, String>,
        line: usize,
    }

    impl Emitter {
        fn new() -> Self {
            Self {
                buf: String::new(),
                owners: BTreeMap::new(),
                line: 1,
            }
        }

        fn line(&mut self, text: &str, owner: Option<&str>) {
            if let Some(id) = owner {
                self.owners.insert(self.line, id.to_string());
            }
            self.buf.push_str(text);
            self.buf.push('\n');
            self.line += 1;
        }

        fn blank(&mut self) {
            self.buf.push('\n');
            self.line += 1;
        }

        fn finish(self) -> Generated {
            let trimmed = self.buf.trim().to_string();
            let mut skipped_newlines = 0usize;
            for ch in self.buf.chars() {
                if !ch.is_whitespace() {
                    break;
                }
                if ch == '\n' {
                    skipped_newlines += 1;
                }
            }
            if skipped_newlines == 0 {
                return Generated {
                    text: trimmed,
                    line_owners: self.owners,
                };
            }
            let adjusted = self
                .owners
                .into_iter()
                .filter_map(|(k, v)| k.checked_sub(skipped_newlines).map(|nk| (nk, v)))
                .collect();
            Generated {
                text: trimmed,
                line_owners: adjusted,
            }
        }
    }

    /// Generates plain SFML program text for `graph`.
    pub fn generate(graph: &BlueprintGraph) -> String {
        generate_detailed(graph).text
    }

    /// Generates SFML program text plus 1-based line-to-node ownership map.
    pub fn generate_detailed(graph: &BlueprintGraph) -> Generated {
        let mut emitter = Emitter::new();
        if !graph.name.trim().is_empty() {
            let clean = graph.name.replace('"', "");
            emitter.line(&format!("NAME \"{clean}\""), None);
            emitter.blank();
        }
        let triggers = graph.triggers();
        for (idx, trig) in triggers.iter().enumerate() {
            if idx > 0 {
                emitter.blank();
            }
            emitter.line(&trigger_header(trig), Some(&trig.id));
            let first = graph.edge_from(&trig.id, PinRole::ExecOut);
            emit_chain(graph, first, 1, &mut emitter);
            emitter.line("END", Some(&trig.id));
        }
        emitter.finish()
    }

    fn trigger_header(node: &BlueprintNode) -> String {
        match &node.settings {
            NodeSettings::Timer {
                amount,
                seconds,
                global,
                offset,
            } => {
                let mut s = format!("EVERY {amount}");
                if *global {
                    s.push_str(" GLOBAL");
                }
                if *offset > 0 {
                    s.push_str(&format!(" + {offset}"));
                }
                s.push_str(if *seconds { " SECONDS" } else { " TICKS" });
                s.push_str(" DO");
                s
            }
            _ => "EVERY REDSTONE PULSE DO".to_string(),
        }
    }

    fn emit_chain<'a>(
        graph: &'a BlueprintGraph,
        mut next_edge: Option<&'a BlueprintEdge>,
        depth: usize,
        emitter: &mut Emitter,
    ) {
        let indent = INDENT.repeat(depth);
        let mut guard = 0usize;
        while let Some(edge) = next_edge {
            guard += 1;
            if guard > graph.node_count() + 1 {
                break;
            }
            let Some(node) = graph.node(&edge.to_node) else {
                return;
            };
            match &node.settings {
                NodeSettings::Input(io) => {
                    let mut line = format!("{indent}INPUT");
                    append_limits(&mut line, io);
                    line.push_str(" FROM ");
                    if io.each {
                        line.push_str("EACH ");
                    }
                    line.push_str(&label_access(&io.labels));
                    append_round_robin(&mut line, io);
                    append_sides(&mut line, io);
                    append_slots(&mut line, io);
                    emitter.line(&line, Some(&node.id));
                }
                NodeSettings::Output(io) => {
                    let mut line = format!("{indent}OUTPUT");
                    append_limits(&mut line, io);
                    line.push_str(" TO ");
                    if io.empty_slots_only {
                        line.push_str("EMPTY SLOTS IN ");
                    }
                    if io.each {
                        line.push_str("EACH ");
                    }
                    line.push_str(&label_access(&io.labels));
                    append_round_robin(&mut line, io);
                    append_sides(&mut line, io);
                    append_slots(&mut line, io);
                    emitter.line(&line, Some(&node.id));
                }
                NodeSettings::Forget { labels } => {
                    let mut line = format!("{indent}FORGET");
                    if !labels.is_empty() {
                        line.push(' ');
                        line.push_str(&label_access(labels));
                    }
                    emitter.line(&line, Some(&node.id));
                }
                NodeSettings::Comment { text } => {
                    for l in text.lines() {
                        emitter.line(&format!("{indent}-- {l}"), Some(&node.id));
                    }
                }
                NodeSettings::If {
                    condition,
                    rows,
                    join_or,
                    use_text,
                } => {
                    let cond = NodeSettings::if_condition_sfml(condition, rows, *join_or, *use_text);
                    emitter.line(&format!("{indent}IF {cond} THEN"), Some(&node.id));
                    let true_edge = graph.edge_from(&node.id, PinRole::TrueOut);
                    emit_chain(graph, true_edge, depth + 1, emitter);
                    if let Some(false_edge) = graph.edge_from(&node.id, PinRole::FalseOut) {
                        emitter.line(&format!("{indent}ELSE"), Some(&node.id));
                        emit_chain(graph, Some(false_edge), depth + 1, emitter);
                    }
                    emitter.line(&format!("{indent}END"), Some(&node.id));
                }
                NodeSettings::Timer { .. } | NodeSettings::RedstonePulse => {}
            }
            next_edge = graph.edge_from(&node.id, node.node_type().continuation_pin());
        }
    }

    fn append_limits(out: &mut String, io: &IoSettings) {
        let active: Vec<String> = io.active_limits().into_iter().map(LimitEntry::to_sfml).collect();
        if !active.is_empty() {
            out.push(' ');
            out.push_str(&active.join(", "));
        }
        if !io.except.is_empty() {
            out.push_str(" EXCEPT ");
            out.push_str(&io.except.join(", "));
        }
    }

    fn append_round_robin(out: &mut String, io: &IoSettings) {
        if io.round_robin != RoundRobinMode::None {
            out.push(' ');
            out.push_str(io.round_robin.sfml());
        }
    }

    fn append_sides(out: &mut String, io: &IoSettings) {
        if io.each_side {
            out.push_str(" EACH SIDE");
        } else if !io.sides.is_empty() {
            let names: Vec<&str> = io.sides.iter().copied().map(IoSide::sfml_name).collect();
            out.push(' ');
            out.push_str(&names.join(", "));
            out.push_str(" SIDE");
        }
    }

    fn append_slots(out: &mut String, io: &IoSettings) {
        if !io.slots.trim().is_empty() {
            out.push_str(" SLOTS ");
            out.push_str(io.slots.trim());
        }
    }

    fn label_access(labels: &[String]) -> String {
        if labels.is_empty() {
            return "_unset".to_string();
        }
        labels
            .iter()
            .map(|l| quote_label(l))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Quotes a label if it is not a bare identifier or collides with a reserved SFML keyword.
    pub fn quote_label(label: &str) -> String {
        let is_ident = !label.is_empty()
            && label
                .bytes()
                .next()
                .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if is_ident && !KEYWORDS.contains(&label.to_ascii_uppercase().as_str()) {
            return label.to_string();
        }
        let escaped = label.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{escaped}\"")
    }
}

// ============================================================================
// GraphSerde (exact `-- rfm:graph:v1 <base64(gzip(json))>` format)
// ============================================================================

pub mod graph_serde {
    use super::*;

    /// Serializes `graph` to a single `-- rfm:graph:v1 <base64(gzip(json))>` comment line.
    pub fn embed(graph: &BlueprintGraph) -> Result<String, String> {
        let json = serde_json::to_string(graph).map_err(|e| format!("encode json: {e}"))?;
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(json.as_bytes())
            .map_err(|e| format!("gzip write: {e}"))?;
        let compressed = encoder.finish().map_err(|e| format!("gzip finish: {e}"))?;
        Ok(format!("{GRAPH_MARKER}{}", BASE64.encode(compressed)))
    }

    /// Extracts an embedded `BlueprintGraph` from an SFML program string, if present and valid.
    pub fn extract(program: &str) -> Option<BlueprintGraph> {
        let marker_trimmed = GRAPH_MARKER.trim();
        for line in program.split('\n') {
            let trimmed = line.trim();
            if !trimmed.starts_with(marker_trimmed) || trimmed.len() <= marker_trimmed.len() {
                continue;
            }
            let payload = trimmed[marker_trimmed.len()..].trim();
            let Ok(compressed) = BASE64.decode(payload) else {
                continue;
            };
            let mut decoder = GzDecoder::new(compressed.as_slice());
            let mut json = String::new();
            if decoder.read_to_string(&mut json).is_err() {
                continue;
            }
            if let Ok(graph) = serde_json::from_str::<BlueprintGraph>(&json) {
                return Some(graph);
            }
        }
        None
    }

    /// Removes all `-- rfm:graph:v1 ...` lines from `program`.
    pub fn strip(program: &str) -> String {
        let marker_trimmed = GRAPH_MARKER.trim();
        program
            .lines()
            .filter(|l| !l.trim().starts_with(marker_trimmed))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string()
    }

    /// Returns the program text with any prior graph marker replaced by `graph`.
    pub fn embed_into_program(program: &str, graph: &BlueprintGraph) -> Result<String, String> {
        let clean = strip(program);
        let marker = embed(graph)?;
        if clean.is_empty() {
            Ok(marker)
        } else {
            Ok(format!("{clean}\n\n{marker}"))
        }
    }
}

// ============================================================================
// SFML Importer (clean-room parser matching upstream `SfmlImporter` layout)
// ============================================================================

pub mod sfml_import {
    use super::*;

    /// Result of importing text SFML into a `BlueprintGraph`.
    #[derive(Clone, Debug, PartialEq)]
    pub struct ImportResult {
        pub graph: BlueprintGraph,
        pub lossless: bool,
        pub notes: Vec<String>,
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Token {
        Word(String),
        Quoted(String),
        Symbol(char),
    }

    fn tokenize(input: &str) -> Vec<Token> {
        let mut tokens = Vec::new();
        let chars: Vec<char> = input.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c.is_whitespace() {
                i += 1;
                continue;
            }
            if c == '-' && i + 1 < chars.len() && chars[i + 1] == '-' {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            if c == '"' {
                i += 1;
                let mut s = String::new();
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 1;
                    }
                    s.push(chars[i]);
                    i += 1;
                }
                if i < chars.len() {
                    i += 1;
                }
                tokens.push(Token::Quoted(s));
                continue;
            }
            if matches!(c, '(' | ')' | ',' | '+') {
                tokens.push(Token::Symbol(c));
                i += 1;
                continue;
            }
            // Read word token (allow :, #, -, *, ., =, <, >)
            if matches!(c, '>' | '<' | '=') {
                let mut op = String::from(c);
                if i + 1 < chars.len() && chars[i + 1] == '=' {
                    op.push('=');
                    i += 1;
                }
                i += 1;
                tokens.push(Token::Word(op));
                continue;
            }
            let start = i;
            while i < chars.len()
                && !chars[i].is_whitespace()
                && !matches!(chars[i], '(' | ')' | ',' | '+' | '"' | '>' | '<' | '=')
            {
                if chars[i] == '-' && i + 1 < chars.len() && chars[i + 1] == '-' {
                    break;
                }
                i += 1;
            }
            if i > start {
                let word: String = chars[start..i].iter().collect();
                tokens.push(Token::Word(word));
            } else {
                i += 1;
            }
        }
        tokens
    }

    struct Parser {
        tokens: Vec<Token>,
        pos: usize,
        notes: Vec<String>,
    }

    impl Parser {
        fn peek(&self) -> Option<&Token> {
            self.tokens.get(self.pos)
        }

        fn peek_kw(&self, kw: &str) -> bool {
            matches!(self.peek(), Some(Token::Word(w)) if w.eq_ignore_ascii_case(kw))
        }

        fn next(&mut self) -> Option<Token> {
            let t = self.tokens.get(self.pos).cloned();
            if t.is_some() {
                self.pos += 1;
            }
            t
        }

        fn consume_kw(&mut self, kw: &str) -> bool {
            if self.peek_kw(kw) {
                self.pos += 1;
                true
            } else {
                false
            }
        }

        fn peek_sym(&self, sym: char) -> bool {
            matches!(self.peek(), Some(Token::Symbol(c)) if *c == sym)
        }

        fn consume_sym(&mut self, sym: char) -> bool {
            if self.peek_sym(sym) {
                self.pos += 1;
                true
            } else {
                false
            }
        }

        fn next_string(&mut self) -> Option<String> {
            match self.next()? {
                Token::Word(w) | Token::Quoted(w) => Some(w),
                Token::Symbol(_) => None,
            }
        }
    }

    fn canonicalize(sfml: &str) -> String {
        let stripped: String = sfml
            .lines()
            .filter(|l| !l.trim().starts_with("--"))
            .collect::<Vec<_>>()
            .join(" ");
        stripped
            .replace(['(', ')'], "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_uppercase()
    }

    /// Parses an SFML program string (or embedded `-- rfm:graph:v1` line) into a blueprint graph.
    pub fn import_program(raw: &str) -> Option<ImportResult> {
        if raw.trim().is_empty() {
            return None;
        }
        // If an embedded graph exists, preserve its exact node positions and settings losslessly.
        if let Some(graph) = graph_serde::extract(raw) {
            return Some(ImportResult {
                graph,
                lossless: true,
                notes: Vec::new(),
            });
        }

        let tokens = tokenize(&graph_serde::strip(raw));
        if tokens.is_empty() {
            return None;
        }
        let mut p = Parser {
            tokens,
            pos: 0,
            notes: Vec::new(),
        };
        let mut graph = BlueprintGraph::new("");

        if p.consume_kw("NAME") {
            if let Some(name) = p.next_string() {
                graph.name = name;
            }
        }

        let mut trigger_y = 0.0;
        let mut saw_trigger = false;
        while p.peek().is_some() {
            if !p.consume_kw("EVERY") {
                return None;
            }
            saw_trigger = true;
            let trig_id = if p.consume_kw("REDSTONE") {
                let _ = p.consume_kw("PULSE");
                let _ = p.consume_kw("DO");
                graph.add_new_node(NodeType::RedstoneTrigger, 0.0, trigger_y)
            } else {
                let amount: i32 = p.next_string()?.parse().ok()?;
                let global = p.consume_kw("GLOBAL") || p.consume_kw("G");
                let mut offset = 0i32;
                if p.consume_sym('+') || p.consume_kw("PLUS") {
                    offset = p.next_string()?.parse().ok()?;
                }
                let seconds = if p.consume_kw("SECONDS") || p.consume_kw("SECOND") {
                    true
                } else {
                    let _ = p.consume_kw("TICKS") || p.consume_kw("TICK");
                    false
                };
                let _ = p.consume_kw("DO");
                let id = graph.alloc_id();
                graph.add_node(BlueprintNode {
                    id: id.clone(),
                    x: 0.0,
                    y: trigger_y,
                    settings: NodeSettings::Timer {
                        amount,
                        seconds,
                        global,
                        offset,
                    },
                });
                id
            };

            let _ = parse_block(
                &mut p,
                &mut graph,
                &trig_id,
                PinRole::ExecOut,
                NODE_SPACING_X,
                trigger_y,
            );
            let _ = p.consume_kw("END");
            trigger_y += TRIGGER_SPACING_Y;
        }

        if !saw_trigger {
            return None;
        }

        let regen = sfml_gen::generate(&graph);
        let lossless = p.notes.is_empty() && canonicalize(raw) == canonicalize(&regen);
        Some(ImportResult {
            graph,
            lossless,
            notes: p.notes,
        })
    }

    fn parse_block(
        p: &mut Parser,
        graph: &mut BlueprintGraph,
        prev_id: &str,
        mut prev_pin: PinRole,
        mut x: f64,
        y: f64,
    ) -> usize {
        let mut count = 0usize;
        let mut prev_id = prev_id.to_string();
        while let Some(tok) = p.peek().cloned() {
            if matches!(&tok, Token::Word(w) if w.eq_ignore_ascii_case("END") || w.eq_ignore_ascii_case("ELSE"))
            {
                break;
            }
            if p.consume_kw("INPUT") {
                let mut io = IoSettings::default();
                parse_limits_and_except(p, &mut io, true);
                let _ = p.consume_kw("FROM");
                parse_label_access(p, &mut io);
                let id = graph.alloc_id();
                graph.add_node(BlueprintNode {
                    id: id.clone(),
                    x,
                    y,
                    settings: NodeSettings::Input(io),
                });
                let _ = graph.connect(&prev_id, prev_pin, &id);
                prev_id = id;
                prev_pin = PinRole::ExecOut;
                x += NODE_SPACING_X;
                count += 1;
            } else if p.consume_kw("OUTPUT") {
                let mut io = IoSettings::default();
                parse_limits_and_except(p, &mut io, false);
                let _ = p.consume_kw("TO");
                if p.consume_kw("EMPTY") {
                    let _ = p.consume_kw("SLOTS");
                    let _ = p.consume_kw("IN");
                    io.empty_slots_only = true;
                }
                parse_label_access(p, &mut io);
                let id = graph.alloc_id();
                graph.add_node(BlueprintNode {
                    id: id.clone(),
                    x,
                    y,
                    settings: NodeSettings::Output(io),
                });
                let _ = graph.connect(&prev_id, prev_pin, &id);
                prev_id = id;
                prev_pin = PinRole::ExecOut;
                x += NODE_SPACING_X;
                count += 1;
            } else if p.consume_kw("FORGET") {
                let mut labels = Vec::new();
                while let Some(t) = p.peek() {
                    if matches!(t, Token::Word(w) if is_statement_or_block_kw(w)) {
                        break;
                    }
                    if p.consume_sym(',') {
                        continue;
                    }
                    if let Some(l) = p.next_string() {
                        labels.push(l);
                    } else {
                        break;
                    }
                }
                let id = graph.alloc_id();
                graph.add_node(BlueprintNode {
                    id: id.clone(),
                    x,
                    y,
                    settings: NodeSettings::Forget { labels },
                });
                let _ = graph.connect(&prev_id, prev_pin, &id);
                prev_id = id;
                prev_pin = PinRole::ExecOut;
                x += NODE_SPACING_X;
                count += 1;
            } else if p.consume_kw("IF") {
                let mut cond_tokens = Vec::new();
                while let Some(t) = p.peek() {
                    if matches!(t, Token::Word(w) if w.eq_ignore_ascii_case("THEN")) {
                        break;
                    }
                    cond_tokens.push(p.next().unwrap());
                }
                let _ = p.consume_kw("THEN");
                let settings = parse_condition_tokens(&cond_tokens);
                let id = graph.alloc_id();
                graph.add_node(BlueprintNode {
                    id: id.clone(),
                    x,
                    y,
                    settings,
                });
                let _ = graph.connect(&prev_id, prev_pin, &id);
                let t_count = parse_block(
                    p,
                    graph,
                    &id,
                    PinRole::TrueOut,
                    x + NODE_SPACING_X,
                    y - BRANCH_SPACING_Y,
                );
                let mut f_count = 0usize;
                if p.consume_kw("ELSE") {
                    f_count = parse_block(
                        p,
                        graph,
                        &id,
                        PinRole::FalseOut,
                        x + NODE_SPACING_X,
                        y + BRANCH_SPACING_Y,
                    );
                }
                let _ = p.consume_kw("END");
                prev_id = id;
                prev_pin = PinRole::AfterOut;
                x += NODE_SPACING_X * (1 + t_count.max(f_count)) as f64;
                count += 1;
            } else if let Some(Token::Word(w)) = p.next() {
                p.notes.push(format!("Unsupported statement: {w}"));
            }
        }
        count
    }

    fn is_statement_or_block_kw(w: &str) -> bool {
        matches!(
            w.to_ascii_uppercase().as_str(),
            "INPUT" | "OUTPUT" | "IF" | "ELSE" | "END" | "FORGET" | "EVERY" | "NAME"
        )
    }

    fn parse_limits_and_except(p: &mut Parser, io: &mut IoSettings, _is_input: bool) {
        let mut limits = Vec::new();
        while let Some(t) = p.peek() {
            if matches!(t, Token::Word(w) if matches!(w.to_ascii_uppercase().as_str(), "FROM" | "TO" | "EXCEPT"))
            {
                break;
            }
            let mut entry = LimitEntry::empty();
            // Optional quantity
            if let Some(Token::Word(w)) = p.peek() {
                if let Ok(q) = w.parse::<i32>() {
                    entry.quantity = q;
                    p.next();
                }
            }
            // Optional RETAIN <n>
            if p.consume_kw("RETAIN") {
                if let Some(Token::Word(w)) = p.peek() {
                    if let Ok(r) = w.parse::<i32>() {
                        entry.retain = r;
                        p.next();
                    }
                }
            }
            // Resource identifiers separated by OR
            while let Some(Token::Word(w)) = p.peek() {
                let upper = w.to_ascii_uppercase();
                if matches!(upper.as_str(), "FROM" | "TO" | "EXCEPT" | "WITH" | "WITHOUT") {
                    break;
                }
                if upper == "OR" {
                    p.next();
                    continue;
                }
                entry.resources.push(w.clone());
                p.next();
            }
            // Optional WITH / WITHOUT tag filter
            if p.peek_kw("WITH") || p.peek_kw("WITHOUT") {
                let mode = if p.consume_kw("WITHOUT") {
                    TagMode::Without
                } else {
                    p.consume_kw("WITH");
                    TagMode::With
                };
                let has_paren = p.consume_sym('(');
                let mut tags = Vec::new();
                let mut saw_and = false;
                let mut saw_or = false;
                let mut complex = false;
                if has_paren {
                    let mut depth = 1usize;
                    while let Some(tok) = p.peek().cloned() {
                        if matches!(tok, Token::Symbol(')')) {
                            p.next();
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                            continue;
                        }
                        if matches!(tok, Token::Symbol('(')) {
                            complex = true;
                            depth += 1;
                            p.next();
                            continue;
                        }
                        if p.consume_kw("AND") {
                            saw_and = true;
                            continue;
                        }
                        if p.consume_kw("OR") {
                            saw_or = true;
                            continue;
                        }
                        if let Some(tag) = p.next_string() {
                            tags.push(tag.trim_start_matches('#').to_string());
                        } else {
                            break;
                        }
                    }
                } else if let Some(tag) = p.next_string() {
                    tags.push(tag.trim_start_matches('#').to_string());
                }
                if complex || (saw_and && saw_or) {
                    p.notes
                        .push("A WITH tag expression was too complex to import and was dropped".to_string());
                } else if !tags.is_empty() {
                    entry.tag_mode = mode;
                    entry.tags = tags;
                    entry.tags_or = saw_or;
                }
            }
            if !entry.is_empty() {
                limits.push(entry);
            }
            if !p.consume_sym(',') {
                break;
            }
        }
        io.limits = limits;
        if p.consume_kw("EXCEPT") {
            while let Some(t) = p.peek() {
                if matches!(t, Token::Word(w) if matches!(w.to_ascii_uppercase().as_str(), "FROM" | "TO"))
                {
                    break;
                }
                if p.consume_sym(',') {
                    continue;
                }
                if let Some(res) = p.next_string() {
                    io.except.push(res);
                } else {
                    break;
                }
            }
        }
    }

    fn parse_label_access(p: &mut Parser, io: &mut IoSettings) {
        if p.consume_kw("EACH") {
            io.each = true;
        }
        // Labels
        while let Some(t) = p.peek() {
            if matches!(t, Token::Word(w) if is_clause_kw(w) || IoSide::from_sfml(w).is_some()) {
                break;
            }
            if p.consume_sym(',') {
                continue;
            }
            if let Some(label) = p.next_string() {
                io.labels.push(label);
            } else {
                break;
            }
        }
        // Trailing clauses: ROUND ROBIN BY ..., EACH SIDE, <sides> SIDE, SLOTS ...
        while let Some(tok) = p.peek().cloned() {
            if p.consume_kw("ROUND") {
                let _ = p.consume_kw("ROBIN");
                let _ = p.consume_kw("BY");
                if p.consume_kw("LABEL") {
                    io.round_robin = RoundRobinMode::ByLabel;
                } else if p.consume_kw("BLOCK") {
                    io.round_robin = RoundRobinMode::ByBlock;
                }
            } else if p.consume_kw("EACH") {
                let _ = p.consume_kw("SIDE");
                io.each_side = true;
            } else if p.consume_kw("SLOTS") || p.consume_kw("SLOT") {
                let mut slots = Vec::new();
                while let Some(st) = p.peek() {
                    if matches!(st, Token::Word(w) if is_statement_or_block_kw(w) || is_clause_kw(w)) {
                        break;
                    }
                    if p.consume_sym(',') {
                        continue;
                    }
                    if let Some(s) = p.next_string() {
                        slots.push(s);
                    } else {
                        break;
                    }
                }
                io.slots = slots.join(", ");
            } else if let Token::Word(w) = &tok {
                if let Some(side) = IoSide::from_sfml(w) {
                    io.sides.push(side);
                    p.next();
                    let _ = p.consume_sym(',');
                    let _ = p.consume_kw("SIDE");
                } else if w.eq_ignore_ascii_case("SIDE") {
                    p.next();
                } else {
                    break;
                }
            } else {
                break;
            }
        }
    }

    fn is_clause_kw(w: &str) -> bool {
        matches!(
            w.to_ascii_uppercase().as_str(),
            "ROUND" | "ROBIN" | "BY" | "EACH" | "SIDE" | "SLOTS" | "SLOT" | "INPUT" | "OUTPUT" | "IF" | "ELSE" | "END" | "FORGET" | "EVERY" | "NAME"
        )
    }

    fn parse_condition_tokens(tokens: &[Token]) -> NodeSettings {
        let raw_text = tokens
            .iter()
            .map(|t| match t {
                Token::Word(w) => w.clone(),
                Token::Quoted(q) => format!("\"{q}\""),
                Token::Symbol(c) => c.to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ");

        // Try flattening simple AND-only or OR-only sequences into ConditionRows.
        let mut saw_and = false;
        let mut saw_or = false;
        let mut groups: Vec<Vec<&Token>> = vec![Vec::new()];
        for t in tokens {
            match t {
                Token::Word(w) if w.eq_ignore_ascii_case("AND") => {
                    saw_and = true;
                    groups.push(Vec::new());
                }
                Token::Word(w) if w.eq_ignore_ascii_case("OR") => {
                    saw_or = true;
                    groups.push(Vec::new());
                }
                Token::Symbol('(' | ')') => {
                    return NodeSettings::If {
                        condition: raw_text,
                        rows: Vec::new(),
                        join_or: false,
                        use_text: true,
                    };
                }
                other => {
                    if let Some(last) = groups.last_mut() {
                        last.push(other);
                    }
                }
            }
        }
        if saw_and && saw_or {
            return NodeSettings::If {
                condition: raw_text,
                rows: Vec::new(),
                join_or: false,
                use_text: true,
            };
        }

        let mut rows = Vec::new();
        for g in groups {
            if let Some(row) = parse_condition_leaf(&g) {
                rows.push(row);
            } else {
                return NodeSettings::If {
                    condition: raw_text,
                    rows: Vec::new(),
                    join_or: false,
                    use_text: true,
                };
            }
        }
        NodeSettings::If {
            condition: String::new(),
            rows,
            join_or: saw_or,
            use_text: false,
        }
    }

    fn parse_condition_leaf(tokens: &[&Token]) -> Option<ConditionRow> {
        let mut i = 0;
        let mut negate = false;
        while let Some(Token::Word(w)) = tokens.get(i) {
            if w.eq_ignore_ascii_case("NOT") {
                negate = !negate;
                i += 1;
            } else {
                break;
            }
        }
        let rest = &tokens[i..];
        let word_at = |idx: usize| -> Option<&str> {
            match rest.get(idx)? {
                Token::Word(w) | Token::Quoted(w) => Some(w.as_str()),
                Token::Symbol(_) => None,
            }
        };
        if rest.len() == 3 && word_at(0)?.eq_ignore_ascii_case("REDSTONE") {
            let cmp = normalize_cmp(word_at(1)?)?;
            let amount: i32 = word_at(2)?.parse().ok()?;
            return Some(ConditionRow {
                redstone: true,
                negate,
                set_op: String::new(),
                label: String::new(),
                comparison: cmp.to_string(),
                amount,
                resource: String::new(),
            });
        }
        let mut idx = 0;
        let mut set_op = String::new();
        if let Some(w) = word_at(idx) {
            let upper = w.to_ascii_uppercase();
            if matches!(
                upper.as_str(),
                "OVERALL" | "SOME" | "EVERY" | "EACH" | "ONE" | "LONE"
            ) {
                if upper != "OVERALL" {
                    set_op = upper;
                }
                idx += 1;
            }
        }
        let label = word_at(idx)?.to_string();
        idx += 1;
        if !word_at(idx)?.eq_ignore_ascii_case("HAS") {
            return None;
        }
        idx += 1;
        let cmp = normalize_cmp(word_at(idx)?)?;
        idx += 1;
        let amount: i32 = word_at(idx)?.parse().ok()?;
        idx += 1;
        let resource = word_at(idx).unwrap_or("").to_string();
        if idx + 1 < rest.len() {
            return None;
        }
        Some(ConditionRow {
            redstone: false,
            negate,
            set_op,
            label,
            comparison: cmp.to_string(),
            amount,
            resource,
        })
    }

    fn normalize_cmp(raw: &str) -> Option<&'static str> {
        match raw.to_ascii_uppercase().as_str() {
            ">" | "GT" => Some(">"),
            "<" | "LT" => Some("<"),
            "=" | "==" | "EQ" => Some("="),
            ">=" | "GE" => Some(">="),
            "<=" | "LE" => Some("<="),
            _ => None,
        }
    }
}

// ============================================================================
// Summaries, NodeLayout, & Geometry Helpers
// ============================================================================

/// Generates human-readable summary lines for a node card (mirrors `NodeSummaries`).
pub fn summary_lines(settings: &NodeSettings) -> Vec<String> {
    match settings {
        NodeSettings::Timer {
            amount,
            seconds,
            global,
            offset,
        } => {
            let off = if *offset > 0 {
                format!(" +{offset}")
            } else {
                String::new()
            };
            let unit = if *seconds { "seconds" } else { "ticks" };
            let line = if *global {
                format!("Every {amount} global{off} {unit}")
            } else {
                format!("Every {amount}{off} {unit}")
            };
            vec![line]
        }
        NodeSettings::RedstonePulse => vec!["Every redstone pulse".to_string()],
        NodeSettings::Input(io) => io_summary_lines(io, false),
        NodeSettings::Output(io) => io_summary_lines(io, true),
        NodeSettings::If {
            condition,
            rows,
            join_or,
            use_text,
        } => {
            if *use_text && condition.trim().is_empty() {
                vec!["(no condition)".to_string()]
            } else if !*use_text && rows.is_empty() {
                vec!["TRUE".to_string()]
            } else {
                vec![NodeSettings::if_condition_sfml(
                    condition, rows, *join_or, *use_text,
                )]
            }
        }
        NodeSettings::Forget { labels } => {
            if labels.is_empty() {
                vec!["All labels".to_string()]
            } else {
                vec![labels.join(", ")]
            }
        }
        NodeSettings::Comment { text } => {
            if text.trim().is_empty() {
                vec!["(empty)".to_string()]
            } else {
                text.lines().map(str::to_string).collect()
            }
        }
    }
}

fn io_summary_lines(io: &IoSettings, is_output: bool) -> Vec<String> {
    let mut lines = Vec::new();
    let label_str = if io.labels.is_empty() {
        "(unset)".to_string()
    } else {
        io.labels.join(", ")
    };
    let head = match (is_output, io.each) {
        (true, true) => format!("To each: {label_str}"),
        (true, false) => format!("To: {label_str}"),
        (false, true) => format!("From each: {label_str}"),
        (false, false) => format!("From: {label_str}"),
    };
    lines.push(head);
    if is_output && io.empty_slots_only {
        lines.push("Empty slots only".to_string());
    }
    for lim in io.active_limits() {
        let mut s = lim.summary();
        if lim.resources.len() > 2 {
            let full = lim.resources.join(" OR ");
            let abbrev = format!("{} +{} more", lim.resources[0], lim.resources.len() - 1);
            s = s.replace(&full, &abbrev);
        }
        lines.push(s);
    }
    if !io.except.is_empty() {
        lines.push(format!("Except {}", io.except.join(", ")));
    }
    if io.round_robin != RoundRobinMode::None {
        let rr_label = match io.round_robin {
            RoundRobinMode::None => "Off",
            RoundRobinMode::ByLabel => "By label",
            RoundRobinMode::ByBlock => "By block",
        };
        lines.push(format!("Round robin: {rr_label}"));
    }
    if io.each_side {
        lines.push("Each side".to_string());
    } else if !io.sides.is_empty() {
        let short: Vec<&str> = io.sides.iter().copied().map(IoSide::short_name).collect();
        lines.push(format!("{} side", short.join(", ")));
    }
    if !io.slots.trim().is_empty() {
        lines.push(format!("Slots {}", io.slots.trim()));
    }
    lines
}

/// Pin anchor position relative to node top-left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinSpot {
    pub role: PinRole,
    pub dx: f64,
    pub dy: f64,
}

/// Computed card geometry and pin positions for a `BlueprintNode`.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeLayout {
    pub width: f64,
    pub height: f64,
    pub header_height: f64,
    pub summary_lines: Vec<String>,
    pub pins: Vec<PinSpot>,
}

impl NodeLayout {
    /// Computes node geometry using a pluggable font-width measurement closure.
    pub fn compute_with<F: Fn(&str) -> f64>(node: &BlueprintNode, text_width: F) -> Self {
        let lines = summary_lines(&node.settings);
        let mut width = text_width(node.node_type().display_name()) + 16.0;
        for line in &lines {
            width = width.max(text_width(line) + 20.0);
        }
        let out_pins = node.node_type().output_pins();
        for &pin in out_pins {
            if let Some(label) = pin.display_label() {
                width = width.max(text_width(label) + 70.0);
            }
        }
        width = width.clamp(NODE_MIN_WIDTH, NODE_MAX_WIDTH);

        let has_in = node.node_type().has_pin(PinRole::ExecIn);
        let pin_rows = out_pins.len().max(usize::from(has_in));
        let body_h = (lines.len() as f64 * NODE_LINE_HEIGHT)
            .max(pin_rows as f64 * NODE_PIN_ROW_HEIGHT)
            + 9.0;
        let height = NODE_HEADER_HEIGHT + body_h;

        let mut pins = Vec::new();
        if has_in {
            pins.push(PinSpot {
                role: PinRole::ExecIn,
                dx: 0.0,
                dy: 24.0,
            });
        }
        for (i, &role) in out_pins.iter().enumerate() {
            pins.push(PinSpot {
                role,
                dx: width,
                dy: 24.0 + i as f64 * NODE_PIN_ROW_HEIGHT,
            });
        }

        Self {
            width,
            height,
            header_height: NODE_HEADER_HEIGHT,
            summary_lines: lines,
            pins,
        }
    }

    /// Computes node geometry using an approximate Minecraft pixel-font width (6px/glyph).
    pub fn of(node: &BlueprintNode) -> Self {
        Self::compute_with(node, |s| s.chars().count() as f64 * 6.0)
    }

    /// True if canvas point `(px, py)` falls inside `node`'s bounding box.
    pub fn contains(&self, node: &BlueprintNode, px: f64, py: f64) -> bool {
        px >= node.x && px <= node.x + self.width && py >= node.y && py <= node.y + self.height
    }
}

/// Shortest Euclidean distance from point `(px, py)` to segment `(x1, y1)-(x2, y2)`.
pub fn distance_to_segment(x1: f64, y1: f64, x2: f64, y2: f64, px: f64, py: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0.0 {
        return (px - x1).hypot(py - y1);
    }
    let t = (((px - x1) * dx + (py - y1) * dy) / len_sq).clamp(0.0, 1.0);
    let proj_x = x1 + t * dx;
    let proj_y = y1 + t * dy;
    (px - proj_x).hypot(py - proj_y)
}

/// Snaps a coordinate to the nearest `SNAP_STEP` grid increment.
pub fn snap_to_grid(value: f64) -> f64 {
    (value / SNAP_STEP).round() * SNAP_STEP
}

// ============================================================================
// Validation (mirrors upstream warnings & save blockers)
// ============================================================================

/// Severity of a blueprint validation diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

/// A single validation issue attached to an optional node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub node_id: Option<String>,
    pub key: &'static str,
    pub message: String,
}

/// Validates a blueprint graph against upstream RFM & SFM rules.
pub fn validate_graph(graph: &BlueprintGraph, known_labels: Option<&BTreeSet<String>>) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    for node in graph.nodes() {
        match &node.settings {
            NodeSettings::Timer {
                amount,
                seconds,
                offset,
                ..
            } => {
                if *amount <= 0 {
                    diags.push(Diagnostic {
                        severity: Severity::Error,
                        node_id: Some(node.id.clone()),
                        key: "gui.retrofactorymanager.validation_failed",
                        message: "Timer interval must be positive".to_string(),
                    });
                } else {
                    let ticks = NodeSettings::timer_interval_ticks(*amount, *seconds);
                    if ticks < MIN_TIMER_INTERVAL_TICKS as i64
                        && !is_downstream_energy_only(graph, &node.id)
                    {
                        diags.push(Diagnostic {
                            severity: Severity::Warning,
                            node_id: Some(node.id.clone()),
                            key: "gui.retrofactorymanager.warn_fast_timer",
                            message: "Interval below the 20 tick server minimum (unless energy-only IO)".to_string(),
                        });
                    }
                    if *offset >= *amount {
                        diags.push(Diagnostic {
                            severity: Severity::Warning,
                            node_id: Some(node.id.clone()),
                            key: "gui.retrofactorymanager.offset_warning",
                            message: "Offset >= interval: timer will never run".to_string(),
                        });
                    }
                }
            }
            NodeSettings::Input(io) | NodeSettings::Output(io) => {
                if io.labels.is_empty() {
                    diags.push(Diagnostic {
                        severity: Severity::Warning,
                        node_id: Some(node.id.clone()),
                        key: "gui.retrofactorymanager.warn_no_labels",
                        message: "No labels selected".to_string(),
                    });
                } else if let Some(known) = known_labels {
                    for label in &io.labels {
                        if !known.contains(label) {
                            diags.push(Diagnostic {
                                severity: Severity::Warning,
                                node_id: Some(node.id.clone()),
                                key: "gui.retrofactorymanager.warn_no_blocks",
                                message: format!("No blocks assigned to label '{label}'"),
                            });
                        }
                    }
                }
                if !io.slots.trim().is_empty() && !is_valid_slot_spec(&io.slots) {
                    diags.push(Diagnostic {
                        severity: Severity::Error,
                        node_id: Some(node.id.clone()),
                        key: "gui.retrofactorymanager.validation_failed",
                        message: format!("Invalid slot specification: {}", io.slots.trim()),
                    });
                }
            }
            NodeSettings::If {
                condition,
                rows,
                use_text,
                ..
            } => {
                if (*use_text && condition.trim().is_empty()) || (!*use_text && rows.is_empty()) {
                    diags.push(Diagnostic {
                        severity: Severity::Warning,
                        node_id: Some(node.id.clone()),
                        key: "summary.retrofactorymanager.no_condition",
                        message: "If condition is empty (emits TRUE)".to_string(),
                    });
                }
            }
            NodeSettings::RedstonePulse | NodeSettings::Forget { .. } | NodeSettings::Comment { .. } => {}
        }
    }
    diags
}

fn is_downstream_energy_only(graph: &BlueprintGraph, trigger_id: &str) -> bool {
    let mut visited = BTreeSet::new();
    let mut stack = vec![trigger_id];
    let mut saw_io = false;
    while let Some(curr) = stack.pop() {
        if !visited.insert(curr) {
            continue;
        }
        for e in graph.edges() {
            if e.from_node == curr {
                if let Some(n) = graph.node(&e.to_node) {
                    if let Some(io) = n.settings.as_io() {
                        saw_io = true;
                        if !io.is_energy_only() {
                            return false;
                        }
                    }
                    stack.push(e.to_node.as_str());
                }
            }
        }
    }
    saw_io
}

/// Checks slot range syntax such as `0`, `0-5`, `0, 2-4, 8`.
pub fn is_valid_slot_spec(spec: &str) -> bool {
    let mut any = false;
    for part in spec.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        any = true;
        if let Some((a, b)) = p.split_once('-') {
            let Ok(start) = a.trim().parse::<u32>() else {
                return false;
            };
            let Ok(end) = b.trim().parse::<u32>() else {
                return false;
            };
            if start > end {
                return false;
            }
        } else if p.parse::<u32>().is_err() {
            return false;
        }
    }
    any
}

// ============================================================================
// Editor Session & Config (undo/redo, clipboard, zoom, snap, editor switcher)
// ============================================================================

/// Mirrors upstream `RFMConfig`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RfmConfig {
    /// When true, `retrofactorymanager:blueprint` is set as SFM's preferred editor on load.
    /// Switching editors in-game sets this to false so the player's choice sticks.
    pub set_blueprint_as_default_editor: bool,
    /// Currently selected preferred editor id.
    pub preferred_editor: String,
}

impl Default for RfmConfig {
    fn default() -> Self {
        Self {
            set_blueprint_as_default_editor: true,
            preferred_editor: BLUEPRINT_EDITOR_ID.to_string(),
        }
    }
}

impl RfmConfig {
    /// Applies an editor selection, mirroring upstream `RFMEditorSwitcher.applyEditorSelection`.
    pub fn select_editor(&mut self, editor_id: impl Into<String>) {
        let next = editor_id.into();
        if next != BLUEPRINT_EDITOR_ID {
            self.set_blueprint_as_default_editor = false;
        }
        self.preferred_editor = next;
    }

    /// Runs upstream `RFMDefaultEditorHandler` load-complete logic.
    pub fn apply_default_on_load(&mut self) -> bool {
        if self.set_blueprint_as_default_editor && self.preferred_editor != BLUEPRINT_EDITOR_ID {
            self.preferred_editor = BLUEPRINT_EDITOR_ID.to_string();
            return true;
        }
        false
    }
}

/// Snapshot of copied nodes and their internal wires.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clipboard {
    pub nodes: Vec<BlueprintNode>,
    pub edges: Vec<BlueprintEdge>,
}

/// Stateful blueprint editing session (undo/redo, clipboard, pan/zoom, snap, config).
#[derive(Clone, Debug)]
pub struct EditorSession {
    pub graph: BlueprintGraph,
    pub config: RfmConfig,
    pub snap_enabled: bool,
    pub zoom: f64,
    pub pan_x: f64,
    pub pan_y: f64,
    pub dirty: bool,
    pub clipboard: Clipboard,
    undo_stack: Vec<BlueprintGraph>,
    redo_stack: Vec<BlueprintGraph>,
}

impl Default for EditorSession {
    fn default() -> Self {
        Self {
            graph: BlueprintGraph::new("program"),
            config: RfmConfig::default(),
            snap_enabled: true,
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
            dirty: false,
            clipboard: Clipboard::default(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }
}

impl EditorSession {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            graph: BlueprintGraph::new(name),
            ..Self::default()
        }
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    /// Records the current graph state on the undo stack (capped at `MAX_HISTORY`).
    pub fn push_undo(&mut self) {
        if self.undo_stack.len() >= MAX_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.graph.copy());
        self.redo_stack.clear();
        self.dirty = true;
    }

    /// Undoes the last recorded graph edit.
    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(self.graph.copy());
        self.graph.restore_from(&prev);
        self.dirty = true;
        true
    }

    /// Redoes the last undone graph edit.
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(self.graph.copy());
        self.graph.restore_from(&next);
        self.dirty = true;
        true
    }

    /// Zooms in (`delta > 0`) or out (`delta < 0`), clamped to `[MIN_ZOOM, MAX_ZOOM]`.
    pub fn zoom_by(&mut self, steps: f64) {
        self.zoom = (self.zoom * ZOOM_STEP.powf(steps)).clamp(MIN_ZOOM, MAX_ZOOM);
    }

    /// Adds a node at `(x, y)` (snapped when `snap_enabled` is true) with undo tracking.
    pub fn add_node_settings(&mut self, settings: NodeSettings, x: f64, y: f64) -> String {
        self.push_undo();
        let x = if self.snap_enabled { snap_to_grid(x) } else { x };
        let y = if self.snap_enabled { snap_to_grid(y) } else { y };
        let id = self.graph.alloc_id();
        self.graph.add_node(BlueprintNode {
            id: id.clone(),
            x,
            y,
            settings,
        });
        id
    }

    /// Copies the given node ids and internal edges into `clipboard`.
    pub fn copy_selection(&mut self, ids: &[String]) -> usize {
        let set: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
        let nodes: Vec<BlueprintNode> = self
            .graph
            .nodes()
            .filter(|n| set.contains(n.id.as_str()))
            .cloned()
            .collect();
        let edges: Vec<BlueprintEdge> = self
            .graph
            .edges()
            .iter()
            .filter(|e| set.contains(e.from_node.as_str()) && set.contains(e.to_node.as_str()))
            .cloned()
            .collect();
        let count = nodes.len();
        self.clipboard = Clipboard { nodes, edges };
        count
    }

    /// Pastes clipboard contents with a pixel offset `(dx, dy)` and remapped UUIDs.
    pub fn paste_clipboard(&mut self, dx: f64, dy: f64) -> Vec<String> {
        if self.clipboard.nodes.is_empty() {
            return Vec::new();
        }
        self.push_undo();
        let mut remap = BTreeMap::new();
        let mut created = Vec::new();
        for node in self.clipboard.nodes.clone() {
            let new_id = self.graph.alloc_id();
            remap.insert(node.id.clone(), new_id.clone());
            let x = if self.snap_enabled {
                snap_to_grid(node.x + dx)
            } else {
                node.x + dx
            };
            let y = if self.snap_enabled {
                snap_to_grid(node.y + dy)
            } else {
                node.y + dy
            };
            self.graph.add_node(BlueprintNode {
                id: new_id.clone(),
                x,
                y,
                settings: node.settings,
            });
            created.push(new_id);
        }
        for edge in self.clipboard.edges.clone() {
            if let (Some(src), Some(dst)) = (remap.get(&edge.from_node), remap.get(&edge.to_node)) {
                let _ = self.graph.connect(src, edge.from_pin, dst);
            }
        }
        created
    }

    /// Formatted status line matching upstream `gui.retrofactorymanager.stats`.
    pub fn stats_line(&self) -> String {
        format!(
            "{} nodes · {} wires · {}%",
            self.graph.node_count(),
            self.graph.edge_count(),
            (self.zoom * 100.0).round() as i32
        )
    }
}
