//! Pure domain rules for Connected Glass (zero Horizon types; unit-tested in `tests/logic`).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "connectedglass";

/// The 16 vanilla dye colors in `DyeColor` order, paired with their exact beacon beam RGB values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DyeColor {
    White,
    Orange,
    Magenta,
    LightBlue,
    Yellow,
    Lime,
    Pink,
    Gray,
    LightGray,
    Cyan,
    Purple,
    Blue,
    Brown,
    Green,
    Red,
    Black,
}

impl DyeColor {
    /// All 16 dye colors in canonical vanilla order.
    pub const ALL: [DyeColor; 16] = [
        Self::White,
        Self::Orange,
        Self::Magenta,
        Self::LightBlue,
        Self::Yellow,
        Self::Lime,
        Self::Pink,
        Self::Gray,
        Self::LightGray,
        Self::Cyan,
        Self::Purple,
        Self::Blue,
        Self::Brown,
        Self::Green,
        Self::Red,
        Self::Black,
    ];

    /// Canonical lowercase registry suffix (`"white"`, `"light_blue"`, ...).
    pub const fn name(self) -> &'static str {
        match self {
            Self::White => "white",
            Self::Orange => "orange",
            Self::Magenta => "magenta",
            Self::LightBlue => "light_blue",
            Self::Yellow => "yellow",
            Self::Lime => "lime",
            Self::Pink => "pink",
            Self::Gray => "gray",
            Self::LightGray => "light_gray",
            Self::Cyan => "cyan",
            Self::Purple => "purple",
            Self::Blue => "blue",
            Self::Brown => "brown",
            Self::Green => "green",
            Self::Red => "red",
            Self::Black => "black",
        }
    }

    /// Display name matching upstream `DyeColor` names.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::White => "White",
            Self::Orange => "Orange",
            Self::Magenta => "Magenta",
            Self::LightBlue => "Light Blue",
            Self::Yellow => "Yellow",
            Self::Lime => "Lime",
            Self::Pink => "Pink",
            Self::Gray => "Gray",
            Self::LightGray => "Light Gray",
            Self::Cyan => "Cyan",
            Self::Purple => "Purple",
            Self::Blue => "Blue",
            Self::Brown => "Brown",
            Self::Green => "Green",
            Self::Red => "Red",
            Self::Black => "Black",
        }
    }

    /// Vanilla `DyeColor.getTextureDiffuseColor()` beacon beam RGB (0xRRGGBB).
    pub const fn beacon_rgb(self) -> u32 {
        match self {
            Self::White => 0xF9_FFFE,
            Self::Orange => 0xF9_801D,
            Self::Magenta => 0xC7_4EBD,
            Self::LightBlue => 0x3A_B3DA,
            Self::Yellow => 0xFE_D83D,
            Self::Lime => 0x80_C71F,
            Self::Pink => 0xF3_8BAA,
            Self::Gray => 0x47_4F52,
            Self::LightGray => 0x9D_9D97,
            Self::Cyan => 0x16_9C9C,
            Self::Purple => 0x89_32B8,
            Self::Blue => 0x3C_44AA,
            Self::Brown => 0x83_5432,
            Self::Green => 0x5E_7C16,
            Self::Red => 0xB0_2E26,
            Self::Black => 0x1D_1D21,
        }
    }

    /// Look up a `DyeColor` by its lowercase registry name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    /// Vanilla stained glass template block ID (`minecraft:<color>_stained_glass`).
    pub fn stained_glass_id(self) -> String {
        format!("minecraft:{}_stained_glass", self.name())
    }

    /// Vanilla stained glass pane template block ID (`minecraft:<color>_stained_glass_pane`).
    pub fn stained_glass_pane_id(self) -> String {
        format!("minecraft:{}_stained_glass_pane", self.name())
    }

    /// Vanilla dye item ID used in standalone 26.4.1 recipes (`minecraft:<color>_dye`).
    pub fn dye_item(self) -> String {
        format!("minecraft:{}_dye", self.name())
    }

    /// Common NeoForge dye tag used upstream (`#c:dyes/<color>`).
    pub fn dye_tag(self) -> String {
        format!("#c:dyes/{}", self.name())
    }
}

