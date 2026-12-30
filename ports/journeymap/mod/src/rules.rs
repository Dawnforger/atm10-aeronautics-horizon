//! Pure domain rules for Journeymap (`journeymap`).
//!
//! Zero Horizon types or external dependencies so all core math, waypoint
//! management, serialization, parsing, and config rules are unit-tested
//! directly in `tests/logic`.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "journeymap";

/// Default JourneyMap dimension identifiers.
pub const DIM_OVERWORLD: &str = "minecraft:overworld";
pub const DIM_NETHER: &str = "minecraft:the_nether";
pub const DIM_END: &str = "minecraft:the_end";

/// Horizon `minimap_markers` hard cap per frame.
pub const MAX_MINIMAP_MARKERS: usize = 256;

/// Horizon `MinimapMarker::label` maximum character length.
pub const MAX_MARKER_LABEL_CHARS: usize = 24;

/// Maximum coordinate bound accepted by vanilla Minecraft / Horizon servers.
pub const MAX_WORLD_COORD: i32 = 29_999_984;

/// Persistence format version tag for waypoints.
pub const STORE_FORMAT_HEADER: &str = "JM1";

/// Persistence format version tag for server admin permissions.
pub const PERMS_FORMAT_HEADER: &str = "JMP1";

/// Default maximum minimap render distance bound (0 = unlimited).
pub const MAX_WAYPOINT_DISTANCE: u32 = 10_000;

/// Owner UUID sentinel used for server-wide global waypoints.
pub const GLOBAL_OWNER: u128 = 0;

/// Default color for deathpoints (red, matching JourneyMap).
pub const DEATHPOINT_COLOR: u32 = 0xFF_0000;

/// Default color for global waypoints (gold).
pub const GLOBAL_COLOR: u32 = 0xFF_AA00;

/// Default color for temp waypoints (aqua).
pub const TEMP_COLOR: u32 = 0x55_FFFF;

/// Validate a Horizon/Minecraft lowercase identifier or simple slug.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Validate a namespaced dimension identifier (`namespace:path`).
pub fn is_valid_dimension_id(dim: &str) -> bool {
    let Some((ns, path)) = dim.split_once(':') else {
        return false;
    };
    !ns.is_empty()
        && !path.is_empty()
        && !path.contains(':')
        && ns
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.'))
        && path.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b'/')
        })
}

/// Normalize a short or legacy dimension name into a namespaced ID.
pub fn normalize_dimension(dim: &str) -> String {
    let trimmed = dim.trim().to_ascii_lowercase();
    match trimmed.as_str() {
        "" | "overworld" | "0" | "surface" | "minecraft:overworld" => DIM_OVERWORLD.to_owned(),
        "nether" | "the_nether" | "-1" | "minecraft:the_nether" => DIM_NETHER.to_owned(),
        "end" | "the_end" | "1" | "minecraft:the_end" => DIM_END.to_owned(),
        other if other.contains(':') => other.to_owned(),
        other => format!("minecraft:{other}"),
    }
}

/// Short display label for a dimension id.
pub fn short_dimension_name(dim: &str) -> &str {
    dim.split_once(':').map(|(_, path)| path).unwrap_or(dim)
}

/// Waypoint group matching JourneyMap's built-in groups.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WaypointGroup {
    Default,
    Death,
    Temp,
    Global,
    Custom(String),
}

impl WaypointGroup {
    /// Canonical lowercase key stored on disk.
    pub fn as_key(&self) -> String {
        match self {
            Self::Default => "default".to_owned(),
            Self::Death => "death".to_owned(),
            Self::Temp => "temp".to_owned(),
            Self::Global => "global".to_owned(),
            Self::Custom(name) => format!("custom:{name}"),
        }
    }

    /// Display label matching JourneyMap's `jm.waypoint.groups.*.name`.
    pub fn display_name(&self) -> &str {
        match self {
            Self::Default => "Default",
            Self::Death => "Death",
            Self::Temp => "Temp",
            Self::Global => "Global",
            Self::Custom(name) => name.as_str(),
        }
    }

    /// Parse from canonical key or user-entered group name.
    pub fn parse(raw: &str) -> Self {
        let lower = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            "" | "default" | "normal" => Self::Default,
            "death" | "deaths" => Self::Death,
            "temp" | "temporary" => Self::Temp,
            "global" | "server" => Self::Global,
            other => {
                if let Some(rest) = other.strip_prefix("custom:") {
                    if rest.is_empty() {
                        Self::Default
                    } else {
                        Self::Custom(rest.to_owned())
                    }
                } else {
                    Self::Custom(raw.trim().to_owned())
                }
            }
        }
    }

    /// Whether waypoints in this group should clamp to the minimap rim when off-screen.
    pub fn clamp_to_edge(&self) -> bool {
        matches!(self, Self::Death | Self::Global)
    }
}

/// Screen corner for the Horizon minimap (matching JourneyMap `Position`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinimapCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl MinimapCorner {
    pub const ALL: [Self; 4] = [
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    pub fn from_index(index: usize) -> Self {
        match index {
            0 => Self::TopLeft,
            1 => Self::TopRight,
            2 => Self::BottomLeft,
            3 => Self::BottomRight,
            _ => Self::TopRight,
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "top_left" | "tl" | "topleft" => Some(Self::TopLeft),
            "top_right" | "tr" | "topright" => Some(Self::TopRight),
            "bottom_left" | "bl" | "bottomleft" => Some(Self::BottomLeft),
            "bottom_right" | "br" | "bottomright" => Some(Self::BottomRight),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::TopLeft => "top_left",
            Self::TopRight => "top_right",
            Self::BottomLeft => "bottom_left",
            Self::BottomRight => "bottom_right",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::TopLeft => Self::TopRight,
            Self::TopRight => Self::BottomRight,
            Self::BottomRight => Self::BottomLeft,
            Self::BottomLeft => Self::TopLeft,
        }
    }
}

