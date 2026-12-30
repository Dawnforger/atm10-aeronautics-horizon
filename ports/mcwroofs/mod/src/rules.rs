//! Pure domain rules for Macaw's Roofs (zero Horizon types; unit-tested in `tests/logic`).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "mcwroofs";

/// Standalone roofing hammer item identifier (full id: `mcwroofs:roofing_hammer`).
pub const ROOFING_HAMMER_ID: &str = "mcwroofs:roofing_hammer";

/// Standalone base rain gutter crafting item identifier (full id: `mcwroofs:rain_gutter`).
pub const RAIN_GUTTER_ITEM_ID: &str = "mcwroofs:rain_gutter";

/// Furnace burn duration for wooden roof blocks (`FuelItemBlock.getBurnTime`).
pub const FUEL_BURN_TICKS: u32 = 300;

/// Vertical offset above a gutter checked for rain (`BlockPos.above(30)`).
pub const GUTTER_RAIN_ABOVE_OFFSET: i32 = 30;

/// Scheduled tick delay when spreading or clearing water between gutters.
pub const GUTTER_SPREAD_DELAY_TICKS: i32 = 6;

/// Simple bottom-slab voxel shape for `RoofTopNew` (`Block.box(0, 0, 0, 16, 8, 16)`).
pub const ROOF_TOP_SHAPE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 0.5, 1.0];

/// Bottom-slab voxel shape for `AwningBlock` (`Block.box(0, 0, 0, 16, 8, 16)`).
pub const AWNING_SHAPE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 0.5, 1.0];

/// Bottom-half voxel shape for `Lower` (`Block.box(0, 0, 0, 16, 8, 16)`).
pub const LOWER_BOTTOM_SHAPE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 0.5, 1.0];

/// Top-half voxel shape for `Lower` (`Block.box(0, 8, 0, 16, 16, 16)`).
pub const LOWER_TOP_SHAPE: [f64; 6] = [0.0, 0.5, 0.0, 1.0, 1.0, 1.0];

/// Base frame shape for `RoofGlass` (`Block.box(0, 0.01, 0, 16, 8, 16)`).
pub const ROOF_GLASS_COMMON_SHAPE: [f64; 6] = [0.0, 0.000625, 0.0, 1.0, 0.5, 1.0];

/// Outline/closed-collision boxes for `RoofGlass` matching `RoofGlass.getShape`.
pub fn roof_glass_closed_shapes(facing: Facing) -> [[f64; 6]; 2] {
    let pane = match facing {
        Facing::North => [0.0, 0.5, 0.0, 0.5, 0.9375, 1.0],  // CLOSED4
        Facing::South => [0.5, 0.5, 0.0, 1.0, 0.9375, 1.0],  // CLOSED2
        Facing::West => [0.0, 0.5, 0.5, 1.0, 0.9375, 1.0],   // CLOSED1
        Facing::East => [0.0, 0.5, 0.0, 1.0, 0.9375, 0.5],   // CLOSED3
    };
    [ROOF_GLASS_COMMON_SHAPE, pane]
}