/// The four glass families defined by `CGGlassType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GlassType {
    BorderlessGlass,
    ClearGlass,
    ScratchedGlass,
    TintedBorderlessGlass,
}

impl GlassType {
    /// All four glass types in exact `CGGlassType.values()` order.
    pub const ALL: [GlassType; 4] = [
        Self::BorderlessGlass,
        Self::ClearGlass,
        Self::ScratchedGlass,
        Self::TintedBorderlessGlass,
    ];

    /// Registry base identifier (`borderless_glass`, `clear_glass`, ...).
    pub const fn id(self) -> &'static str {
        match self {
            Self::BorderlessGlass => "borderless_glass",
            Self::ClearGlass => "clear_glass",
            Self::ScratchedGlass => "scratched_glass",
            Self::TintedBorderlessGlass => "tinted_borderless_glass",
        }
    }

    /// Whether this glass type blocks skylight and has max light dampening (`15`).
    pub const fn is_tinted(self) -> bool {
        matches!(self, Self::TintedBorderlessGlass)
    }

    /// Whether this glass type registers pane variants.
    pub const fn has_panes(self) -> bool {
        !self.is_tinted()
    }

    /// Upstream `CGGlassType.translation` prefix.
    pub const fn translation_prefix(self) -> &'static str {
        match self {
            Self::BorderlessGlass => "Connecting",
            Self::ClearGlass => "Clear",
            Self::ScratchedGlass => "Scratched",
            Self::TintedBorderlessGlass => "Connecting Tinted",
        }
    }

    /// Total number of block variants for this family (including colorless and panes).
    pub const fn variant_count(self) -> usize {
        if self.has_panes() { 34 } else { 17 }
    }

    /// Look up a `GlassType` by its registry base identifier.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.id() == id)
    }

    /// Next glass type in the 2×2 crafting cycle (`None` wraps back to vanilla).
    pub const fn cycle_next(self) -> Option<Self> {
        match self {
            Self::BorderlessGlass => Some(Self::ClearGlass),
            Self::ClearGlass => Some(Self::ScratchedGlass),
            Self::ScratchedGlass => None,
            Self::TintedBorderlessGlass => None,
        }
    }
}

/// One registered block/item variant from Connected Glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlassVariant {
    pub glass_type: GlassType,
    pub color: Option<DyeColor>,
    pub is_pane: bool,
}

impl GlassVariant {
    /// Block hardness/explosion resistance from `CGGlassBlock` and `CGPaneBlock` (`0.3f`).
    pub const HARDNESS: f32 = 0.3;

    /// Unprefixed block/item path (e.g. `borderless_glass`, `clear_glass_red_pane`).
    pub fn block_path(self) -> String {
        let mut s = self.glass_type.id().to_owned();
        if let Some(color) = self.color {
            s.push('_');
            s.push_str(color.name());
        }
        if self.is_pane {
            s.push_str("_pane");
        }
        s
    }

    /// Full namespaced block/item ID (`connectedglass:<path>`).
    pub fn full_id(self) -> String {
        format!("{MOD_ID}:{}", self.block_path())
    }

    /// Horizon vanilla template block ID matching this variant's class & behavior.
    pub fn template(self) -> String {
        if self.glass_type.is_tinted() {
            return "minecraft:tinted_glass".to_owned();
        }
        match (self.color, self.is_pane) {
            (None, false) => "minecraft:glass".to_owned(),
            (None, true) => "minecraft:glass_pane".to_owned(),
            (Some(c), false) => c.stained_glass_id(),
            (Some(c), true) => c.stained_glass_pane_id(),
        }
    }