/// Minimap configuration matching JourneyMap 6.0.9 `MiniMapProperties` defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimapConfig {
    /// `jm.minimap.enable_minimap` (default: true).
    pub enabled: bool,
    /// `jm.minimap.position` (default: TopRight).
    pub corner: MinimapCorner,
    /// `jm.minimap.shape` Circle (true) vs Square (false) (default: true).
    pub round: bool,
    /// `jm.minimap.orientation.button` North (false) vs Player (true) (default: false).
    pub rotate_with_player: bool,
    /// `jm.minimap.size` percentage in `15..=100` (default: 30).
    pub size_percent: u8,
    /// Zoom level in `0..=5` (`blocks_per_pixel = 2^(zoom - 1)` -> 0.5..16.0; default: 1 -> 1.0 bpp).
    pub zoom_level: u8,
    /// `jm.common.show_waypoints` (default: true).
    pub show_waypoints: bool,
}

impl Default for MinimapConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            corner: MinimapCorner::TopRight,
            round: true,
            rotate_with_player: false,
            size_percent: 30,
            zoom_level: 1,
            show_waypoints: true,
        }
    }
}

impl MinimapConfig {
    pub const MIN_SIZE_PERCENT: u8 = 15;
    pub const MAX_SIZE_PERCENT: u8 = 100;
    pub const MAX_ZOOM_LEVEL: u8 = 5;

    /// Side length in GUI pixels derived from `size_percent`.
    /// At JourneyMap's default 30%, gives ~96 GUI px; scales linearly in 64..=220.
    pub fn gui_size_px(&self) -> f32 {
        let clamped = self
            .size_percent
            .clamp(Self::MIN_SIZE_PERCENT, Self::MAX_SIZE_PERCENT) as f32;
        let t = (clamped - Self::MIN_SIZE_PERCENT as f32)
            / (Self::MAX_SIZE_PERCENT - Self::MIN_SIZE_PERCENT) as f32;
        (64.0 + t * (220.0 - 64.0)).round()
    }

    /// Blocks per map pixel for the current zoom level.
    /// 0 -> 0.5, 1 -> 1.0, 2 -> 2.0, 3 -> 4.0, 4 -> 8.0, 5 -> 16.0.
    pub fn blocks_per_pixel(&self) -> f32 {
        match self.zoom_level.min(Self::MAX_ZOOM_LEVEL) {
            0 => 0.5,
            1 => 1.0,
            2 => 2.0,
            3 => 4.0,
            4 => 8.0,
            _ => 16.0,
        }
    }

    /// Zoom in (fewer blocks per pixel). Returns true if level changed.
    pub fn zoom_in(&mut self) -> bool {
        if self.zoom_level > 0 {
            self.zoom_level -= 1;
            true
        } else {
            false
        }
    }

    /// Zoom out (more blocks per pixel). Returns true if level changed.
    pub fn zoom_out(&mut self) -> bool {
        if self.zoom_level < Self::MAX_ZOOM_LEVEL {
            self.zoom_level += 1;
            true
        } else {
            false
        }
    }

    pub fn set_size_percent(&mut self, value: i32) {
        self.size_percent =
            value.clamp(Self::MIN_SIZE_PERCENT as i32, Self::MAX_SIZE_PERCENT as i32) as u8;
    }

    pub fn set_zoom_level(&mut self, value: i32) {
        self.zoom_level = value.clamp(0, Self::MAX_ZOOM_LEVEL as i32) as u8;
    }
}

/// Waypoint behavior configuration matching JourneyMap 6.0.9 `WaypointProperties` defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaypointConfig {
    /// `jm.waypoint.create_deathpoints` (default: true).
    pub create_deathpoints: bool,
    /// `jm.waypoint.auto_remove_deathpoints` (default: false).
    pub auto_remove_deathpoints: bool,
    /// `jm.waypoint.auto_deathpoint_remove_distance` in `2..=64` (default: 2).
    pub auto_remove_deathpoint_distance: u32,
    /// `jm.waypoint.temp_waypoint_remove_distance` in `2..=64` (default: 2).
    pub auto_remove_temp_distance: u32,
    /// `jm.waypoint.teleport.whole_numbers` (default: false).
    pub whole_number_teleport: bool,
    /// Maximum render distance on minimap in blocks (0 = unlimited).
    pub max_distance: u32,
    /// Minimum render distance on minimap in blocks.
    pub min_distance: u32,
    /// Operator level required to teleport to waypoints (JourneyMap default: 2).
    pub teleport_op_level: u8,
}

impl Default for WaypointConfig {
    fn default() -> Self {
        Self {
            create_deathpoints: true,
            auto_remove_deathpoints: false,
            auto_remove_deathpoint_distance: 2,
            auto_remove_temp_distance: 2,
            whole_number_teleport: false,
            max_distance: 0,
            min_distance: 0,
            teleport_op_level: 2,
        }
    }
}

impl WaypointConfig {
    pub fn clamp_distance(dist: i32) -> u32 {
        dist.clamp(2, 64) as u32
    }

    pub fn clamp_render_distance(dist: i32) -> u32 {
        dist.clamp(0, MAX_WAYPOINT_DISTANCE as i32) as u32
    }

    /// Normalize `(min_distance, max_distance)` so min never exceeds a non-zero max.
    pub fn normalize_render_bounds(&mut self) {
        self.min_distance = self.min_distance.min(MAX_WAYPOINT_DISTANCE);
        self.max_distance = self.max_distance.min(MAX_WAYPOINT_DISTANCE);
        if self.max_distance > 0 && self.min_distance > self.max_distance {
            self.min_distance = self.max_distance;
        }
    }
}