/// 12 voxel-shape variants extracted from `RainGutter.<clinit>` (`0..=11`).
pub const RAIN_GUTTER_SHAPES: [&[[f64; 6]]; 12] = [
    &[
        [0.9375, 0.75, 0.0, 1.0, 0.9375, 1.0],
        [0.6875, 0.75, 0.0, 0.75, 0.9375, 1.0],
        [0.75, 0.6875, 0.0, 0.9375, 0.75, 1.0],
    ],
    &[
        [0.0, 0.75, 0.9375, 1.0, 0.9375, 1.0],
        [0.0, 0.75, 0.6875, 1.0, 0.9375, 0.75],
        [0.0, 0.6875, 0.75, 1.0, 0.75, 0.9375],
    ],
    &[
        [0.25, 0.75, 0.0, 0.3125, 0.9375, 1.0],
        [0.0, 0.75, 0.0, 0.0625, 0.9375, 1.0],
        [0.0625, 0.6875, 0.0, 0.25, 0.75, 1.0],
    ],
    &[
        [0.0, 0.75, 0.25, 1.0, 0.9375, 0.3125],
        [0.0, 0.75, 0.0, 1.0, 0.9375, 0.0625],
        [0.0, 0.6875, 0.0625, 1.0, 0.75, 0.25],
    ],
    &[
        [0.9375, 0.75, 0.0, 1.0, 0.9375, 1.0],
        [0.6875, 0.75, 0.0, 0.75, 0.9375, 0.75],
        [0.75, 0.6875, 0.0, 0.9375, 0.75, 0.9375],
        [0.0, 0.75, 0.6875, 0.6875, 0.9375, 0.75],
        [0.0, 0.75, 0.9375, 0.9375, 0.9375, 1.0],
        [0.0, 0.6875, 0.75, 0.75, 0.75, 0.9375],
    ],
    &[
        [0.0, 0.75, 0.9375, 1.0, 0.9375, 1.0],
        [0.25, 0.75, 0.6875, 1.0, 0.9375, 0.75],
        [0.0625, 0.6875, 0.75, 1.0, 0.75, 0.9375],
        [0.25, 0.75, 0.0, 0.3125, 0.9375, 0.6875],
        [0.0, 0.75, 0.0, 0.0625, 0.9375, 0.9375],
        [0.0625, 0.6875, 0.0, 0.25, 0.75, 0.75],
    ],
    &[
        [0.0, 0.75, 0.0, 0.0625, 0.9375, 1.0],
        [0.25, 0.75, 0.25, 0.3125, 0.9375, 1.0],
        [0.0625, 0.6875, 0.0625, 0.25, 0.75, 1.0],
        [0.3125, 0.75, 0.25, 1.0, 0.9375, 0.3125],
        [0.0625, 0.75, 0.0, 1.0, 0.9375, 0.0625],
        [0.25, 0.6875, 0.0625, 1.0, 0.75, 0.25],
    ],
    &[
        [0.0, 0.75, 0.0, 1.0, 0.9375, 0.0625],
        [0.0, 0.75, 0.25, 0.75, 0.9375, 0.3125],
        [0.0, 0.6875, 0.0625, 0.9375, 0.75, 0.25],
        [0.6875, 0.75, 0.3125, 0.75, 0.9375, 1.0],
        [0.9375, 0.75, 0.0625, 1.0, 0.9375, 1.0],
        [0.75, 0.6875, 0.25, 0.9375, 0.75, 1.0],
    ],
    &[
        [0.6875, 0.75, 0.6875, 0.75, 0.9375, 1.0],
        [0.75, 0.6875, 0.75, 0.9375, 0.75, 1.0],
        [0.9375, 0.75, 0.9375, 1.0, 0.9375, 1.0],
        [0.75, 0.75, 0.6875, 1.0, 0.9375, 0.75],
        [0.9375, 0.6875, 0.75, 1.0, 0.75, 0.9375],
    ],
    &[
        [0.0, 0.75, 0.6875, 0.3125, 0.9375, 0.75],
        [0.0, 0.6875, 0.75, 0.25, 0.75, 0.9375],
        [0.0, 0.75, 0.9375, 0.0625, 0.9375, 1.0],
        [0.25, 0.75, 0.75, 0.3125, 0.9375, 1.0],
        [0.0625, 0.6875, 0.9375, 0.25, 0.75, 1.0],
    ],
    &[
        [0.25, 0.75, 0.0, 0.3125, 0.9375, 0.3125],
        [0.0625, 0.6875, 0.0, 0.25, 0.75, 0.25],
        [0.0, 0.75, 0.0, 0.0625, 0.9375, 0.0625],
        [0.0, 0.75, 0.25, 0.25, 0.9375, 0.3125],
        [0.0, 0.6875, 0.0625, 0.0625, 0.75, 0.25],
    ],
    &[
        [0.6875, 0.75, 0.25, 1.0, 0.9375, 0.3125],
        [0.75, 0.6875, 0.0625, 1.0, 0.75, 0.25],
        [0.9375, 0.75, 0.0, 1.0, 0.9375, 0.0625],
        [0.6875, 0.75, 0.0, 0.75, 0.9375, 0.25],
        [0.75, 0.6875, 0.0, 0.9375, 0.75, 0.0625],
    ],
];

/// Exact shape index table from `RainGutter.getShapeIndex(StairsShape, Direction)`.
pub const fn rain_gutter_shape_index(facing: Facing, shape: StairsShape) -> usize {
    match shape {
        StairsShape::OuterRight => match facing {
            Facing::West => 10,
            Facing::East => 8,
            Facing::South => 9,
            Facing::North => 11,
        },
        StairsShape::InnerRight => match facing {
            Facing::West => 6,
            Facing::East => 4,
            Facing::South => 5,
            Facing::North => 7,
        },
        StairsShape::OuterLeft => match facing {
            Facing::West => 9,
            Facing::East => 11,
            Facing::South => 8,
            Facing::North => 10,
        },
        StairsShape::InnerLeft => match facing {
            Facing::West => 5,
            Facing::East => 7,
            Facing::South => 4,
            Facing::North => 6,
        },
        StairsShape::Straight => match facing {
            Facing::West => 2,
            Facing::East => 0,
            Facing::South => 1,
            Facing::North => 3,
        },
    }
}

