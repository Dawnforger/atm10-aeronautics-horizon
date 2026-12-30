//! Pure domain rules for Macaw's Lights and Lamps (`mcwlights`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic`.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "mcwlights";

/// Burn time in furnace ticks for `FuelItemBlock` (paper lamps) and `TikiTorchInfo` (tiki torches).
pub const FUEL_BURN_TIME_TICKS: i32 = 300;

/// Exact classification of all 140 `mcwlights` blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LightKind {
    Lamp,
    CeilingLight,
    PaperLamp,
    TikiTorch,
    SoulTikiTorch,
    ClassicStreet,
    SoulClassicStreet,
    DoubleStreet,
    SoulDoubleStreet,
    CeilingFanLight,
    GardenLight,
    LavaLamp,
    WallLamp,
    SquareWallLamp,
    LowCandleHolder,
    CandleHolder,
    DoubleCandle,
    TripleCandle,
    WallCandle,
    Chandelier,
    SmallChandelier,
    Lantern,
    WallLantern,
    Torch,
    Slab,
    Chain,
}

/// Stacking segment for `LightBaseTall` blocks (`part` blockstate property).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TallPart {
    Base,
    Bottom,
    Middle,
    Top,
}

impl TallPart {
    /// Serialized blockstate property value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Bottom => "bottom",
            Self::Middle => "middle",
            Self::Top => "top",
        }
    }

    /// Parse from a blockstate property string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "base" => Some(Self::Base),
            "bottom" => Some(Self::Bottom),
            "middle" => Some(Self::Middle),
            "top" => Some(Self::Top),
            _ => None,
        }
    }
}

/// All 16 Minecraft dye colors supported by `WallLamp` and `SquareWallLamp`.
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
    /// All 16 dye colors in vanilla order.
    pub const ALL: [Self; 16] = [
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

    /// Serialized `dye_color` property value.
    pub const fn as_str(self) -> &'static str {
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

    /// Map a vanilla dye item ID (e.g. `"minecraft:cyan_dye"`) to its [`DyeColor`].
    pub fn from_dye_item_id(item_id: &str) -> Option<Self> {
        let path = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
        let color = path.strip_suffix("_dye")?;
        Self::ALL.into_iter().find(|c| c.as_str() == color)
    }
}

/// Sound played when toggling a light on or off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToggleSound {
    LeverClick,
    FlintAndSteel,
    FireExtinguish,
    None,
}

impl ToggleSound {
    /// Vanilla sound event id matching the original Java block class.
    pub const fn sound_event(self) -> Option<&'static str> {
        match self {
            Self::LeverClick => Some("minecraft:block.lever.click"),
            Self::FlintAndSteel => Some("minecraft:item.flintandsteel.use"),
            Self::FireExtinguish => Some("minecraft:block.fire.extinguish"),
            Self::None => None,
        }
    }
}

/// Clean-room tooltip category matching the original `ItemInit` subclasses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipKind {
    None,
    Stackable,
    Dyeable,
    TikiTorch,
}

impl TooltipKind {
    /// Clean-room English tooltip text (never copied from upstream ARR lang files).
    pub const fn text(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Stackable => Some("Stackable vertically; right-click top/base to toggle"),
            Self::Dyeable => Some("Right-click with any dye to recolor"),
            Self::TikiTorch => Some("Stackable torch; right-click top/base to ignite or douse"),
        }
    }
}

/// Horizontal facing direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    North,
    South,
    East,
    West,
}

impl Facing {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
            Self::East => "east",
            Self::West => "west",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Self::North),
            "south" => Some(Self::South),
            "east" => Some(Self::East),
            "west" => Some(Self::West),
            _ => None,
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    /// 90 degrees counter-clockwise (matches Java `Direction.getCounterClockWise`).
    pub const fn counter_clockwise(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }
}

/// Face attachment for `TorchObject` blocks (`face` property).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttachFace {
    Floor,
    Wall,
    Ceiling,
}