/// Access level option matching upstream `journeymap.common.properties.ServerOption`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerOption {
    All,
    Ops,
    None,
}

impl ServerOption {
    pub fn as_key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Ops => "ops",
            Self::None => "none",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "all" | "everyone" | "true" => Some(Self::All),
            "op" | "ops" | "admin" | "admins" => Some(Self::Ops),
            "none" | "off" | "disabled" | "false" => Some(Self::None),
            _ => None,
        }
    }

    /// Whether a player with `op_level` is allowed under this option (op threshold = 2).
    pub fn allows(self, op_level: u8) -> bool {
        match self {
            Self::All => true,
            Self::Ops => op_level >= 2,
            Self::None => false,
        }
    }
}

/// Teleport access option matching upstream `journeymap.common.properties.TeleportOption`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeleportOption {
    None,
    Ops,
    GlobalOnly,
    WaypointOnly,
    All,
}

impl TeleportOption {
    pub fn as_key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Ops => "ops",
            Self::GlobalOnly => "global_only",
            Self::WaypointOnly => "waypoint_only",
            Self::All => "all",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "none" | "off" | "disabled" => Some(Self::None),
            "op" | "ops" => Some(Self::Ops),
            "global" | "global_only" => Some(Self::GlobalOnly),
            "waypoint" | "waypoint_only" => Some(Self::WaypointOnly),
            "all" | "everyone" => Some(Self::All),
            _ => None,
        }
    }
}

/// Server-side admin permissions matching upstream JourneyMap `GlobalProperties`
/// and `PermissionProperties`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerPermissions {
    pub allow_minimap: ServerOption,
    pub allow_waypoints: ServerOption,
    pub allow_death_points: ServerOption,
    pub global_waypoints_only: bool,
    pub hide_coordinates: bool,
    pub teleport: TeleportOption,
    pub cross_dim_teleport: ServerOption,
    pub allow_share: bool,
}

impl Default for ServerPermissions {
    fn default() -> Self {
        Self {
            allow_minimap: ServerOption::All,
            allow_waypoints: ServerOption::All,
            allow_death_points: ServerOption::All,
            global_waypoints_only: false,
            hide_coordinates: false,
            teleport: TeleportOption::Ops,
            cross_dim_teleport: ServerOption::Ops,
            allow_share: true,
        }
    }
}

impl ServerPermissions {
    pub const OPTION_KEYS: [&'static str; 8] = [
        "allow_minimap",
        "allow_waypoints",
        "allow_death_points",
        "global_waypoints_only",
        "hide_coordinates",
        "teleport",
        "cross_dim_teleport",
        "allow_share",
    ];

    /// Update one permission option by key. Returns an error message on unknown key or invalid value.
    pub fn set_field(&mut self, key: &str, value: &str) -> Result<String, &'static str> {
        let norm_key = key.trim().to_ascii_lowercase();
        match norm_key.as_str() {
            "allow_minimap" => {
                self.allow_minimap = ServerOption::parse(value).ok_or("Expected all|ops|none.")?;
                Ok(self.allow_minimap.as_key().to_owned())
            }
            "allow_waypoints" => {
                self.allow_waypoints = ServerOption::parse(value).ok_or("Expected all|ops|none.")?;
                Ok(self.allow_waypoints.as_key().to_owned())
            }
            "allow_death_points" => {
                self.allow_death_points = ServerOption::parse(value).ok_or("Expected all|ops|none.")?;
                Ok(self.allow_death_points.as_key().to_owned())
            }
            "global_waypoints_only" => {
                self.global_waypoints_only = parse_bool_strict(value).ok_or("Expected true|false.")?;
                Ok(self.global_waypoints_only.to_string())
            }
            "hide_coordinates" => {
                self.hide_coordinates = parse_bool_strict(value).ok_or("Expected true|false.")?;
                Ok(self.hide_coordinates.to_string())
            }
            "teleport" => {
                self.teleport = TeleportOption::parse(value)
                    .ok_or("Expected none|ops|global_only|waypoint_only|all.")?;
                Ok(self.teleport.as_key().to_owned())
            }
            "cross_dim_teleport" => {
                self.cross_dim_teleport = ServerOption::parse(value).ok_or("Expected all|ops|none.")?;
                Ok(self.cross_dim_teleport.as_key().to_owned())
            }
            "allow_share" => {
                self.allow_share = parse_bool_strict(value).ok_or("Expected true|false.")?;
                Ok(self.allow_share.to_string())
            }
            _ => Err("Unknown admin option."),
        }
    }

    /// Format all fields as readable `key=value` lines.
    pub fn summary_lines(&self) -> Vec<String> {
        vec![
            format!("allow_minimap={}", self.allow_minimap.as_key()),
            format!("allow_waypoints={}", self.allow_waypoints.as_key()),
            format!("allow_death_points={}", self.allow_death_points.as_key()),
            format!("global_waypoints_only={}", self.global_waypoints_only),
            format!("hide_coordinates={}", self.hide_coordinates),
            format!("teleport={}", self.teleport.as_key()),
            format!("cross_dim_teleport={}", self.cross_dim_teleport.as_key()),
            format!("allow_share={}", self.allow_share),
        ]
    }

    /// Serialize to a deterministic `JMP1` key=value text format.
    pub fn serialize(&self) -> String {
        let mut out = String::from(PERMS_FORMAT_HEADER);
        out.push('\n');
        for line in self.summary_lines() {
            out.push_str(&line);
            out.push('\n');
        }
        out
    }

    /// Deserialize a `JMP1` text file, falling back to defaults for omitted fields.
    pub fn deserialize(input: &str) -> Result<Self, &'static str> {
        let mut lines = input.lines();
        let header = lines.next().unwrap_or("").trim();
        if header != PERMS_FORMAT_HEADER {
            return Err("invalid permissions header");
        }
        let mut perms = Self::default();
        for line in lines {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let _ = perms.set_field(k, v);
            }
        }
        Ok(perms)
    }
}