/// 12 voxel-shape variants extracted from `GutterTall.<clinit>` (`0..=11`, clamped to `[0, 1]`).
pub const GUTTER_TALL_SHAPES: [&[[f64; 6]]; 12] = [
    &[
        [0.375, 0.35, 0.25, 0.625, 0.6125, 0.4625],
        [0.375, 0.35, 0.0, 0.625, 1.0, 0.25],
    ],
    &[
        [0.55, 0.35, 0.375, 0.75625, 0.6125, 0.625],
        [0.75625, 0.35, 0.375, 1.0, 1.0, 0.625],
    ],
    &[
        [0.375, 0.35, 0.54375, 0.625, 0.6125, 0.75],
        [0.375, 0.35, 0.75, 0.625, 1.0, 1.0],
    ],
    &[
        [0.25, 0.35, 0.375, 0.45625, 0.6125, 0.625],
        [0.0, 0.35, 0.375, 0.25, 1.0, 0.625],
    ],
    &[[0.375, 0.0, 0.0, 0.625, 1.0, 0.25]],
    &[[0.75, 0.0, 0.375, 1.0, 1.0, 0.625]],
    &[[0.375, 0.0, 0.75, 0.625, 1.0, 1.0]],
    &[[0.0, 0.0, 0.375, 0.25, 1.0, 0.625]],
    &[
        [0.375, 0.0, 0.0, 0.625, 0.375, 0.25],
        [0.0, 0.75, 0.0, 1.0, 0.9375, 0.3125],
        [0.0, 0.6875, 0.0625, 1.0, 0.75, 0.25],
        [0.375, 0.375, 0.05, 0.625, 0.560937, 0.3125],
        [0.3125, 0.5625, 0.05, 0.6875, 0.935937, 0.4375],
    ],
    &[
        [0.75, 0.0, 0.375, 1.0, 0.375, 0.625],
        [0.6875, 0.75, 0.0, 1.0, 0.9375, 1.0],
        [0.75, 0.6875, 0.0, 0.9375, 0.75, 1.0],
        [0.6875, 0.375, 0.375, 1.0, 0.5625, 0.625],
        [0.5625, 0.5625, 0.3125, 1.0, 0.9375, 0.6875],
    ],
    &[
        [0.375, 0.0, 0.75, 0.625, 0.375, 1.0],
        [0.0, 0.75, 0.6875, 1.0, 0.9375, 1.0],
        [0.0, 0.6875, 0.75, 1.0, 0.75, 0.9375],
        [0.375, 0.375, 0.6875, 0.625, 0.5625, 1.0],
        [0.3125, 0.5625, 0.5625, 0.6875, 0.9375, 1.0],
    ],
    &[
        [0.0, 0.0, 0.375, 0.25, 0.375, 0.625],
        [0.0, 0.75, 0.0, 0.3125, 0.9375, 1.0],
        [0.0625, 0.6875, 0.0, 0.25, 0.75, 1.0],
        [0.0625, 0.375, 0.375, 0.3125, 0.5625, 0.625],
        [0.0625, 0.5625, 0.3125, 0.4375, 0.9375, 0.6875],
    ],
];

/// Exact shape index table from `GutterTall.getShapeIndex(above, below, facing)`.
pub const fn gutter_tall_shape_index(above: bool, below: bool, facing: Facing) -> usize {
    let base = match (above, below) {
        (true, true) => 4,
        (false, true) => 8,
        (_, false) => 0,
    };
    let dir_off = match facing {
        Facing::East => 0,
        Facing::South => 1,
        Facing::West => 2,
        Facing::North => 3,
    };
    base + dir_off
}

/// Check whether a string is a valid namespaced or bare lowercase identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Strip an optional `mcwroofs:` prefix from a block or item id.
pub fn strip_mod_prefix(id: &str) -> &str {
    id.strip_prefix("mcwroofs:").unwrap_or(id)
}

/// Horizontal facing direction used by roofs, awnings, attic windows, and gutters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    North,
    East,
    South,
    West,
}

impl Facing {
    /// All horizontal directions in clockwise order starting at north.
    pub const ALL: [Facing; 4] = [Facing::North, Facing::East, Facing::South, Facing::West];