impl AttachFace {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Floor => "floor",
            Self::Wall => "wall",
            Self::Ceiling => "ceiling",
        }
    }
}

/// Static structural descriptor for a `mcwlights` block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockDef {
    pub path: &'static str,
    pub kind: LightKind,
    pub max_light: u8,
    pub has_lit: bool,
    pub has_powered: bool,
    pub has_part: bool,
    pub has_facing: bool,
    pub has_dye_color: bool,
    pub has_attach_face: bool,
    pub burn_time: Option<i32>,
    pub tooltip: TooltipKind,
}

impl LightKind {
    pub const fn is_tall(self) -> bool {
        matches!(
            self,
            Self::Lamp
                | Self::CeilingLight
                | Self::TikiTorch
                | Self::SoulTikiTorch
                | Self::ClassicStreet
                | Self::SoulClassicStreet
                | Self::DoubleStreet
                | Self::SoulDoubleStreet
        )
    }

    pub const fn is_hanging_tall(self) -> bool {
        matches!(self, Self::CeilingLight)
    }

    pub const fn is_tiki(self) -> bool {
        matches!(self, Self::TikiTorch | Self::SoulTikiTorch)
    }

    pub const fn is_candle(self) -> bool {
        matches!(
            self,
            Self::LowCandleHolder
                | Self::CandleHolder
                | Self::DoubleCandle
                | Self::TripleCandle
                | Self::WallCandle
                | Self::Chandelier
                | Self::SmallChandelier
        )
    }

    pub const fn is_dyeable(self) -> bool {
        matches!(self, Self::WallLamp | Self::SquareWallLamp)
    }

    pub const fn supports_redstone(self) -> bool {
        matches!(
            self,
            Self::Lamp
                | Self::CeilingLight
                | Self::PaperLamp
                | Self::TikiTorch
                | Self::SoulTikiTorch
                | Self::ClassicStreet
                | Self::SoulClassicStreet
                | Self::DoubleStreet
                | Self::SoulDoubleStreet
                | Self::CeilingFanLight
                | Self::GardenLight
                | Self::LavaLamp
                | Self::WallLamp
                | Self::SquareWallLamp
        )
    }

    pub const fn is_toggleable(self) -> bool {
        self.supports_redstone() || self.is_candle()
    }
}