fn parse_bool_strict(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// Parse a Minecraft named color, `#RRGGBB`, `0xRRGGBB`, or bare `RRGGBB` hex string.
pub fn parse_color(input: &str) -> Option<u32> {
    let s = input.trim().to_ascii_lowercase();
    let named = match s.as_str() {
        "black" => Some(0x00_0000),
        "dark_blue" => Some(0x00_00AA),
        "dark_green" => Some(0x00_AA00),
        "dark_aqua" | "cyan" => Some(0x00_AAAA),
        "dark_red" => Some(0xAA_0000),
        "dark_purple" | "purple" => Some(0xAA_00AA),
        "gold" | "orange" => Some(0xFF_AA00),
        "gray" | "grey" => Some(0xAA_AAAA),
        "dark_gray" | "dark_grey" => Some(0x55_5555),
        "blue" => Some(0x55_55FF),
        "green" => Some(0x55_FF55),
        "aqua" | "light_blue" => Some(0x55_FFFF),
        "red" => Some(0xFF_5555),
        "light_purple" | "magenta" | "pink" => Some(0xFF_55FF),
        "yellow" => Some(0xFF_FF55),
        "white" => Some(0xFF_FFFF),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    let hex = s
        .strip_prefix('#')
        .or_else(|| s.strip_prefix("0x"))
        .unwrap_or(&s);
    if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        u32::from_str_radix(hex, 16).ok().map(|v| v & 0xFF_FFFF)
    } else {
        None
    }
}

/// Format an RGB integer as `#rrggbb`.
pub fn format_hex_color(rgb: u32) -> String {
    format!("#{:06x}", rgb & 0xFF_FFFF)
}

/// Deterministic pleasant RGB color derived from a waypoint name (used when color omitted).
pub fn default_color_for_name(name: &str) -> u32 {
    const PALETTE: [u32; 10] = [
        0x55_FF55, // green
        0x55_FFFF, // aqua
        0xFF_AA00, // gold
        0x55_55FF, // blue
        0xFF_55FF, // magenta
        0xFF_FF55, // yellow
        0xFF_7755, // coral
        0x55_FFAA, // mint
        0xAA_88FF, // lavender
        0xFF_5555, // red
    ];
    let mut hash: u32 = 2166136261;
    for b in name.bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    PALETTE[(hash as usize) % PALETTE.len()]
}

/// Convert `[x, z]` coordinates between Overworld and Nether (8:1 scale).
/// Returns `None` if neither dimension supports Nether scaling.
pub fn convert_nether_overworld(x: i32, z: i32, from_dim: &str) -> Option<(String, i32, i32)> {
    match normalize_dimension(from_dim).as_str() {
        DIM_OVERWORLD => Some((DIM_NETHER.to_owned(), x.div_euclid(8), z.div_euclid(8))),
        DIM_NETHER => Some((
            DIM_OVERWORLD.to_owned(),
            x.saturating_mul(8),
            z.saturating_mul(8),
        )),
        _ => None,
    }
}

/// 3D Euclidean distance between two block positions.
pub fn distance_3d(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// 2D horizontal distance on XZ plane.
pub fn distance_xz(ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let dx = ax - bx;
    let dz = az - bz;
    (dx * dx + dz * dz).sqrt()
}

/// Truncate a minimap marker label cleanly to Horizon's 24-character limit.
pub fn truncate_marker_label(label: &str) -> String {
    let mut chars = label.chars();
    let taken: String = chars.by_ref().take(MAX_MARKER_LABEL_CHARS).collect();
    taken
}

/// Sanitize a free-form label into a Brigadier `<name:word>`-safe token.
pub fn sanitize_word(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "waypoint".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Build a copy-pasteable `/jm wp create ...` command string for a detected chat waypoint.
/// Strips `#` from hex colors so Brigadier `<color:word>` accepts the token cleanly.
pub fn suggest_create_command(parsed: &ParsedWaypoint) -> String {
    let safe_name = sanitize_word(&parsed.name);
    let color = parsed
        .color
        .map(|rgb| format!("{:06x}", rgb & 0xFF_FFFF))
        .unwrap_or_else(|| "aqua".to_owned());
    format!(
        "/jm wp create {safe_name} {} {} {} {} {color}",
        parsed.dimension, parsed.x, parsed.y, parsed.z
    )
}

/// A single JourneyMap waypoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waypoint {
    /// Unique monotonic id within the store.
    pub id: u64,
    /// Owner player UUID (`GLOBAL_OWNER` for server-wide global waypoints).
    pub owner: u128,
    /// Human-readable waypoint name.
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// Canonical namespaced dimension id (`minecraft:overworld`, etc.).
    pub dimension: String,
    /// Color packed as `0xRRGGBB`.
    pub color: u32,
    pub enabled: bool,
    pub show_on_map: bool,
    pub persistent: bool,
    pub group: WaypointGroup,
    pub origin: String,
    pub created_tick: u64,
}

impl Waypoint {
    pub fn block_pos(&self) -> [i32; 3] {
        [self.x, self.y, self.z]
    }

    pub fn center_pos(&self, whole_numbers: bool) -> [f64; 3] {
        if whole_numbers {
            [self.x as f64, self.y as f64, self.z as f64]
        } else {
            [self.x as f64 + 0.5, self.y as f64, self.z as f64 + 0.5]
        }
    }

    /// Format as a JourneyMap-compatible shareable chat string:
    /// `[name:"Base", x:10, y:64, z:-20, dim:minecraft:overworld, color:#55ff55]`
    pub fn format_share_string(&self) -> String {
        let safe_name = self.name.replace('"', "'");
        format!(
            "[name:\"{safe_name}\", x:{}, y:{}, z:{}, dim:{}, color:{}]",
            self.x,
            self.y,
            self.z,
            self.dimension,
            format_hex_color(self.color)
        )
    }

    /// Whether this waypoint should display on the minimap for `dimension` and `player_pos`.
    pub fn visible_on_minimap(&self, dimension: &str, player_pos: [f64; 3], cfg: &WaypointConfig) -> bool {
        if !self.enabled || !self.show_on_map {
            return false;
        }
        if self.dimension != dimension {
            return false;
        }
        let dist = distance_xz(
            player_pos[0],
            player_pos[2],
            self.x as f64 + 0.5,
            self.z as f64 + 0.5,
        );
        if cfg.min_distance > 0 && dist < cfg.min_distance as f64 {
            return false;
        }
        if cfg.max_distance > 0 && dist > cfg.max_distance as f64 {
            return false;
        }
        true
    }

    /// Equivalent Overworld/Nether coordinate string if applicable.
    pub fn converted_coords(&self) -> Option<(String, i32, i32)> {
        convert_nether_overworld(self.x, self.z, &self.dimension)
    }
}

/// Parsed waypoint extracted from a JourneyMap or Xaero chat share string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedWaypoint {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub dimension: String,
    pub color: Option<u32>,
}

/// Parse either JourneyMap `[name:"...", x:..., y:..., z:..., dim:...]` or
/// `xaero-waypoint:<name>:<initials>:<x>:<y>:<z>:<color>:<rotate>:<yaw>:<dim>` format.
pub fn parse_waypoint_string(input: &str) -> Option<ParsedWaypoint> {
    if let Some(wp) = parse_jm_bracket_waypoint(input) {
        return Some(wp);
    }
    parse_xaero_waypoint(input)
}

fn parse_jm_bracket_waypoint(input: &str) -> Option<ParsedWaypoint> {
    let start = input.find('[')?;
    let end = input[start + 1..].find(']')?;
    let body = &input[start + 1..start + 1 + end];

    let mut name: Option<String> = None;
    let mut x: Option<i32> = None;
    let mut y: Option<i32> = None;
    let mut z: Option<i32> = None;
    let mut dim: Option<String> = None;
    let mut color: Option<u32> = None;

    for pair in split_respecting_quotes(body, ',') {
        let Some((k, v)) = pair.split_once(':') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = unquote(v.trim());
        match key.as_str() {
            "name" => name = Some(val.to_owned()),
            "x" => x = val.parse::<i32>().ok(),
            "y" => y = val.parse::<i32>().ok(),
            "z" => z = val.parse::<i32>().ok(),
            "dim" | "dimension" => dim = Some(normalize_dimension(val)),
            "color" => color = parse_color(val),
            _ => {}
        }
    }

    let (x, y, z) = (x?, y?, z?);
    let dimension = dim.unwrap_or_else(|| DIM_OVERWORLD.to_owned());
    let name = name
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("{x}, {y}, {z}"));
    Some(ParsedWaypoint {
        name,
        x,
        y,
        z,
        dimension,
        color,
    })
}