    /// Serialized blockstate value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Facing::North => "north",
            Facing::East => "east",
            Facing::South => "south",
            Facing::West => "west",
        }
    }

    /// Parse a serialized blockstate value.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Facing::North),
            "east" => Some(Facing::East),
            "south" => Some(Facing::South),
            "west" => Some(Facing::West),
            _ => None,
        }
    }

    /// Opposite horizontal direction.
    pub const fn opposite(self) -> Self {
        match self {
            Facing::North => Facing::South,
            Facing::South => Facing::North,
            Facing::East => Facing::West,
            Facing::West => Facing::East,
        }
    }

    /// Direction rotated 90 degrees clockwise.
    pub const fn cw(self) -> Self {
        match self {
            Facing::North => Facing::East,
            Facing::East => Facing::South,
            Facing::South => Facing::West,
            Facing::West => Facing::North,
        }
    }

    /// Direction rotated 90 degrees counter-clockwise.
    pub const fn ccw(self) -> Self {
        match self {
            Facing::North => Facing::West,
            Facing::West => Facing::South,
            Facing::South => Facing::East,
            Facing::East => Facing::North,
        }
    }

    /// Whether this facing lies along the X axis (`east` or `west`).
    pub const fn is_x_axis(self) -> bool {
        matches!(self, Facing::East | Facing::West)
    }

    /// Whether two facings share the same horizontal axis.
    pub const fn same_axis(self, other: Self) -> bool {
        self.is_x_axis() == other.is_x_axis()
    }

    /// Offset vector `(dx, 0, dz)` in block coordinates.
    pub const fn offset(self) -> [i32; 3] {
        match self {
            Facing::North => [0, 0, -1],
            Facing::South => [0, 0, 1],
            Facing::East => [1, 0, 0],
            Facing::West => [-1, 0, 0],
        }
    }

    /// Rotate this facing by a structure rotation.
    pub const fn rotate(self, turn: Turn) -> Self {
        match turn {
            Turn::None => self,
            Turn::Cw90 => self.cw(),
            Turn::Cw180 => self.opposite(),
            Turn::Ccw90 => self.ccw(),
        }
    }

    /// Mirror this facing across a structure mirror plane.
    pub const fn mirror(self, flip: Flip) -> Self {
        match flip {
            Flip::None => self,
            Flip::LeftRight => match self {
                Facing::North => Facing::South,
                Facing::South => Facing::North,
                other => other,
            },
            Flip::FrontBack => match self {
                Facing::East => Facing::West,
                Facing::West => Facing::East,
                other => other,
            },
        }
    }

    /// Determine horizontal direction from a Minecraft yaw in degrees (`0 = south`, `90 = west`).
    pub fn from_yaw(yaw_deg: f32) -> Self {
        let mut y = yaw_deg % 360.0;
        if y < 0.0 {
            y += 360.0;
        }
        if !(45.0..315.0).contains(&y) {
            Facing::South
        } else if y < 135.0 {
            Facing::West
        } else if y < 225.0 {
            Facing::North
        } else {
            Facing::East
        }
    }
}

/// Structure rotation without Horizon types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    None,
    Cw90,
    Cw180,
    Ccw90,
}

/// Structure mirror plane without Horizon types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flip {
    None,
    LeftRight,
    FrontBack,
}

/// Vertical half property for sloped roof blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Half {
    Bottom,
    Top,
}

impl Half {
    /// Serialized blockstate value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Half::Bottom => "bottom",
            Half::Top => "top",
        }
    }

    /// Parse a serialized blockstate value.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "bottom" => Some(Half::Bottom),
            "top" => Some(Half::Top),
            _ => None,
        }
    }
}

/// Corner shape property shared by sloped roofs, awnings, and base rain gutters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StairsShape {
    Straight,
    InnerLeft,
    InnerRight,
    OuterLeft,
    OuterRight,
}

impl StairsShape {
    /// All valid shapes in canonical order.
    pub const ALL: [StairsShape; 5] = [
        StairsShape::Straight,
        StairsShape::InnerLeft,
        StairsShape::InnerRight,
        StairsShape::OuterLeft,
        StairsShape::OuterRight,
    ];

    /// Serialized blockstate value.
    pub const fn as_str(self) -> &'static str {
        match self {
            StairsShape::Straight => "straight",
            StairsShape::InnerLeft => "inner_left",
            StairsShape::InnerRight => "inner_right",
            StairsShape::OuterLeft => "outer_left",
            StairsShape::OuterRight => "outer_right",
        }
    }

    /// Parse a serialized blockstate value.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "straight" => Some(StairsShape::Straight),
            "inner_left" => Some(StairsShape::InnerLeft),
            "inner_right" => Some(StairsShape::InnerRight),
            "outer_left" => Some(StairsShape::OuterLeft),
            "outer_right" => Some(StairsShape::OuterRight),
            _ => None,
        }
    }

    /// Exact roofing-hammer cycle order from `RoofBlock.useItemOn`.
    pub const fn cycle(self) -> Self {
        match self {
            StairsShape::Straight => StairsShape::InnerLeft,
            StairsShape::InnerLeft => StairsShape::InnerRight,
            StairsShape::InnerRight => StairsShape::OuterLeft,
            StairsShape::OuterLeft => StairsShape::OuterRight,
            StairsShape::OuterRight => StairsShape::Straight,
        }
    }

    /// Swap left and right corners when mirroring a stair-shaped block.
    pub const fn swap_lr(self) -> Self {
        match self {
            StairsShape::Straight => StairsShape::Straight,
            StairsShape::InnerLeft => StairsShape::InnerRight,
            StairsShape::InnerRight => StairsShape::InnerLeft,
            StairsShape::OuterLeft => StairsShape::OuterRight,
            StairsShape::OuterRight => StairsShape::OuterLeft,
        }
    }

    /// Apply a vanilla stair-style mirror to `(facing, shape)`.
    pub const fn mirror_with_facing(self, facing: Facing, flip: Flip) -> Self {
        match flip {
            Flip::LeftRight if !facing.is_x_axis() => self.swap_lr(),
            Flip::FrontBack if facing.is_x_axis() => self.swap_lr(),
            _ => self,
        }
    }
}

