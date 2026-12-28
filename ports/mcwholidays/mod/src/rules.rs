//! Pure domain rules for Macaw's Holidays (zero Horizon types; unit-tested in `tests/logic`).

#[path = "catalog.rs"]
pub mod catalog;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "mcwholidays";

/// Upstream catalog totals for Macaw's Holidays 1.1.2.
pub const BLOCK_COUNT: usize = 334;
pub const ITEM_COUNT: usize = 335;
pub const RECIPE_COUNT: usize = 327;
pub const LOOT_TABLE_COUNT: usize = 334;
pub const ADVANCEMENT_COUNT: usize = 83;
pub const HALLOWEEN_TAB_COUNT: usize = 79;
pub const CHRISTMAS_TAB_COUNT: usize = 248;

/// Translation key for toggleable decorations (`BlockToggleInfo`).
pub const TOGGLE_DESC_KEY: &str = "mcwholidays.toggle.desc";

/// Tooltip color for `BlockToggleInfo` (`ChatFormatting.GRAY` = `#AAAAAA`).
pub const TOGGLE_DESC_COLOR: u32 = 0xFFAA_AAAA;

/// Upstream `SixDirectionalLeaves` and custom leaf block flammability (`getFlammability` = burn odds).
pub const LEAVES_FLAMMABILITY: i32 = 30;
/// Upstream `SixDirectionalLeaves` and custom leaf block fire spread (`getFireSpreadSpeed` = ignite odds).
pub const LEAVES_FIRE_SPREAD: i32 = 60;

/// Unused utility class `FuelItemBlock.getBurnTime` constant preserved for reference.
pub const FUEL_ITEM_BLOCK_BURN_TICKS: i32 = 120;

/// Exact cobweb slowdown vector from `SixDirectionalWeb.entityInside`.
pub const COBWEB_SLOWDOWN: [f64; 3] = [0.25, 0.050_000_000_745_058_06, 0.25];

/// Exact `candy_cane` food properties from `ItemInit.FOOD`.
pub const CANDY_CANE_NUTRITION: u32 = 2;
pub const CANDY_CANE_SATURATION_MOD: f32 = 0.2;
pub const CANDY_CANE_SATURATION: f32 = 0.8;
pub const CANDY_CANE_CONSUME_SECONDS: f32 = 0.8;

/// Horizontal facing direction used by `FacingBlock`, `Garland`, `SlimCane`, `StringLights`, etc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    North,
    South,
    East,
    West,
}

impl Facing {
    pub const ALL: [Self; 4] = [Self::North, Self::South, Self::East, Self::West];

    /// Blockstate property string value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
            Self::East => "east",
            Self::West => "west",
        }
    }

    /// Parse from blockstate property string value.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Self::North),
            "south" => Some(Self::South),
            "east" => Some(Self::East),
            "west" => Some(Self::West),
            _ => None,
        }
    }

    /// Opposite horizontal direction (`Direction.getOpposite`).
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    /// 90° clockwise around Y looking down (`Direction.getClockWise`).
    pub const fn clockwise(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    /// 90° counter-clockwise around Y looking down (`Direction.getCounterClockWise`).
    pub const fn counter_clockwise(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }

    /// True if both directions share the same horizontal axis (N/S or E/W).
    pub const fn same_axis(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::North | Self::South, Self::North | Self::South)
                | (Self::East | Self::West, Self::East | Self::West)
        )
    }

    /// Unit block step vector `[dx, dy, dz]`.
    pub const fn step(self) -> [i32; 3] {
        match self {
            Self::North => [0, 0, -1],
            Self::South => [0, 0, 1],
            Self::East => [1, 0, 0],
            Self::West => [-1, 0, 0],
        }
    }

    /// Vanilla `Direction.fromYRot(yaw)` horizontal facing from player yaw in degrees.
    pub fn from_yaw(yaw: f32) -> Self {
        // Minecraft yaw: 0=south, 90=west, 180=north, 270/-90=east.
        let idx = ((yaw / 90.0) + 0.5).floor() as i32;
        match idx.rem_euclid(4) {
            0 => Self::South,
            1 => Self::West,
            2 => Self::North,
            _ => Self::East,
        }
    }
}

/// Face attachment value for `FaceAttachedHorizontalDirectionalBlock`.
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

/// Simplified clicked block face direction for placement math.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClickedFace {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

/// Placement orientation rule matching the original Java block classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlacementOrient {
    /// `FacingBlock`: `getHorizontalDirection().getClockWise()`.
    Clockwise,
    /// `Garland`: `getHorizontalDirection()`.
    Horizontal,
    /// `SlimCane`: `getHorizontalDirection().getOpposite()`.
    Opposite,
    /// `FaceAttachedHorizontalDirectionalBlock`.
    FaceAttached,
}

/// Compute `(attach_face, facing)` for a placement event.
pub fn compute_placement(
    orient: PlacementOrient,
    yaw: f32,
    clicked_face: ClickedFace,
) -> (Option<AttachFace>, Facing) {
    let horiz = Facing::from_yaw(yaw);
    match orient {
        PlacementOrient::Clockwise => (None, horiz.clockwise()),
        PlacementOrient::Horizontal => (None, horiz),
        PlacementOrient::Opposite => (None, horiz.opposite()),
        PlacementOrient::FaceAttached => match clicked_face {
            ClickedFace::Up => (Some(AttachFace::Floor), horiz),
            ClickedFace::Down => (Some(AttachFace::Ceiling), horiz),
            ClickedFace::North => (Some(AttachFace::Wall), Facing::North),
            ClickedFace::South => (Some(AttachFace::Wall), Facing::South),
            ClickedFace::West => (Some(AttachFace::Wall), Facing::West),
            ClickedFace::East => (Some(AttachFace::Wall), Facing::East),
        },
    }
}