fn parse_xaero_waypoint(input: &str) -> Option<ParsedWaypoint> {
    let idx = input.find("xaero-waypoint:")?;
    let rest = &input[idx + "xaero-waypoint:".len()..];
    let parts: Vec<&str> = rest.split(':').collect();
    // name:initials:x:y:z:color:rotate:yaw:Internal-overworld-waypoints
    if parts.len() < 5 {
        return None;
    }
    let name = parts[0].trim();
    if name.is_empty() {
        return None;
    }
    let x = parts[2].trim().parse::<i32>().ok()?;
    let y = parts[3].trim().parse::<i32>().ok()?;
    let z = parts[4].trim().parse::<i32>().ok()?;
    let dim = if let Some(raw_dim) = parts.get(8) {
        let cleaned = raw_dim
            .trim()
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if cleaned.contains("nether") || cleaned == "dim%-1" {
            DIM_NETHER.to_owned()
        } else if cleaned.contains("end") || cleaned == "dim%1" {
            DIM_END.to_owned()
        } else {
            DIM_OVERWORLD.to_owned()
        }
    } else {
        DIM_OVERWORLD.to_owned()
    };
    Some(ParsedWaypoint {
        name: name.to_owned(),
        x,
        y,
        z,
        dimension: dim,
        color: None,
    })
}

fn split_respecting_quotes(s: &str, delim: char) -> Vec<&str> {
    let mut out = Vec::new();
    let mut in_quote: Option<char> = None;
    let mut start = 0usize;
    for (i, ch) in s.char_indices() {
        match in_quote {
            Some(q) if ch == q => in_quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => in_quote = Some(ch),
            None if ch == delim => {
                out.push(&s[start..i]);
                start = i + ch.len_utf8();
            }
            None => {}
        }
    }
    out.push(&s[start..]);
    out
}