/// 16-state ridge shape enum for top roof blocks (`RoofTopNew.RoofPart`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoofPart {
    Pyramid,
    Switched0,
    Switched90,
    FourWay,
    TopEnd0,
    TopEnd90,
    TopEnd180,
    TopEnd270,
    TopOuter0,
    TopOuter90,
    TopOuter180,
    TopOuter270,
    ThreeWay0,
    ThreeWay90,
    ThreeWay180,
    ThreeWay270,
}

impl RoofPart {
    /// All 16 variants in exact upstream enum order.
    pub const ALL: [RoofPart; 16] = [
        RoofPart::Pyramid,
        RoofPart::Switched0,
        RoofPart::Switched90,
        RoofPart::FourWay,
        RoofPart::TopEnd0,
        RoofPart::TopEnd90,
        RoofPart::TopEnd180,
        RoofPart::TopEnd270,
        RoofPart::TopOuter0,
        RoofPart::TopOuter90,
        RoofPart::TopOuter180,
        RoofPart::TopOuter270,
        RoofPart::ThreeWay0,
        RoofPart::ThreeWay90,
        RoofPart::ThreeWay180,
        RoofPart::ThreeWay270,
    ];

    /// Serialized blockstate value.
    pub const fn as_str(self) -> &'static str {
        match self {
            RoofPart::Pyramid => "pyramid",
            RoofPart::Switched0 => "switched_0",
            RoofPart::Switched90 => "switched_90",
            RoofPart::FourWay => "four_way",
            RoofPart::TopEnd0 => "top_end_0",
            RoofPart::TopEnd90 => "top_end_90",
            RoofPart::TopEnd180 => "top_end_180",
            RoofPart::TopEnd270 => "top_end_270",
            RoofPart::TopOuter0 => "top_outer_0",
            RoofPart::TopOuter90 => "top_outer_90",
            RoofPart::TopOuter180 => "top_outer_180",
            RoofPart::TopOuter270 => "top_outer_270",
            RoofPart::ThreeWay0 => "three_way_0",
            RoofPart::ThreeWay90 => "three_way_90",
            RoofPart::ThreeWay180 => "three_way_180",
            RoofPart::ThreeWay270 => "three_way_270",
        }
    }

    /// Parse a serialized blockstate value.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "pyramid" => Some(RoofPart::Pyramid),
            "switched_0" => Some(RoofPart::Switched0),
            "switched_90" => Some(RoofPart::Switched90),
            "four_way" => Some(RoofPart::FourWay),
            "top_end_0" => Some(RoofPart::TopEnd0),
            "top_end_90" => Some(RoofPart::TopEnd90),
            "top_end_180" => Some(RoofPart::TopEnd180),
            "top_end_270" => Some(RoofPart::TopEnd270),
            "top_outer_0" => Some(RoofPart::TopOuter0),
            "top_outer_90" => Some(RoofPart::TopOuter90),
            "top_outer_180" => Some(RoofPart::TopOuter180),
            "top_outer_270" => Some(RoofPart::TopOuter270),
            "three_way_0" => Some(RoofPart::ThreeWay0),
            "three_way_90" => Some(RoofPart::ThreeWay90),
            "three_way_180" => Some(RoofPart::ThreeWay180),
            "three_way_270" => Some(RoofPart::ThreeWay270),
            _ => None,
        }
    }

    /// Cycle to the next part when right-clicked with the roofing hammer.
    pub const fn cycle(self) -> Self {
        match self {
            RoofPart::Pyramid => RoofPart::Switched0,
            RoofPart::Switched0 => RoofPart::Switched90,
            RoofPart::Switched90 => RoofPart::FourWay,
            RoofPart::FourWay => RoofPart::TopEnd0,
            RoofPart::TopEnd0 => RoofPart::TopEnd90,
            RoofPart::TopEnd90 => RoofPart::TopEnd180,
            RoofPart::TopEnd180 => RoofPart::TopEnd270,
            RoofPart::TopEnd270 => RoofPart::TopOuter0,
            RoofPart::TopOuter0 => RoofPart::TopOuter90,
            RoofPart::TopOuter90 => RoofPart::TopOuter180,
            RoofPart::TopOuter180 => RoofPart::TopOuter270,
            RoofPart::TopOuter270 => RoofPart::ThreeWay0,
            RoofPart::ThreeWay0 => RoofPart::ThreeWay90,
            RoofPart::ThreeWay90 => RoofPart::ThreeWay180,
            RoofPart::ThreeWay180 => RoofPart::ThreeWay270,
            RoofPart::ThreeWay270 => RoofPart::Pyramid,
        }
    }

    /// Exact neighbor-connection table verified against `RoofTopNew.getRoofPart(N, E, S, W)`.
    pub const fn from_neighbors(north: bool, east: bool, south: bool, west: bool) -> Self {
        match (north, east, south, west) {
            (false, true, false, true) => RoofPart::Switched90,
            (true, true, true, true) => RoofPart::FourWay,
            (true, false, false, true) => RoofPart::TopOuter0,
            (true, true, false, false) => RoofPart::TopOuter90,
            (false, true, true, false) => RoofPart::TopOuter180,
            (false, false, true, true) => RoofPart::TopOuter270,
            (true, false, false, false) => RoofPart::TopEnd0,
            (false, true, false, false) => RoofPart::TopEnd90,
            (false, false, true, false) => RoofPart::TopEnd180,
            (false, false, false, true) => RoofPart::TopEnd270,
            (true, true, true, false) => RoofPart::ThreeWay0,
            (false, true, true, true) => RoofPart::ThreeWay90,
            (true, false, true, true) => RoofPart::ThreeWay180,
            (true, true, false, true) => RoofPart::ThreeWay270,
            _ => RoofPart::Switched0,
        }
    }
}