    /// Whether this block blocks skylight (`CGTintedGlassBlock` / `CGColoredTintedGlassBlock`).
    pub const fn is_tinted(self) -> bool {
        self.glass_type.is_tinted()
    }

    /// Whether skylight propagates down through this block.
    pub const fn propagates_skylight_down(self) -> bool {
        !self.is_tinted()
    }

    /// Light block level (`15` for tinted glass, `0` for clear/borderless/scratched glass).
    pub const fn light_block(self) -> u8 {
        if self.is_tinted() { 15 } else { 0 }
    }

    /// Whether breaking this block requires Silk Touch to drop itself.
    /// Non-tinted glass/panes require Silk Touch; tinted glass drops itself without it.
    pub const fn requires_silk_touch(self) -> bool {
        !self.is_tinted()
    }

    /// Whether this block implements `BeaconBeamBlock` (all colored blocks & panes).
    pub const fn is_beacon_beam(self) -> bool {
        self.color.is_some()
    }

    /// Beacon beam RGB multiplier, if this variant tints beacon beams.
    pub const fn beacon_color_rgb(self) -> Option<u32> {
        match self.color {
            Some(c) => Some(c.beacon_rgb()),
            None => None,
        }
    }

    /// The block ID produced when crafting 4 of this variant in a 2×2 square.
    pub fn cycle_next_id(self) -> String {
        if self.glass_type.is_tinted() {
            return "minecraft:tinted_glass".to_owned();
        }
        match self.glass_type.cycle_next() {
            Some(next_type) => Self {
                glass_type: next_type,
                color: self.color,
                is_pane: self.is_pane,
            }
            .full_id(),
            None => self.template(),
        }
    }

    /// Human-readable display name matching `assets/connectedglass/lang/en_us.json`.
    pub fn display_name(self) -> String {
        let mut parts = vec![self.glass_type.translation_prefix()];
        if let Some(color) = self.color {
            parts.push(color.display_name());
            parts.push("Stained");
        }
        parts.push("Glass");
        if self.is_pane {
            parts.push("Pane");
        }
        parts.join(" ")
    }
}

/// Summary statistics for the Connected Glass block/item catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlassCatalogStats {
    pub glass_types: usize,
    pub total_blocks: usize,
    pub full_blocks: usize,
    pub panes: usize,
    pub tinted_blocks: usize,
    pub beacon_beam_blocks: usize,
    pub colorless_blocks: usize,
}

/// Generate all 119 Connected Glass block variants in deterministic registration order.
pub fn all_variants() -> Vec<GlassVariant> {
    let mut out = Vec::with_capacity(119);
    for glass_type in GlassType::ALL {
        out.push(GlassVariant {
            glass_type,
            color: None,
            is_pane: false,
        });
        if glass_type.has_panes() {
            out.push(GlassVariant {
                glass_type,
                color: None,
                is_pane: true,
            });
        }
        for color in DyeColor::ALL {
            out.push(GlassVariant {
                glass_type,
                color: Some(color),
                is_pane: false,
            });
            if glass_type.has_panes() {
                out.push(GlassVariant {
                    glass_type,
                    color: Some(color),
                    is_pane: true,
                });
            }
        }
    }
    out
}

/// Look up a `GlassVariant` by full (`connectedglass:...`) or bare (`...`) ID.
pub fn lookup_variant(id: &str) -> Option<GlassVariant> {
    let path = match id.split_once(':') {
        Some((ns, p)) if ns == MOD_ID => p,
        Some(_) => return None,
        None => id,
    };
    let (base, is_pane) = match path.strip_suffix("_pane") {
        Some(b) => (b, true),
        None => (path, false),
    };
    for glass_type in GlassType::ALL {
        if is_pane && !glass_type.has_panes() {
            continue;
        }
        if base == glass_type.id() {
            return Some(GlassVariant {
                glass_type,
                color: None,
                is_pane,
            });
        }
        if let Some(rest) = base.strip_prefix(glass_type.id()).and_then(|r| r.strip_prefix('_')) {
            if let Some(color) = DyeColor::from_name(rest) {
                return Some(GlassVariant {
                    glass_type,
                    color: Some(color),
                    is_pane,
                });
            }
        }
    }
    None
}