fn unquote(s: &str) -> &str {
    let bytes = s.as_bytes();
    if bytes.len() >= 2
        && ((bytes[0] == b'"' && bytes[bytes.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[bytes.len() - 1] == b'\''))
    {
        &s[1..s.len() - 1]
    } else {
        s
    }
}

/// Decision produced when validating a waypoint teleport request.
#[derive(Clone, Debug, PartialEq)]
pub enum TeleportDecision {
    Allow {
        dimension: String,
        pos: [f64; 3],
    },
    Deny(&'static str),
}

/// Validate a teleport request using JourneyMap's privilege, server permission, & bounds rules.
pub fn validate_teleport(
    wp: &Waypoint,
    op_level: u8,
    is_creative: bool,
    cfg: &WaypointConfig,
) -> TeleportDecision {
    validate_teleport_with_perms(
        wp,
        &wp.dimension,
        op_level,
        is_creative,
        cfg,
        &ServerPermissions::default(),
    )
}

/// Validate a teleport request against `ServerPermissions` (`TeleportOption`, `cross_dim_teleport`)
/// plus world bounds.
pub fn validate_teleport_with_perms(
    wp: &Waypoint,
    current_dim: &str,
    op_level: u8,
    is_creative: bool,
    cfg: &WaypointConfig,
    perms: &ServerPermissions,
) -> TeleportDecision {
    let is_op = op_level >= cfg.teleport_op_level;
    let allowed = match perms.teleport {
        TeleportOption::None => false,
        TeleportOption::Ops => is_op || is_creative,
        TeleportOption::GlobalOnly => is_op || wp.group == WaypointGroup::Global,
        TeleportOption::WaypointOnly | TeleportOption::All => true,
    };
    if !allowed {
        return TeleportDecision::Deny(match perms.teleport {
            TeleportOption::None => "Waypoint teleporting is disabled by server admin settings.",
            TeleportOption::GlobalOnly => {
                "Teleporting is restricted to global waypoints or operators."
            }
            _ => "Teleporting to waypoints requires operator level 2 or creative mode.",
        });
    }
    if normalize_dimension(current_dim) != wp.dimension
        && !perms.cross_dim_teleport.allows(op_level)
        && !is_creative
    {
        return TeleportDecision::Deny(
            "Cross-dimension waypoint teleporting is restricted by server admin settings.",
        );
    }
    if wp.x.abs() > MAX_WORLD_COORD || wp.z.abs() > MAX_WORLD_COORD {
        return TeleportDecision::Deny("Waypoint coordinates are outside world bounds.");
    }
    if !(-2048..=2048).contains(&wp.y) {
        return TeleportDecision::Deny("Waypoint Y coordinate is outside safe height bounds.");
    }
    TeleportDecision::Allow {
        dimension: wp.dimension.clone(),
        pos: wp.center_pos(cfg.whole_number_teleport),
    }
}

/// Deterministic in-memory waypoint store with text persistence.
#[derive(Clone, Debug, Default)]
pub struct WaypointStore {
    next_id: u64,
    waypoints: BTreeMap<u64, Waypoint>,
    dirty: bool,
}

impl WaypointStore {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            waypoints: BTreeMap::new(),
            dirty: false,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    pub fn len(&self) -> usize {
        self.waypoints.len()
    }

    pub fn is_empty(&self) -> bool {
        self.waypoints.is_empty()
    }

    /// Add a new waypoint and return its assigned id.
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        owner: u128,
        name: impl Into<String>,
        pos: [i32; 3],
        dimension: &str,
        color: Option<u32>,
        group: WaypointGroup,
        origin: impl Into<String>,
        created_tick: u64,
    ) -> Waypoint {
        let id = self.next_id;
        self.next_id += 1;
        let name = name.into().trim().to_owned();
        let norm_dim = normalize_dimension(dimension);
        let final_color = color.unwrap_or_else(|| match group {
            WaypointGroup::Death => DEATHPOINT_COLOR,
            WaypointGroup::Global => GLOBAL_COLOR,
            WaypointGroup::Temp => TEMP_COLOR,
            _ => default_color_for_name(&name),
        });
        let persistent = !matches!(group, WaypointGroup::Temp);
        let wp = Waypoint {
            id,
            owner,
            name,
            x: pos[0],
            y: pos[1],
            z: pos[2],
            dimension: norm_dim,
            color: final_color & 0xFF_FFFF,
            enabled: true,
            show_on_map: true,
            persistent,
            group,
            origin: origin.into(),
            created_tick,
        };
        self.waypoints.insert(id, wp.clone());
        self.dirty = true;
        wp
    }

    /// Record a player deathpoint matching JourneyMap's red Death waypoint behavior.
    /// Picks `max(existing Death_N) + 1` so deleting an older deathpoint never creates duplicate names.
    pub fn record_death(
        &mut self,
        owner: u128,
        pos: [i32; 3],
        dimension: &str,
        cause: Option<&str>,
        tick: u64,
    ) -> Waypoint {
        let max_num = self
            .waypoints
            .values()
            .filter(|w| w.owner == owner && w.group == WaypointGroup::Death)
            .filter_map(|w| w.name.strip_prefix("Death_")?.parse::<u64>().ok())
            .max()
            .unwrap_or(0);
        let name = format!("Death_{}", max_num.saturating_add(1));
        let origin = cause.unwrap_or("death");
        self.add(
            owner,
            name,
            pos,
            dimension,
            Some(DEATHPOINT_COLOR),
            WaypointGroup::Death,
            origin,
            tick,
        )
    }

    pub fn get(&self, id: u64) -> Option<&Waypoint> {
        self.waypoints.get(&id)
    }

    /// Find a waypoint by case-insensitive name visible to `owner` (own waypoints first,
    /// then global waypoints; prefers `prefer_dim` if multiple match).
    pub fn find_by_name(
        &self,
        owner: u128,
        name: &str,
        prefer_dim: Option<&str>,
    ) -> Option<&Waypoint> {
        let target = name.trim();
        let mut best: Option<(&Waypoint, u8)> = None;
        for wp in self.waypoints.values() {
            if !wp.name.eq_ignore_ascii_case(target) {
                continue;
            }
            if wp.owner != owner && wp.owner != GLOBAL_OWNER {
                continue;
            }
            let own_score = if wp.owner == owner { 2 } else { 0 };
            let dim_score = if prefer_dim.is_some_and(|d| wp.dimension == d) {
                1
            } else {
                0
            };
            let score = own_score + dim_score;
            if best.is_none_or(|(_, s)| score >= s) {
                best = Some((wp, score));
            }
        }
        best.map(|(wp, _)| wp)
    }

    /// Remove a waypoint owned by `owner` by id.
    pub fn remove_owned(&mut self, owner: u128, id: u64) -> Option<Waypoint> {
        let matches = self.waypoints.get(&id).is_some_and(|w| w.owner == owner);
        if !matches {
            return None;
        }
        let removed = self.waypoints.remove(&id);
        if removed.is_some() {
            self.dirty = true;
        }
        removed
    }

    fn find_owned_id(
        &self,
        owner: u128,
        name: &str,
        prefer_dim: Option<&str>,
    ) -> Option<u64> {
        let target = name.trim();
        self.waypoints
            .values()
            .filter(|w| w.owner == owner && w.name.eq_ignore_ascii_case(target))
            .max_by_key(|w| {
                let dim_bonus = if prefer_dim.is_some_and(|d| w.dimension == d) {
                    1
                } else {
                    0
                };
                (dim_bonus, w.id)
            })
            .map(|w| w.id)
    }

    /// Remove the first matching waypoint owned by `owner` by name.
    pub fn remove_by_name(
        &mut self,
        owner: u128,
        name: &str,
        prefer_dim: Option<&str>,
    ) -> Option<Waypoint> {
        let id = self.find_owned_id(owner, name, prefer_dim)?;
        let removed = self.waypoints.remove(&id);
        if removed.is_some() {
            self.dirty = true;
        }
        removed
    }

    /// Toggle `enabled` on a waypoint owned by `owner`, preferring `prefer_dim`.
    /// Returns the updated waypoint and its new enabled state.
    pub fn toggle_enabled(
        &mut self,
        owner: u128,
        name: &str,
        prefer_dim: Option<&str>,
    ) -> Option<(Waypoint, bool)> {
        let id = self.find_owned_id(owner, name, prefer_dim)?;
        let wp = self.waypoints.get_mut(&id)?;
        wp.enabled = !wp.enabled;
        let state = wp.enabled;
        self.dirty = true;
        Some((wp.clone(), state))
    }

    /// Rename a waypoint owned by `owner`, preferring `prefer_dim`.
    pub fn rename(
        &mut self,
        owner: u128,
        name: &str,
        new_name: impl Into<String>,
        prefer_dim: Option<&str>,
    ) -> Option<Waypoint> {
        let new_name = new_name.into().trim().to_owned();
        if new_name.is_empty() {
            return None;
        }
        let id = self.find_owned_id(owner, name, prefer_dim)?;
        let wp = self.waypoints.get_mut(&id)?;
        wp.name = new_name;
        self.dirty = true;
        Some(wp.clone())
    }

    /// Recolor a waypoint owned by `owner`, preferring `prefer_dim`.
    pub fn set_color(
        &mut self,
        owner: u128,
        name: &str,
        color: u32,
        prefer_dim: Option<&str>,
    ) -> Option<Waypoint> {
        let id = self.find_owned_id(owner, name, prefer_dim)?;
        let wp = self.waypoints.get_mut(&id)?;
        wp.color = color & 0xFF_FFFF;
        self.dirty = true;
        Some(wp.clone())
    }

    /// Move a waypoint owned by `owner` to new block coordinates, preferring `prefer_dim`.
    pub fn set_pos(
        &mut self,
        owner: u128,
        name: &str,
        pos: [i32; 3],
        prefer_dim: Option<&str>,
    ) -> Option<Waypoint> {
        let id = self.find_owned_id(owner, name, prefer_dim)?;
        let wp = self.waypoints.get_mut(&id)?;
        wp.x = pos[0];
        wp.y = pos[1];
        wp.z = pos[2];
        self.dirty = true;
        Some(wp.clone())
    }

    /// Change the group of a waypoint owned by `owner`, preferring `prefer_dim`.
    /// Updates persistence (`Temp` is non-persistent).
    pub fn set_group(
        &mut self,
        owner: u128,
        name: &str,
        group: WaypointGroup,
        prefer_dim: Option<&str>,
    ) -> Option<Waypoint> {
        let id = self.find_owned_id(owner, name, prefer_dim)?;
        let wp = self.waypoints.get_mut(&id)?;
        wp.persistent = !matches!(group, WaypointGroup::Temp);
        wp.group = group;
        self.dirty = true;
        Some(wp.clone())
    }

    /// List waypoints visible to `owner` belonging to a specific group.
    pub fn list_by_group(
        &self,
        owner: u128,
        group: &WaypointGroup,
        dimension: Option<&str>,
    ) -> Vec<&Waypoint> {
        self.list_visible(owner, dimension)
            .into_iter()
            .filter(|w| &w.group == group)
            .collect()
    }

    /// Export visible waypoints as JourneyMap share strings.
    pub fn export_share_lines(&self, owner: u128, dimension: Option<&str>) -> Vec<String> {
        self.list_visible(owner, dimension)
            .into_iter()
            .map(Waypoint::format_share_string)
            .collect()
    }

    /// Clear all waypoints in a specific group for `owner`. Returns removed count.
    pub fn clear_group(&mut self, owner: u128, group: &WaypointGroup) -> usize {
        let to_remove: Vec<u64> = self
            .waypoints
            .values()
            .filter(|w| w.owner == owner && &w.group == group)
            .map(|w| w.id)
            .collect();
        let count = to_remove.len();
        for id in to_remove {
            self.waypoints.remove(&id);
        }
        if count > 0 {
            self.dirty = true;
        }
        count
    }

    /// List all waypoints visible to `owner` (own + global), optionally filtered by dimension.
    pub fn list_visible(&self, owner: u128, dimension: Option<&str>) -> Vec<&Waypoint> {
        let norm_dim = dimension.map(normalize_dimension);
        self.waypoints
            .values()
            .filter(|w| {
                (w.owner == owner || w.owner == GLOBAL_OWNER)
                    && norm_dim.as_deref().is_none_or(|d| w.dimension == d)
            })
            .collect()
    }

    /// List only server-wide global waypoints.
    pub fn list_global(&self) -> Vec<&Waypoint> {
        self.waypoints
            .values()
            .filter(|w| w.owner == GLOBAL_OWNER)
            .collect()
    }

    /// Collect visible waypoints for Horizon's minimap markers, sorted closest-first
    /// and capped to `MAX_MINIMAP_MARKERS`.
    pub fn minimap_candidates(
        &self,
        owner: u128,
        dimension: &str,
        player_pos: [f64; 3],
        cfg: &WaypointConfig,
    ) -> Vec<&Waypoint> {
        let mut items: Vec<(&Waypoint, f64)> = self
            .waypoints
            .values()
            .filter(|w| {
                (w.owner == owner || w.owner == GLOBAL_OWNER)
                    && w.visible_on_minimap(dimension, player_pos, cfg)
            })
            .map(|w| {
                let d = distance_xz(
                    player_pos[0],
                    player_pos[2],
                    w.x as f64 + 0.5,
                    w.z as f64 + 0.5,
                );
                (w, d)
            })
            .collect();
        items.sort_by(|a, b| {
            // Prioritise deathpoints and globals, then sort by distance, then id
            let prio_a = match a.0.group {
                WaypointGroup::Death => 0u8,
                WaypointGroup::Global => 1u8,
                _ => 2u8,
            };
            let prio_b = match b.0.group {
                WaypointGroup::Death => 0u8,
                WaypointGroup::Global => 1u8,
                _ => 2u8,
            };
            prio_a
                .cmp(&prio_b)
                .then_with(|| a.1.total_cmp(&b.1))
                .then_with(|| a.0.id.cmp(&b.0.id))
        });
        items
            .into_iter()
            .take(MAX_MINIMAP_MARKERS)
            .map(|(w, _)| w)
            .collect()
    }

    /// Remove reached `Temp` (and optionally `Death`) waypoints for `owner` in `dimension`.
    pub fn remove_reached_auto_points(
        &mut self,
        owner: u128,
        dimension: &str,
        player_pos: [f64; 3],
        cfg: &WaypointConfig,
    ) -> Vec<Waypoint> {
        let mut to_remove = Vec::new();
        for wp in self.waypoints.values() {
            if wp.owner != owner || wp.dimension != dimension {
                continue;
            }
            let max_dist = match wp.group {
                WaypointGroup::Temp => Some(cfg.auto_remove_temp_distance as f64),
                WaypointGroup::Death if cfg.auto_remove_deathpoints => {
                    Some(cfg.auto_remove_deathpoint_distance as f64)
                }
                _ => None,
            };
            if let Some(threshold) = max_dist {
                let d = distance_3d(player_pos, wp.center_pos(false));
                if d <= threshold {
                    to_remove.push(wp.id);
                }
            }
        }
        let mut removed = Vec::with_capacity(to_remove.len());
        for id in to_remove {
            if let Some(wp) = self.waypoints.remove(&id) {
                removed.push(wp);
            }
        }
        if !removed.is_empty() {
            self.dirty = true;
        }
        removed
    }

    /// Serialize persistent waypoints into a deterministic line-based `JM1` text format.
    /// Non-persistent (`Temp`) waypoints are skipped, matching JourneyMap behavior.
    pub fn serialize(&self) -> String {
        let mut out = String::new();
        out.push_str(STORE_FORMAT_HEADER);
        out.push('\n');
        for wp in self.waypoints.values() {
            if !wp.persistent {
                continue;
            }
            out.push_str(&format!(
                "{}\t{:032x}\t{}\t{}\t{}\t{}\t{}\t{:06x}\t{}\t{}\t{}\t{}\t{}\n",
                wp.id,
                wp.owner,
                escape_field(&wp.name),
                wp.x,
                wp.y,
                wp.z,
                escape_field(&wp.dimension),
                wp.color & 0xFF_FFFF,
                u8::from(wp.enabled),
                u8::from(wp.show_on_map),
                escape_field(&wp.group.as_key()),
                escape_field(&wp.origin),
                wp.created_tick,
            ));
        }
        out
    }

    /// Deserialize a `JM1` text file, skipping malformed lines gracefully.
    pub fn deserialize(input: &str) -> Result<Self, &'static str> {
        let mut lines = input.lines();
        let header = lines.next().unwrap_or("").trim();
        if header != STORE_FORMAT_HEADER {
            return Err("invalid waypoint store header");
        }
        let mut store = Self::new();
        let mut max_id = 0u64;
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 13 {
                continue;
            }
            let (Ok(id), Ok(owner), Ok(x), Ok(y), Ok(z), Ok(color), Ok(created_tick)) = (
                cols[0].parse::<u64>(),
                u128::from_str_radix(cols[1], 16),
                cols[3].parse::<i32>(),
                cols[4].parse::<i32>(),
                cols[5].parse::<i32>(),
                u32::from_str_radix(cols[7], 16),
                cols[12].parse::<u64>(),
            ) else {
                continue;
            };
            let name = unescape_field(cols[2]);
            let dimension = normalize_dimension(&unescape_field(cols[6]));
            let enabled = cols[8] != "0";
            let show_on_map = cols[9] != "0";
            let group = WaypointGroup::parse(&unescape_field(cols[10]));
            let origin = unescape_field(cols[11]);
            max_id = max_id.max(id);
            store.waypoints.insert(
                id,
                Waypoint {
                    id,
                    owner,
                    name,
                    x,
                    y,
                    z,
                    dimension,
                    color: color & 0xFF_FFFF,
                    enabled,
                    show_on_map,
                    persistent: true,
                    group,
                    origin,
                    created_tick,
                },
            );
        }
        store.next_id = max_id.saturating_add(1);
        store.dirty = false;
        Ok(store)
    }
}

fn escape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}