/// Upstream Java block archetype for each of the 605 blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoofKind {
    BaseRoof,
    Lower,
    Steep,
    SteepRoof,
    RoofGlass,
    RoofTopNew,
    Awning,
    RainGutter,
    GutterTall,
    FullBlock,
    Slab,
}

impl RoofKind {
    /// Human-readable name for diagnostics and `/mcwroofs info`.
    pub const fn as_str(self) -> &'static str {
        match self {
            RoofKind::BaseRoof => "base_roof",
            RoofKind::Lower => "lower",
            RoofKind::Steep => "steep",
            RoofKind::SteepRoof => "steep_roof",
            RoofKind::RoofGlass => "attic_roof",
            RoofKind::RoofTopNew => "top_roof",
            RoofKind::Awning => "awning",
            RoofKind::RainGutter => "rain_gutter",
            RoofKind::GutterTall => "gutter_tall",
            RoofKind::FullBlock => "full_block",
            RoofKind::Slab => "slab",
        }
    }

    /// Whether this kind is one of the four stair-shaped sloped roof subclasses.
    pub const fn is_sloped_roof(self) -> bool {
        matches!(self, RoofKind::BaseRoof | RoofKind::Lower | RoofKind::Steep | RoofKind::SteepRoof)
    }

    /// Whether two sloped roofs auto-connect corners (`isBaseRoof`, `isLowerRoof`, etc.).
    pub const fn connects_roof_shape(self, other: Self) -> bool {
        self.is_sloped_roof() && (self as u8) == (other as u8)
    }

    /// Whether two blocks connect as awnings / base gutters (`AwningBlock.isBlockStairs`).
    pub const fn connects_awning_shape(self, other: Self) -> bool {
        matches!(self, RoofKind::Awning | RoofKind::RainGutter)
            && matches!(other, RoofKind::Awning | RoofKind::RainGutter)
    }
}

/// Clean-room structural metadata record for a single registered block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockSpec {
    pub id: &'static str,
    pub kind: RoofKind,
    pub sound_block: &'static str,
    pub hardness: f32,
    pub resistance: f32,
    pub requires_tool: bool,
    pub map_color: Option<u8>,
    pub is_fuel: bool,
}

/// Neighbor snapshot for computing stair-like shapes (`facing`, `half`, and matching flag).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NeighborRoof {
    pub facing: Facing,
    pub half: Half,
}

/// Determine placement `half` from clicked vertical face and local click Y (`0.0..=1.0`).
pub fn placement_half(clicked_down: bool, clicked_up: bool, local_hit_y: f64) -> Half {
    if clicked_down || (!clicked_up && local_hit_y > 0.5) {
        Half::Top
    } else {
        Half::Bottom
    }
}

/// Compute `StairsShape` for sloped roof blocks (`BaseRoof`/`Lower`/`Steep`/`SteepRoof`).
///
/// `side_matches` returns whether the adjacent block in `dir` is a different-orientation
/// roof of the same class/half (mirrors `canTakeShape`).
pub fn compute_roof_shape<F>(
    facing: Facing,
    half: Half,
    front: Option<NeighborRoof>,
    back: Option<NeighborRoof>,
    can_take_shape: F,
) -> StairsShape
where
    F: Fn(Facing) -> bool,
{
    if let Some(n) = front
        && n.half == half
        && !n.facing.same_axis(facing)
        && can_take_shape(n.facing.opposite())
    {
        return if n.facing == facing.ccw() {
            StairsShape::OuterLeft
        } else {
            StairsShape::OuterRight
        };
    }

    if let Some(n) = back
        && n.half == half
        && !n.facing.same_axis(facing)
        && can_take_shape(n.facing)
    {
        return if n.facing == facing.ccw() {
            StairsShape::InnerLeft
        } else {
            StairsShape::InnerRight
        };
    }

    StairsShape::Straight
}