/// Return the beacon beam tint RGB (`0xRRGGBB`) for a Connected Glass block ID, if colored.
pub fn beacon_color_for_block(id: &str) -> Option<u32> {
    lookup_variant(id).and_then(GlassVariant::beacon_color_rgb)
}

/// Compute catalog statistics from `all_variants()`.
pub fn catalog_stats() -> GlassCatalogStats {
    let variants = all_variants();
    let total_blocks = variants.len();
    let panes = variants.iter().filter(|v| v.is_pane).count();
    let tinted_blocks = variants.iter().filter(|v| v.is_tinted()).count();
    let beacon_beam_blocks = variants.iter().filter(|v| v.is_beacon_beam()).count();
    let colorless_blocks = variants.iter().filter(|v| v.color.is_none()).count();
    GlassCatalogStats {
        glass_types: GlassType::ALL.len(),
        total_blocks,
        full_blocks: total_blocks - panes,
        panes,
        tinted_blocks,
        beacon_beam_blocks,
        colorless_blocks,
    }
}

/// Check whether a pane should attach to a neighbor block (`IronBarsBlock.attachsTo` semantics).
/// Vanilla panes connect to sturdy faces, other panes/iron bars, and walls.
pub fn should_pane_connect(face_solid: bool, neighbor_is_bars_or_wall: bool, neighbor_id: &str) -> bool {
    if face_solid || neighbor_is_bars_or_wall {
        return true;
    }
    lookup_variant(neighbor_id).is_some_and(|v| v.is_pane)
}

/// Compute an 8-neighbor bitmask `[N, NE, E, SE, S, SW, W, NW]` for connected-texture evaluation.
pub const fn connection_mask(neighbors: [bool; 8]) -> u8 {
    let mut mask = 0u8;
    let mut i = 0;
    while i < 8 {
        if neighbors[i] {
            mask |= 1 << i;
        }
        i += 1;
    }
    mask
}

/// Validate a Horizon resource identifier path segment.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Mix two beacon beam RGB colors exactly like vanilla `BeaconBlockEntity` (50/50 channel average).
pub const fn mix_beacon_colors(below: u32, above: u32) -> u32 {
    let r = (((below >> 16) & 0xFF) + ((above >> 16) & 0xFF)) / 2;
    let g = (((below >> 8) & 0xFF) + ((above >> 8) & 0xFF)) / 2;
    let b = ((below & 0xFF) + (above & 0xFF)) / 2;
    (r << 16) | (g << 8) | b
}

/// Format a concise summary line for `/connectedglass info`.
pub fn format_info_line() -> String {
    let s = catalog_stats();
    format!(
        "Connected Glass: {} types, {} blocks ({} full, {} panes, {} tinted, {} beacon-tinting)",
        s.glass_types,
        s.total_blocks,
        s.full_blocks,
        s.panes,
        s.tinted_blocks,
        s.beacon_beam_blocks
    )
}

/// Format a concise inspection line for `/connectedglass inspect <block:id>`.
pub fn format_inspect_line(id: &str) -> String {
    let Some(v) = lookup_variant(id) else {
        return format!("Connected Glass: unknown block '{id}'");
    };
    let beacon = match v.beacon_color_rgb() {
        Some(rgb) => format!("#{:06X}", rgb),
        None => "none".to_owned(),
    };
    format!(
        "{} ({}): template={}, tinted={}, light_block={}, silk_touch={}, beacon={}, next_2x2={}",
        v.full_id(),
        v.display_name(),
        v.template(),
        v.is_tinted(),
        v.light_block(),
        v.requires_silk_touch(),
        beacon,
        v.cycle_next_id(),
    )
}