/// Stair-like connection shape for `Garland` blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GarlandShape {
    Straight,
    InnerLeft,
    InnerRight,
    OuterLeft,
    OuterRight,
}

impl GarlandShape {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Straight => "straight",
            Self::InnerLeft => "inner_left",
            Self::InnerRight => "inner_right",
            Self::OuterLeft => "outer_left",
            Self::OuterRight => "outer_right",
        }
    }
}

/// Exact port of `Garland.getShapeProperty(state, level, pos)`.
///
/// `front_facing` is the `facing` of the garland at `pos.relative(facing)` if that block is a
/// garland; `back_facing` is the `facing` of the garland at `pos.relative(facing.opposite())`.
pub fn compute_garland_shape(
    facing: Facing,
    front_facing: Option<Facing>,
    back_facing: Option<Facing>,
) -> GarlandShape {
    if let Some(ff) = front_facing
        && !ff.same_axis(facing)
    {
        return if ff == facing.counter_clockwise() {
            GarlandShape::OuterLeft
        } else {
            GarlandShape::OuterRight
        };
    }
    if let Some(bf) = back_facing
        && !bf.same_axis(facing)
    {
        return if bf == facing.counter_clockwise() {
            GarlandShape::InnerLeft
        } else {
            GarlandShape::InnerRight
        };
    }
    GarlandShape::Straight
}

/// Vertical segment state for `SlimCane` blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CandyPart {
    Bottom,
    Top,
}

impl CandyPart {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
        }
    }
}

/// Exact port of `SlimCane.CandyState`: a cane with another matching cane above it is `bottom`;
/// otherwise it is `top`.
pub const fn compute_candy_part(same_above: bool, same_below: bool) -> CandyPart {
    let _ = same_below;
    if same_above {
        CandyPart::Bottom
    } else {
        CandyPart::Top
    }
}

/// Right-click toggle swap table matching `Ghost`, `Happy_Ghost`, `Haunting_Ghost`,
/// `SleepingBat`, `AwakeBat`, and `Stockings` `useWithoutItem`.
pub fn toggle_block_target(block_id: &str) -> Option<&'static str> {
    match block_id {
        // Ghost 3-cycle
        "mcwholidays:ghost" => Some("mcwholidays:happy_ghost"),
        "mcwholidays:happy_ghost" => Some("mcwholidays:haunting_ghost"),
        "mcwholidays:haunting_ghost" => Some("mcwholidays:ghost"),
        // Bat 2-cycle
        "mcwholidays:bat_sleeping" => Some("mcwholidays:bat_awake"),
        "mcwholidays:bat_awake" => Some("mcwholidays:bat_sleeping"),
        // Stocking pairs (5 colors)
        "mcwholidays:red_stocking" => Some("mcwholidays:couple_red_stockings"),
        "mcwholidays:couple_red_stockings" => Some("mcwholidays:red_stocking"),
        "mcwholidays:white_stocking" => Some("mcwholidays:couple_white_stockings"),
        "mcwholidays:couple_white_stockings" => Some("mcwholidays:white_stocking"),
        "mcwholidays:blue_stocking" => Some("mcwholidays:couple_blue_stockings"),
        "mcwholidays:couple_blue_stockings" => Some("mcwholidays:blue_stocking"),
        "mcwholidays:green_stocking" => Some("mcwholidays:couple_green_stockings"),
        "mcwholidays:couple_green_stockings" => Some("mcwholidays:green_stocking"),
        "mcwholidays:brown_stocking" => Some("mcwholidays:couple_brown_stockings"),
        "mcwholidays:couple_brown_stockings" => Some("mcwholidays:brown_stocking"),
        _ => None,
    }
}

/// Cycle `twinkle` property for `StringLights` blocks.
pub const fn toggle_twinkle(current: bool) -> bool {
    !current
}

/// Format a namespaced blockstate selector string for `facing` (e.g. `mcwholidays:bat_awake[facing=east]`).
pub fn format_facing_state(block_id: &str, facing: Facing) -> String {
    format!("{block_id}[facing={}]", facing.as_str())
}

/// Returns true if `block_id` is one of the 48 `Garland` blocks.
pub fn is_garland(block_id: &str) -> bool {
    catalog::GARLANDS.binary_search(&block_id).is_ok()
}

/// Returns true if `block_id` is one of the 21 `StringLights` blocks.
pub fn is_string_light(block_id: &str) -> bool {
    catalog::STRING_LIGHTS.binary_search(&block_id).is_ok()
}

/// Returns true if `block_id` is one of the 4 `SlimCane` blocks.
pub fn is_slim_cane(block_id: &str) -> bool {
    catalog::SLIM_CANES.binary_search(&block_id).is_ok()
}

/// Returns true if `block_id` is one of the 14 flammable custom leaf blocks/carpets.
pub fn is_flammable_leaves(block_id: &str) -> bool {
    catalog::FLAMMABLE_LEAVES_FULL.binary_search(&block_id).is_ok()
        || catalog::FLAMMABLE_LEAVES_CARPETS.binary_search(&block_id).is_ok()
}

/// Returns true if `item_id` is one of the 15 `BlockToggleInfo` items.
pub fn is_toggle_info_item(item_id: &str) -> bool {
    catalog::TOGGLE_INFO_ITEMS.binary_search(&item_id).is_ok()
}

/// Validate a Horizon identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}