/// Compute `StairsShape` for awnings and base rain gutters (`AwningBlock.getShapeProperty`).
pub fn compute_awning_shape(
    facing: Facing,
    front_facing: Option<Facing>,
    back_facing: Option<Facing>,
) -> StairsShape {
    if let Some(f) = front_facing
        && !f.same_axis(facing)
    {
        return if f == facing.ccw() {
            StairsShape::OuterLeft
        } else {
            StairsShape::OuterRight
        };
    }

    if let Some(b) = back_facing
        && !b.same_axis(facing)
    {
        return if b == facing.ccw() {
            StairsShape::InnerLeft
        } else {
            StairsShape::InnerRight
        };
    }

    StairsShape::Straight
}

/// Result of using an item on a `RoofGlass` attic roof block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoofGlassAction {
    /// Rotate facing (`roofing_hammer`).
    CycleFacing(Facing),
    /// Toggle open/closed state and play wooden trapdoor sound.
    ToggleOpen(bool),
}

/// Decide the interaction result on an attic roof window.
pub fn roof_glass_interaction(held_item_id: Option<&str>, facing: Facing, open: bool) -> RoofGlassAction {
    if held_item_id == Some(ROOFING_HAMMER_ID) {
        RoofGlassAction::CycleFacing(facing.cw())
    } else {
        RoofGlassAction::ToggleOpen(!open)
    }
}

/// Result of using an item on an `Awning` block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AwningAction {
    CycleShape(StairsShape),
    Dye(&'static str),
    None,
}

/// Decide the interaction result on a striped awning block.
pub fn awning_interaction(held_item_id: Option<&str>, shape: StairsShape) -> AwningAction {
    let Some(item) = held_item_id else {
        return AwningAction::None;
    };
    if item == ROOFING_HAMMER_ID {
        return AwningAction::CycleShape(shape.cycle());
    }
    if let Some(target) = dyed_awning_block(item) {
        return AwningAction::Dye(target);
    }
    AwningAction::None
}

/// Result of using an item on a `RainGutter` or `GutterTall` block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GutterAction {
    CycleShape(StairsShape),
    FillFromWaterBucket,
    EmptyToBucket,
    EmptyToGlassBottle,
    FillFromWaterPotion,
    Dye(&'static str),
    None,
}

/// Decide the interaction result on a horizontal base rain gutter.
pub fn rain_gutter_interaction(
    held_item_id: Option<&str>,
    is_water_potion: bool,
    shape: StairsShape,
    has_water: bool,
) -> GutterAction {
    let Some(item) = held_item_id else {
        return GutterAction::None;
    };
    if item == ROOFING_HAMMER_ID {
        return GutterAction::CycleShape(shape.cycle());
    }
    if item == "minecraft:water_bucket" && !has_water {
        return GutterAction::FillFromWaterBucket;
    }
    if item == "minecraft:bucket" && has_water {
        return GutterAction::EmptyToBucket;
    }
    if item == "minecraft:glass_bottle" && has_water {
        return GutterAction::EmptyToGlassBottle;
    }
    if item == "minecraft:potion" && is_water_potion && !has_water {
        return GutterAction::FillFromWaterPotion;
    }
    if let Some(target) = dyed_gutter_base_block(item) {
        return GutterAction::Dye(target);
    }
    GutterAction::None
}

/// Decide the interaction result on a vertical middle gutter (`GutterTall`).
pub fn gutter_tall_interaction(
    held_item_id: Option<&str>,
    is_water_potion: bool,
    has_water: bool,
) -> GutterAction {
    let Some(item) = held_item_id else {
        return GutterAction::None;
    };
    if item == "minecraft:water_bucket" && !has_water {
        return GutterAction::FillFromWaterBucket;
    }
    if item == "minecraft:bucket" && has_water {
        return GutterAction::EmptyToBucket;
    }
    if item == "minecraft:glass_bottle" && has_water {
        return GutterAction::EmptyToGlassBottle;
    }
    if item == "minecraft:potion" && is_water_potion && !has_water {
        return GutterAction::FillFromWaterPotion;
    }
    if let Some(target) = dyed_gutter_middle_block(item) {
        return GutterAction::Dye(target);
    }
    GutterAction::None
}

/// Weather-driven water level update for rain gutters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GutterRainAction {
    NoChange,
    FillAndSpread,
    DrainAndClear,
}

/// Compute whether a gutter fills or drains during a random/scheduled tick.
pub fn gutter_rain_decision(is_raining_above: bool, has_water: bool) -> GutterRainAction {
    if is_raining_above && !has_water {
        GutterRainAction::FillAndSpread
    } else if !is_raining_above && has_water {
        GutterRainAction::DrainAndClear
    } else {
        GutterRainAction::NoChange
    }
}