/// Complete sorted catalog of all 140 `mcwlights` blocks.
pub const ALL_BLOCKS: &[BlockDef] = &[
    // Ceiling fan lights (10)
    b_short("acacia_ceiling_fan_light", LightKind::CeilingFanLight),
    // Tiki torches (22)
    b_tiki("acacia_tiki_torch", false),
    b_tiki("bamboo_tiki_torch", false),
    // Lanterns (7)
    b_lantern("bell_lantern"),
    // Wall lanterns (8)
    b_wall_lantern("bell_wall_lantern"),
    b_short("birch_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("birch_tiki_torch", false),
    // Ceiling lights (16)
    b_ceiling("black_ceiling_light"),
    // Standing lamps (16)
    b_lamp("black_lamp"),
    // Paper lamps (16)
    b_paper("black_paper_lamp"),
    b_ceiling("blue_ceiling_light"),
    b_lamp("blue_lamp"),
    b_paper("blue_paper_lamp"),
    b_ceiling("brown_ceiling_light"),
    b_lamp("brown_lamp"),
    b_paper("brown_paper_lamp"),
    b_lantern("chain_lantern"),
    b_wall_lantern("chain_wall_lantern"),
    b_short("cherry_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("cherry_tiki_torch", false),
    // Street lamps (4)
    b_street("classic_street_lamp", LightKind::ClassicStreet, 15, false),
    // Candles & chandeliers (21)
    b_candle("copper_candle_holder", LightKind::CandleHolder, false),
    // Chains (2)
    b_chain("copper_chain"),
    b_candle("copper_chandelier", LightKind::Chandelier, false),
    b_candle("copper_double_candle_holder", LightKind::DoubleCandle, true),
    b_candle("copper_low_candle_holder", LightKind::LowCandleHolder, false),
    b_candle("copper_small_chandelier", LightKind::SmallChandelier, false),
    b_candle("copper_triple_candle_holder", LightKind::TripleCandle, true),
    b_candle("copper_wall_candle_holder", LightKind::WallCandle, true),
    // Garden lights (6) + lava lamp (1)
    b_short("covered_garden_light", LightKind::GardenLight),
    b_lantern("covered_lantern"),
    b_wall_lantern("covered_wall_lantern"),
    b_short("crimson_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("crimson_tiki_torch", false),
    b_lantern("cross_lantern"),
    b_wall_lantern("cross_wall_lantern"),
    b_ceiling("cyan_ceiling_light"),
    b_lamp("cyan_lamp"),
    b_paper("cyan_paper_lamp"),
    b_short("dark_oak_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("dark_oak_tiki_torch", false),
    b_street("double_street_lamp", LightKind::DoubleStreet, 15, true),
    b_lantern("festive_lantern"),
    b_wall_lantern("festive_wall_lantern"),
    // Torches (5)
    b_torch("framed_torch"),
    b_short("garden_light", LightKind::GardenLight),
    // Light slabs (4)
    b_slab("glowstone_slab"),
    b_candle("golden_candle_holder", LightKind::CandleHolder, false),
    b_chain("golden_chain"),
    b_candle("golden_chandelier", LightKind::Chandelier, false),
    b_candle("golden_double_candle_holder", LightKind::DoubleCandle, true),
    b_candle("golden_low_candle_holder", LightKind::LowCandleHolder, false),
    b_candle("golden_small_chandelier", LightKind::SmallChandelier, false),
    b_candle("golden_triple_candle_holder", LightKind::TripleCandle, true),
    b_candle("golden_wall_candle_holder", LightKind::WallCandle, true),
    b_ceiling("gray_ceiling_light"),
    b_lamp("gray_lamp"),
    b_paper("gray_paper_lamp"),
    b_ceiling("green_ceiling_light"),
    b_lamp("green_lamp"),
    b_paper("green_paper_lamp"),
    b_candle("iron_candle_holder", LightKind::CandleHolder, false),
    b_candle("iron_chandelier", LightKind::Chandelier, false),
    b_candle("iron_double_candle_holder", LightKind::DoubleCandle, true),
    b_torch("iron_framed_torch"),
    b_candle("iron_low_candle_holder", LightKind::LowCandleHolder, false),
    b_candle("iron_small_chandelier", LightKind::SmallChandelier, false),
    b_candle("iron_triple_candle_holder", LightKind::TripleCandle, true),
    b_candle("iron_wall_candle_holder", LightKind::WallCandle, true),
    b_short("jungle_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("jungle_tiki_torch", false),
    b_short("lava_lamp", LightKind::LavaLamp),
    b_ceiling("light_blue_ceiling_light"),
    b_lamp("light_blue_lamp"),
    b_paper("light_blue_paper_lamp"),
    b_ceiling("light_gray_ceiling_light"),
    b_lamp("light_gray_lamp"),
    b_paper("light_gray_paper_lamp"),
    b_ceiling("lime_ceiling_light"),
    b_lamp("lime_lamp"),
    b_paper("lime_paper_lamp"),
    b_ceiling("magenta_ceiling_light"),
    b_lamp("magenta_lamp"),
    b_paper("magenta_paper_lamp"),
    b_short("mangrove_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("mangrove_tiki_torch", false),
    b_short("oak_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("oak_tiki_torch", false),
    b_ceiling("orange_ceiling_light"),
    b_lamp("orange_lamp"),
    b_paper("orange_paper_lamp"),
    b_ceiling("pink_ceiling_light"),
    b_lamp("pink_lamp"),
    b_paper("pink_paper_lamp"),
    b_ceiling("purple_ceiling_light"),
    b_lamp("purple_lamp"),
    b_paper("purple_paper_lamp"),
    b_ceiling("red_ceiling_light"),
    b_lamp("red_lamp"),
    b_paper("red_paper_lamp"),
    b_slab("redstone_lamp_slab"),
    b_torch("reinforced_torch"),
    b_short("round_garden_light", LightKind::GardenLight),
    b_torch("rustic_torch"),
    b_slab("sea_lantern_slab"),
    b_slab("shroomlight_slab"),
    b_tiki("soul_acacia_tiki_torch", true),
    b_tiki("soul_bamboo_tiki_torch", true),
    b_tiki("soul_birch_tiki_torch", true),
    b_tiki("soul_cherry_tiki_torch", true),
    b_street("soul_classic_street_lamp", LightKind::SoulClassicStreet, 10, false),
    b_tiki("soul_crimson_tiki_torch", true),
    b_tiki("soul_dark_oak_tiki_torch", true),
    b_street("soul_double_street_lamp", LightKind::SoulDoubleStreet, 10, true),
    b_tiki("soul_jungle_tiki_torch", true),
    b_tiki("soul_mangrove_tiki_torch", true),
    b_tiki("soul_oak_tiki_torch", true),
    b_tiki("soul_spruce_tiki_torch", true),
    b_tiki("soul_warped_tiki_torch", true),
    b_short("spruce_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("spruce_tiki_torch", false),
    // Dyeable wall lamps (2)
    b_wall_lamp("square_wall_lamp", LightKind::SquareWallLamp),
    b_short("striped_garden_light", LightKind::GardenLight),
    b_lantern("striped_lantern"),
    b_wall_lantern("striped_wall_lantern"),
    b_lantern("tavern_lantern"),
    b_wall_lantern("tavern_wall_lantern"),
    b_short("thin_garden_light", LightKind::GardenLight),
    b_short("tower_garden_light", LightKind::GardenLight),
    b_torch("upgraded_torch"),
    b_wall_lamp("wall_lamp", LightKind::WallLamp),
    b_wall_lantern("wall_lantern"),
    b_short("warped_ceiling_fan_light", LightKind::CeilingFanLight),
    b_tiki("warped_tiki_torch", false),
    b_ceiling("white_ceiling_light"),
    b_lamp("white_lamp"),
    b_paper("white_paper_lamp"),
    b_ceiling("yellow_ceiling_light"),
    b_lamp("yellow_lamp"),
    b_paper("yellow_paper_lamp"),
];

const fn b_short(path: &'static str, kind: LightKind) -> BlockDef {
    BlockDef {
        path,
        kind,
        max_light: 15,
        has_lit: true,
        has_powered: true,
        has_part: false,
        has_facing: false,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::None,
    }
}

const fn b_paper(path: &'static str) -> BlockDef {
    BlockDef {
        path,
        kind: LightKind::PaperLamp,
        max_light: 15,
        has_lit: true,
        has_powered: true,
        has_part: false,
        has_facing: false,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: Some(FUEL_BURN_TIME_TICKS),
        tooltip: TooltipKind::None,
    }
}

const fn b_lamp(path: &'static str) -> BlockDef {
    BlockDef {
        path,
        kind: LightKind::Lamp,
        max_light: 15,
        has_lit: true,
        has_powered: true,
        has_part: true,
        has_facing: false,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::Stackable,
    }
}

const fn b_ceiling(path: &'static str) -> BlockDef {
    BlockDef {
        path,
        kind: LightKind::CeilingLight,
        max_light: 15,
        has_lit: true,
        has_powered: true,
        has_part: true,
        has_facing: false,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::Stackable,
    }
}

const fn b_tiki(path: &'static str, soul: bool) -> BlockDef {
    BlockDef {
        path,
        kind: if soul { LightKind::SoulTikiTorch } else { LightKind::TikiTorch },
        max_light: if soul { 10 } else { 15 },
        has_lit: true,
        has_powered: true,
        has_part: true,
        has_facing: false,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: Some(FUEL_BURN_TIME_TICKS),
        tooltip: TooltipKind::TikiTorch,
    }
}

const fn b_street(path: &'static str, kind: LightKind, max_light: u8, has_facing: bool) -> BlockDef {
    BlockDef {
        path,
        kind,
        max_light,
        has_lit: true,
        has_powered: true,
        has_part: true,
        has_facing,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::Stackable,
    }
}

const fn b_wall_lamp(path: &'static str, kind: LightKind) -> BlockDef {
    BlockDef {
        path,
        kind,
        max_light: 15,
        has_lit: true,
        has_powered: true,
        has_part: false,
        has_facing: true,
        has_dye_color: true,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::Dyeable,
    }
}

const fn b_candle(path: &'static str, kind: LightKind, has_facing: bool) -> BlockDef {
    BlockDef {
        path,
        kind,
        max_light: 15,
        has_lit: true,
        has_powered: false,
        has_part: false,
        has_facing,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::None,
    }
}

const fn b_lantern(path: &'static str) -> BlockDef {
    BlockDef {
        path,
        kind: LightKind::Lantern,
        max_light: 15,
        has_lit: false,
        has_powered: false,
        has_part: false,
        has_facing: false,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::None,
    }
}

const fn b_wall_lantern(path: &'static str) -> BlockDef {
    BlockDef {
        path,
        kind: LightKind::WallLantern,
        max_light: 15,
        has_lit: false,
        has_powered: false,
        has_part: false,
        has_facing: true,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::None,
    }
}

const fn b_torch(path: &'static str) -> BlockDef {
    BlockDef {
        path,
        kind: LightKind::Torch,
        max_light: 15,
        has_lit: false,
        has_powered: false,
        has_part: false,
        has_facing: true,
        has_dye_color: false,
        has_attach_face: true,
        burn_time: None,
        tooltip: TooltipKind::None,
    }
}

const fn b_slab(path: &'static str) -> BlockDef {
    BlockDef {
        path,
        kind: LightKind::Slab,
        max_light: 15,
        has_lit: false,
        has_powered: false,
        has_part: false,
        has_facing: false,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::None,
    }
}

const fn b_chain(path: &'static str) -> BlockDef {
    BlockDef {
        path,
        kind: LightKind::Chain,
        max_light: 0,
        has_lit: false,
        has_powered: false,
        has_part: false,
        has_facing: false,
        has_dye_color: false,
        has_attach_face: false,
        burn_time: None,
        tooltip: TooltipKind::None,
    }
}

/// Validate a namespaced or path identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Look up a block definition by full id (`"mcwlights:white_lamp"`) or path (`"white_lamp"`).
pub fn block_def(id: &str) -> Option<&'static BlockDef> {
    let path = id.strip_prefix("mcwlights:").unwrap_or(id);
    ALL_BLOCKS.iter().find(|d| d.path == path)
}

/// Compute the stacking `(part, lit)` state for a `LightBaseTall` block.
///
/// Matches `LightBaseTall.LightState` (standing) and `CeilingLight.LightState` (hanging).
pub fn compute_tall_state(
    kind: LightKind,
    same_above: bool,
    same_below: bool,
    current_lit: bool,
) -> (TallPart, bool) {
    if kind.is_hanging_tall() {
        match (same_above, same_below) {
            (true, true) => (TallPart::Middle, false),
            (false, true) => (TallPart::Top, false),
            (true, false) => (TallPart::Bottom, current_lit),
            (false, false) => (TallPart::Base, current_lit),
        }
    } else {
        match (same_above, same_below) {
            (true, true) => (TallPart::Middle, false),
            (true, false) => (TallPart::Bottom, false),
            (false, true) => (TallPart::Top, current_lit),
            (false, false) => (TallPart::Base, current_lit),
        }
    }
}

/// Whether right-clicking this block should toggle its `lit` property.
pub fn can_toggle_lit(kind: LightKind, part: Option<TallPart>, held_same_item: bool) -> bool {
    if !kind.is_toggleable() {
        return false;
    }
    // Both LightBaseShort/Tall and LowCandleHolder pass through when holding the same block item.
    if held_same_item {
        return false;
    }
    if !kind.is_tall() {
        return true;
    }
    match part.unwrap_or(TallPart::Base) {
        TallPart::Base => true,
        TallPart::Top => !kind.is_hanging_tall(),
        TallPart::Bottom => kind.is_hanging_tall(),
        TallPart::Middle => false,
    }
}

/// Sound emitted when a block switches to `new_lit`.
pub fn toggle_sound(kind: LightKind, new_lit: bool) -> ToggleSound {
    if !kind.is_toggleable() {
        return ToggleSound::None;
    }
    if kind.is_tiki() || kind.is_candle() {
        if new_lit {
            ToggleSound::FlintAndSteel
        } else {
            ToggleSound::FireExtinguish
        }
    } else {
        ToggleSound::LeverClick
    }
}

/// Pitch jitter matching the original Java formula `0.8 + random.nextFloat() * 0.1`.
pub fn toggle_pitch(roll: f32) -> f32 {
    0.8 + roll.clamp(0.0, 1.0) * 0.1
}

/// Compute the redstone update matching `LightBaseShort.neighborChanged`.
///
/// Returns `None` when `powered` already equals `signal`; otherwise returns
/// `Some((new_lit, new_powered, play_sound))`.
pub fn redstone_update(current_lit: bool, current_powered: bool, signal: bool) -> Option<(bool, bool, bool)> {
    if signal == current_powered {
        return None;
    }
    let play_sound = current_lit != signal;
    Some((signal, signal, play_sound))
}

/// Light emission level (0..=15) for a block in its current `lit` state.
pub fn light_emission(def: &BlockDef, lit: bool) -> u8 {
    if !def.has_lit || lit {
        def.max_light
    } else {
        0
    }
}

/// Survival rule matching `TikiTorch.canSurvive`: any non-air block below, or lava fluid below.
pub fn tiki_can_survive(below_is_air: bool, below_is_lava: bool) -> bool {
    !below_is_air || below_is_lava
}

/// Survival rule matching `TorchObject.canSurvive`: ceiling attachment is forbidden.
pub fn torch_can_survive(face: AttachFace) -> bool {
    !matches!(face, AttachFace::Ceiling)
}

/// Attachment placement rule for `TorchObject` blocks.
pub fn torch_placement(clicked_face: &str, placer_facing: Facing) -> (AttachFace, Facing) {
    match clicked_face {
        "up" => (AttachFace::Floor, placer_facing),
        "down" => (AttachFace::Ceiling, placer_facing),
        side => (AttachFace::Wall, Facing::parse(side).unwrap_or(placer_facing)),
    }
}

/// Horizontal facing placement for wall-mounted lights (`WallLamp`, `WallLantern`, `WallCandle`,
/// `DoubleCandle`, `TripleCandle`): matches Java `getHorizontalDirection().getOpposite()`.
pub fn wall_facing(placer_facing: Facing) -> Facing {
    placer_facing.opposite()
}

/// Furnace burn time in ticks for an item id, if it is a fuel block item.
pub fn burn_time_ticks(id: &str) -> Option<i32> {
    block_def(id).and_then(|d| d.burn_time)
}

/// Clean-room tooltip string for an item id, if it has one.
pub fn tooltip_text(id: &str) -> Option<&'static str> {
    block_def(id).and_then(|d| d.tooltip.text())
}

/// Count how many blocks in `ALL_BLOCKS` match a predicate.
pub fn count_by_kind(kind: LightKind) -> usize {
    ALL_BLOCKS.iter().filter(|d| d.kind == kind).count()
}

/// Count total fuel items (`paper_lamp` + `tiki_torch` + `soul_tiki_torch`).
pub fn fuel_item_count() -> usize {
    ALL_BLOCKS.iter().filter(|d| d.burn_time.is_some()).count()
}

/// Count total toggleable blocks (redstone lamps + candles).
pub fn toggleable_count() -> usize {
    ALL_BLOCKS.iter().filter(|d| d.kind.is_toggleable()).count()
}