/// Map a Minecraft dye item id to a striped awning block id (15 variants; white passes through).
pub fn dyed_awning_block(dye_item_id: &str) -> Option<&'static str> {
    match dye_item_id {
        "minecraft:light_gray_dye" => Some("mcwroofs:light_gray_striped_awning"),
        "minecraft:gray_dye" => Some("mcwroofs:gray_striped_awning"),
        "minecraft:black_dye" => Some("mcwroofs:black_striped_awning"),
        "minecraft:brown_dye" => Some("mcwroofs:brown_striped_awning"),
        "minecraft:red_dye" => Some("mcwroofs:red_striped_awning"),
        "minecraft:orange_dye" => Some("mcwroofs:orange_striped_awning"),
        "minecraft:yellow_dye" => Some("mcwroofs:yellow_striped_awning"),
        "minecraft:lime_dye" => Some("mcwroofs:lime_striped_awning"),
        "minecraft:green_dye" => Some("mcwroofs:green_striped_awning"),
        "minecraft:cyan_dye" => Some("mcwroofs:cyan_striped_awning"),
        "minecraft:light_blue_dye" => Some("mcwroofs:light_blue_striped_awning"),
        "minecraft:blue_dye" => Some("mcwroofs:blue_striped_awning"),
        "minecraft:purple_dye" => Some("mcwroofs:purple_striped_awning"),
        "minecraft:magenta_dye" => Some("mcwroofs:magenta_striped_awning"),
        "minecraft:pink_dye" => Some("mcwroofs:pink_striped_awning"),
        _ => None,
    }
}

/// Map a Minecraft dye item id to a base rain gutter block id (all 16 colors).
pub fn dyed_gutter_base_block(dye_item_id: &str) -> Option<&'static str> {
    match dye_item_id {
        "minecraft:white_dye" => Some("mcwroofs:gutter_base_white"),
        "minecraft:light_gray_dye" => Some("mcwroofs:gutter_base_light_gray"),
        "minecraft:gray_dye" => Some("mcwroofs:gutter_base_gray"),
        "minecraft:black_dye" => Some("mcwroofs:gutter_base_black"),
        "minecraft:brown_dye" => Some("mcwroofs:gutter_base_brown"),
        "minecraft:red_dye" => Some("mcwroofs:gutter_base_red"),
        "minecraft:orange_dye" => Some("mcwroofs:gutter_base_orange"),
        "minecraft:yellow_dye" => Some("mcwroofs:gutter_base_yellow"),
        "minecraft:lime_dye" => Some("mcwroofs:gutter_base_lime"),
        "minecraft:green_dye" => Some("mcwroofs:gutter_base_green"),
        "minecraft:cyan_dye" => Some("mcwroofs:gutter_base_cyan"),
        "minecraft:light_blue_dye" => Some("mcwroofs:gutter_base_light_blue"),
        "minecraft:blue_dye" => Some("mcwroofs:gutter_base_blue"),
        "minecraft:purple_dye" => Some("mcwroofs:gutter_base_purple"),
        "minecraft:magenta_dye" => Some("mcwroofs:gutter_base_magenta"),
        "minecraft:pink_dye" => Some("mcwroofs:gutter_base_pink"),
        _ => None,
    }
}

/// Map a Minecraft dye item id to a tall/middle rain gutter block id (all 16 colors).
pub fn dyed_gutter_middle_block(dye_item_id: &str) -> Option<&'static str> {
    match dye_item_id {
        "minecraft:white_dye" => Some("mcwroofs:gutter_middle_white"),
        "minecraft:light_gray_dye" => Some("mcwroofs:gutter_middle_light_gray"),
        "minecraft:gray_dye" => Some("mcwroofs:gutter_middle_gray"),
        "minecraft:black_dye" => Some("mcwroofs:gutter_middle_black"),
        "minecraft:brown_dye" => Some("mcwroofs:gutter_middle_brown"),
        "minecraft:red_dye" => Some("mcwroofs:gutter_middle_red"),
        "minecraft:orange_dye" => Some("mcwroofs:gutter_middle_orange"),
        "minecraft:yellow_dye" => Some("mcwroofs:gutter_middle_yellow"),
        "minecraft:lime_dye" => Some("mcwroofs:gutter_middle_lime"),
        "minecraft:green_dye" => Some("mcwroofs:gutter_middle_green"),
        "minecraft:cyan_dye" => Some("mcwroofs:gutter_middle_cyan"),
        "minecraft:light_blue_dye" => Some("mcwroofs:gutter_middle_light_blue"),
        "minecraft:blue_dye" => Some("mcwroofs:gutter_middle_blue"),
        "minecraft:purple_dye" => Some("mcwroofs:gutter_middle_purple"),
        "minecraft:magenta_dye" => Some("mcwroofs:gutter_middle_magenta"),
        "minecraft:pink_dye" => Some("mcwroofs:gutter_middle_pink"),
        _ => None,
    }
}

/// Format a summary line for `/mcwroofs`.
pub fn format_summary(block_count: usize, fuel_count: usize, standalone_items: usize) -> String {
    format!(
        "Macaw's Roofs (Horizon port): {} blocks, {} items ({} furnace-fuel blocks @ {} ticks)",
        block_count,
        block_count + standalone_items,
        fuel_count,
        FUEL_BURN_TICKS
    )
}
