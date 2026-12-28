//! Pure domain rules for Macaw's Stairs and Balconies (`mcwstairs`).
//!
//! Zero Horizon types — unit-tested standalone in `tests/logic`.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "mcwstairs";

/// Block hardness shared by all 224 blocks (`BlockInit`: `strength(2.0f, 2.3f)`).
pub const BLOCK_HARDNESS: f32 = 2.0;

/// Block explosion resistance shared by all 224 blocks (`BlockInit`: `strength(2.0f, 2.3f)`).
pub const BLOCK_EXPLOSION_RESISTANCE: f32 = 2.3;

/// Furnace burn time in ticks for all 80 wooden blocks (`FuelItemBlock.getBurnTime`).
pub const WOOD_FUEL_BURN_TIME: i32 = 300;

/// Vanilla `MapColor.WOOD` numeric ID.
pub const MAP_COLOR_WOOD: u8 = 13;

/// Vanilla `MapColor.STONE` numeric ID.
pub const MAP_COLOR_STONE: u8 = 11;

/// Vanilla real block ID used for wood sound effects (never a sound-group name).
pub const SOUND_BLOCK_WOOD: &str = "minecraft:oak_planks";

/// Vanilla real block ID used for stone sound effects (never a sound-group name).
pub const SOUND_BLOCK_STONE: &str = "minecraft:stone";

/// Vanilla item that cycles railing/balcony styles.
pub const STYLE_TOOL_ITEM: &str = "minecraft:shears";

/// Tooltip translation keys matching the upstream item classes.
pub const TOOLTIP_BALCONY: &str = "mcwstairs.balcony.desc";
pub const TOOLTIP_RAILING: &str = "mcwstairs.railing.desc";
pub const TOOLTIP_PLATFORM: &str = "mcwstairs.platform.desc";

/// Horizontal cardinal direction matching Minecraft's `Direction` for horizontal faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    North,
    South,
    East,
    West,
}

impl Facing {
    /// All four horizontal directions in stable order.
    pub const ALL: [Facing; 4] = [Facing::North, Facing::South, Facing::East, Facing::West];

    /// Serialized blockstate property value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Facing::North => "north",
            Facing::South => "south",
            Facing::East => "east",
            Facing::West => "west",
        }
    }

    /// Parse a serialized horizontal direction value.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Facing::North),
            "south" => Some(Facing::South),
            "east" => Some(Facing::East),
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

    /// Horizontal direction from player/placer yaw in degrees (`Direction.fromYRot`).
    ///
    /// In Minecraft: 0° = South (+Z), 90° = West (-X), 180° / -180° = North (-Z), -90° / 270° = East (+X).
    pub fn from_yaw(yaw_deg: f32) -> Self {
        let sector = ((yaw_deg / 90.0) + 0.5).floor() as i32;
        match sector.rem_euclid(4) {
            0 => Facing::South,
            1 => Facing::West,
            2 => Facing::North,
            _ => Facing::East,
        }
    }
}

/// Railing & balcony visual style (`BalconyRailing.RailingStyle`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RailingStyle {
    #[default]
    Classic,
    Harp,
    Smooth,
}

impl RailingStyle {
    /// All styles in cycling order.
    pub const ALL: [RailingStyle; 3] = [RailingStyle::Classic, RailingStyle::Harp, RailingStyle::Smooth];

    /// Serialized blockstate property value.
    pub const fn as_str(self) -> &'static str {
        match self {
            RailingStyle::Classic => "classic",
            RailingStyle::Harp => "harp",
            RailingStyle::Smooth => "smooth",
        }
    }

    /// Parse a serialized style value.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "classic" => Some(RailingStyle::Classic),
            "harp" => Some(RailingStyle::Harp),
            "smooth" => Some(RailingStyle::Smooth),
            _ => None,
        }
    }

    /// Advance to the next style (`classic -> harp -> smooth -> classic`).
    pub const fn next(self) -> Self {
        match self {
            RailingStyle::Classic => RailingStyle::Harp,
            RailingStyle::Harp => RailingStyle::Smooth,
            RailingStyle::Smooth => RailingStyle::Classic,
        }
    }
}

/// Material group distinguishing wooden (fuel, axe, no tool required) vs stone (pickaxe required).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaterialKind {
    Wood,
    Stone,
}

/// Material descriptor for one of the 28 Macaw's Stairs materials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialSpec {
    pub name: &'static str,
    pub kind: MaterialKind,
}

impl MaterialSpec {
    /// Whether this material is wood (300-tick furnace fuel, wood sound, no required tool).
    pub const fn is_wood(self) -> bool {
        matches!(self.kind, MaterialKind::Wood)
    }

    /// Furnace burn time in ticks, if any (`FuelItemBlock`).
    pub const fn burn_time(self) -> Option<i32> {
        if self.is_wood() {
            Some(WOOD_FUEL_BURN_TIME)
        } else {
            None
        }
    }

    /// Whether harvesting requires the correct tool (`requiresCorrectToolForDrops`).
    pub const fn requires_tool(self) -> bool {
        !self.is_wood()
    }

    /// Vanilla `MapColor` numeric ID.
    pub const fn map_color(self) -> u8 {
        if self.is_wood() {
            MAP_COLOR_WOOD
        } else {
            MAP_COLOR_STONE
        }
    }

    /// Real vanilla block ID providing block sound effects.
    pub const fn sound_block(self) -> &'static str {
        if self.is_wood() {
            SOUND_BLOCK_WOOD
        } else {
            SOUND_BLOCK_STONE
        }
    }
}

/// All 28 materials in exact upstream `BlockInit` / `TabInit` order.
pub const MATERIALS: [MaterialSpec; 28] = [
    // 10 wooden materials
    MaterialSpec { name: "oak", kind: MaterialKind::Wood },
    MaterialSpec { name: "spruce", kind: MaterialKind::Wood },
    MaterialSpec { name: "birch", kind: MaterialKind::Wood },
    MaterialSpec { name: "jungle", kind: MaterialKind::Wood },
    MaterialSpec { name: "acacia", kind: MaterialKind::Wood },
    MaterialSpec { name: "dark_oak", kind: MaterialKind::Wood },
    MaterialSpec { name: "crimson", kind: MaterialKind::Wood },
    MaterialSpec { name: "warped", kind: MaterialKind::Wood },
    MaterialSpec { name: "mangrove", kind: MaterialKind::Wood },
    MaterialSpec { name: "cherry", kind: MaterialKind::Wood },
    // 18 stone materials
    MaterialSpec { name: "cobblestone", kind: MaterialKind::Stone },
    MaterialSpec { name: "stone_brick", kind: MaterialKind::Stone },
    MaterialSpec { name: "mossy_cobblestone", kind: MaterialKind::Stone },
    MaterialSpec { name: "mossy_stone_brick", kind: MaterialKind::Stone },
    MaterialSpec { name: "granite", kind: MaterialKind::Stone },
    MaterialSpec { name: "diorite", kind: MaterialKind::Stone },
    MaterialSpec { name: "andesite", kind: MaterialKind::Stone },
    MaterialSpec { name: "cobbled_deepslate", kind: MaterialKind::Stone },
    MaterialSpec { name: "deepslate_brick", kind: MaterialKind::Stone },
    MaterialSpec { name: "brick", kind: MaterialKind::Stone },
    MaterialSpec { name: "mud_brick", kind: MaterialKind::Stone },
    MaterialSpec { name: "sandstone", kind: MaterialKind::Stone },
    MaterialSpec { name: "red_sandstone", kind: MaterialKind::Stone },
    MaterialSpec { name: "prismarine", kind: MaterialKind::Stone },
    MaterialSpec { name: "nether_brick", kind: MaterialKind::Stone },
    MaterialSpec { name: "red_nether_brick", kind: MaterialKind::Stone },
    MaterialSpec { name: "blackstone", kind: MaterialKind::Stone },
    MaterialSpec { name: "quartz", kind: MaterialKind::Stone },
];

/// The 8 block families in exact upstream `BlockInit` / `TabInit` order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    TerraceStairs,
    SkylineStairs,
    CompactStairs,
    BulkStairs,
    LoftStairs,
    Balcony,
    Railing,
    Platform,
}

impl Family {
    /// All 8 families in registration order.
    pub const ALL: [Family; 8] = [
        Family::TerraceStairs,
        Family::SkylineStairs,
        Family::CompactStairs,
        Family::BulkStairs,
        Family::LoftStairs,
        Family::Balcony,
        Family::Railing,
        Family::Platform,
    ];

    /// Suffix used in `<material>_<suffix>`.
    pub const fn suffix(self) -> &'static str {
        match self {
            Family::TerraceStairs => "terrace_stairs",
            Family::SkylineStairs => "skyline_stairs",
            Family::CompactStairs => "compact_stairs",
            Family::BulkStairs => "bulk_stairs",
            Family::LoftStairs => "loft_stairs",
            Family::Balcony => "balcony",
            Family::Railing => "railing",
            Family::Platform => "platform",
        }
    }

    /// Whether this family is one of the 5 stair types extending `LoftStairs`.
    pub const fn is_stairs(self) -> bool {
        matches!(
            self,
            Family::TerraceStairs
                | Family::SkylineStairs
                | Family::CompactStairs
                | Family::BulkStairs
                | Family::LoftStairs
        )
    }

    /// Translation key for the item's hover tooltip, if the upstream item class adds one.
    pub const fn tooltip_key(self) -> Option<&'static str> {
        match self {
            Family::Balcony => Some(TOOLTIP_BALCONY),
            Family::Railing => Some(TOOLTIP_RAILING),
            Family::Platform => Some(TOOLTIP_PLATFORM),
            _ => None,
        }
    }
}

/// Complete specification of one block in `mcwstairs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockSpec {
    pub material: MaterialSpec,
    pub family: Family,
}

impl BlockSpec {
    /// Unqualified path `<material>_<family>`.
    pub fn path(self) -> String {
        format!("{}_{}", self.material.name, self.family.suffix())
    }

    /// Namespaced identifier `mcwstairs:<material>_<family>`.
    pub fn id(self) -> String {
        format!("{MOD_ID}:{}_{}", self.material.name, self.family.suffix())
    }
}

/// All 224 block specs in exact `TabInit` / `BlockInit` order.
pub fn all_blocks() -> Vec<BlockSpec> {
    let mut out = Vec::with_capacity(MATERIALS.len() * Family::ALL.len());
    for family in Family::ALL {
        for material in MATERIALS {
            out.push(BlockSpec { material, family });
        }
    }
    out
}

/// Check whether an identifier belongs to `mcwstairs` and names a `*_balcony` block.
pub fn is_balcony_id(id: &str) -> bool {
    let Some(path) = id.strip_prefix("mcwstairs:") else {
        return false;
    };
    let Some(mat) = path.strip_suffix("_balcony") else {
        return false;
    };
    MATERIALS.iter().any(|m| m.name == mat)
}

/// Check whether an identifier belongs to `mcwstairs` and names a `*_railing` block.
pub fn is_railing_id(id: &str) -> bool {
    let Some(path) = id.strip_prefix("mcwstairs:") else {
        return false;
    };
    let Some(mat) = path.strip_suffix("_railing") else {
        return false;
    };
    MATERIALS.iter().any(|m| m.name == mat)
}

/// Parse a `mcwstairs:<id>` into its `BlockSpec`, if valid.
pub fn lookup_block(id: &str) -> Option<BlockSpec> {
    let path = id.strip_prefix("mcwstairs:")?;
    for family in Family::ALL {
        if let Some(mat_name) = path.strip_suffix(family.suffix()).and_then(|p| p.strip_suffix('_'))
            && let Some(material) = MATERIALS.iter().copied().find(|m| m.name == mat_name)
        {
            return Some(BlockSpec { material, family });
        }
    }
    None
}

/// Validate a Horizon-style namespaced or bare identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Enabled sides on a `BalconyRailing` block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BalconySides {
    pub east: bool,
    pub west: bool,
    pub north: bool,
    pub south: bool,
}

impl BalconySides {
    /// A balcony with only a single side enabled.
    pub const fn single(facing: Facing) -> Self {
        match facing {
            Facing::East => Self { east: true, west: false, north: false, south: false },
            Facing::West => Self { east: false, west: true, north: false, south: false },
            Facing::North => Self { east: false, west: false, north: true, south: false },
            Facing::South => Self { east: false, west: false, north: false, south: true },
        }
    }

    /// Whether the given side is enabled.
    pub const fn has(self, facing: Facing) -> bool {
        match facing {
            Facing::East => self.east,
            Facing::West => self.west,
            Facing::North => self.north,
            Facing::South => self.south,
        }
    }

    /// Return a new `BalconySides` with `facing` enabled if it was unset, or `None` if already set.
    pub const fn with_added(mut self, facing: Facing) -> Option<Self> {
        if self.has(facing) {
            return None;
        }
        match facing {
            Facing::East => self.east = true,
            Facing::West => self.west = true,
            Facing::North => self.north = true,
            Facing::South => self.south = true,
        }
        Some(self)
    }

    /// Number of enabled railing panels (`0..=4`), matching `BalconyRailing.playerWillDestroy`.
    pub const fn count(self) -> u32 {
        (self.east as u32) + (self.west as u32) + (self.north as u32) + (self.south as u32)
    }
}

/// Placement rule for `BalconyRailing.getStateForPlacement`:
/// refuses stacking directly above another `BalconyRailing`, otherwise enables only `player_facing`.
pub const fn balcony_placement(below_is_balcony: bool, player_facing: Facing) -> Option<BalconySides> {
    if below_is_balcony {
        None
    } else {
        Some(BalconySides::single(player_facing))
    }
}

/// Compute `StairRailing.getStateForPlacement` `(facing, toggle)`.
///
/// - If the clicked neighbor block has a horizontal `facing` property, copy it and pick `toggle`
///   from the sub-block click offsets (`frac_x`, `frac_z`).
/// - Otherwise use `player_facing.opposite()` and `toggle = true`.
pub fn railing_placement(
    neighbor_facing: Option<Facing>,
    player_facing: Facing,
    frac_x: f64,
    frac_z: f64,
) -> (Facing, bool) {
    if let Some(d) = neighbor_facing {
        let toggle = match d {
            Facing::North => frac_x <= 0.5,
            Facing::South => frac_x > 0.5,
            Facing::West => frac_z > 0.5,
            Facing::East => frac_z <= 0.5,
        };
        (d, toggle)
    } else {
        (player_facing.opposite(), true)
    }
}

/// Exact `StairPlatform` shape (`box(0, 13, 0, 16, 16, 16)`).
pub const PLATFORM_BOX: [[f64; 6]; 1] = [[0.0, 0.8125, 0.0, 1.0, 1.0, 1.0]];

/// Exact `BalconyRailing` base & directional outline boxes (in block units).
pub const BALCONY_BASE_BOX: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 0.000625, 1.0];
pub const BALCONY_EAST_BOX: [f64; 6] = [1.0, 0.0, 0.0, 1.125, 0.9375, 1.0];
pub const BALCONY_WEST_BOX: [f64; 6] = [-0.125, 0.0, 0.0, 0.0, 0.9375, 1.0];
pub const BALCONY_NORTH_BOX: [f64; 6] = [0.0, 0.0, -0.125, 1.0, 0.9375, 0.0];
pub const BALCONY_SOUTH_BOX: [f64; 6] = [0.0, 0.0, 1.0, 1.0, 0.9375, 1.125];

/// Exact `BalconyRailing` directional collision boxes (in block units, height 26/16).
pub const BALCONY_EAST_COLLISION: [f64; 6] = [0.875, 0.0, 0.0, 1.0, 1.625, 1.0];
pub const BALCONY_WEST_COLLISION: [f64; 6] = [0.0, 0.0, 0.0, 0.0625, 1.625, 1.0];
pub const BALCONY_NORTH_COLLISION: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.625, 0.0625];
pub const BALCONY_SOUTH_COLLISION: [f64; 6] = [0.0, 0.0, 0.875, 1.0, 1.625, 1.0];

/// Outline voxel boxes for `BalconyRailing` with the given enabled sides.
pub fn balcony_outline_boxes(sides: BalconySides) -> Vec<[f64; 6]> {
    let mut boxes = vec![BALCONY_BASE_BOX];
    if sides.east {
        boxes.push(BALCONY_EAST_BOX);
    }
    if sides.west {
        boxes.push(BALCONY_WEST_BOX);
    }
    if sides.north {
        boxes.push(BALCONY_NORTH_BOX);
    }
    if sides.south {
        boxes.push(BALCONY_SOUTH_BOX);
    }
    boxes
}

/// Collision voxel boxes for `BalconyRailing` with the given enabled sides.
/// (`VBASE_COLLISION` is degenerate `(0,0,0,0,1,0)`, so empty when no side is enabled.)
pub fn balcony_collision_boxes(sides: BalconySides) -> Vec<[f64; 6]> {
    let mut boxes = Vec::new();
    if sides.east {
        boxes.push(BALCONY_EAST_COLLISION);
    }
    if sides.west {
        boxes.push(BALCONY_WEST_COLLISION);
    }
    if sides.north {
        boxes.push(BALCONY_NORTH_COLLISION);
    }
    if sides.south {
        boxes.push(BALCONY_SOUTH_COLLISION);
    }
    boxes
}

/// Exact `StairRailing` directional outline boxes (height 20/16).
pub const RAILING_N_BOX: [f64; 6] = [0.0, 0.0, 0.0, 0.1875, 1.25, 1.0];
pub const RAILING_E_BOX: [f64; 6] = [0.0, 0.0, 0.8125, 1.0, 1.25, 1.0];
pub const RAILING_S_BOX: [f64; 6] = [0.8125, 0.0, 0.0, 1.0, 1.25, 1.0];
pub const RAILING_W_BOX: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.25, 0.1875];

/// Exact `StairRailing` directional collision boxes (height 38/16).
pub const RAILING_N_COLLISION: [f64; 6] = [0.0, 0.0, 0.0, 0.1875, 2.375, 1.0];
pub const RAILING_E_COLLISION: [f64; 6] = [0.0, 0.0, 0.8125, 1.0, 2.375, 1.0];
pub const RAILING_S_COLLISION: [f64; 6] = [0.8125, 0.0, 0.0, 1.0, 2.375, 1.0];
pub const RAILING_W_COLLISION: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 2.375, 0.1875];

/// Effective shape slot for `StairRailing` matching `StairRailing$1` switch mapping in bytecode.
const fn railing_shape_slot(facing: Facing, toggle: bool) -> Facing {
    match (facing, toggle) {
        (Facing::North, true) | (Facing::South, false) => Facing::North,
        (Facing::North, false) | (Facing::South, true) => Facing::South,
        (Facing::East, true) | (Facing::West, false) => Facing::West,
        (Facing::East, false) | (Facing::West, true) => Facing::East,
    }
}

/// Outline voxel box for `StairRailing`.
pub const fn railing_outline_box(facing: Facing, toggle: bool) -> [f64; 6] {
    match railing_shape_slot(facing, toggle) {
        Facing::North => RAILING_N_BOX,
        Facing::South => RAILING_S_BOX,
        Facing::East => RAILING_E_BOX,
        Facing::West => RAILING_W_BOX,
    }
}

/// Collision voxel box for `StairRailing`.
pub const fn railing_collision_box(facing: Facing, toggle: bool) -> [f64; 6] {
    match railing_shape_slot(facing, toggle) {
        Facing::North => RAILING_N_COLLISION,
        Facing::South => RAILING_S_COLLISION,
        Facing::East => RAILING_E_COLLISION,
        Facing::West => RAILING_W_COLLISION,
    }
}

// === Shared stair collision shapes (`LoftStairs`, inherited by all 5 stair families) ===
pub const STAIRS_N_COLLISION: &[[f64; 6]] = &[[0.0, 0.5, 0.0, 1.0, 1.0, 0.5], [0.0, 0.0, 0.0, 1.0, 0.5, 1.0]];
pub const STAIRS_S_COLLISION: &[[f64; 6]] = &[[0.0, 0.5, 0.5, 1.0, 1.0, 1.0], [0.0, 0.0, 0.0, 1.0, 0.5, 1.0]];
pub const STAIRS_E_COLLISION: &[[f64; 6]] = &[[0.5, 0.5, 0.0, 1.0, 1.0, 1.0], [0.0, 0.0, 0.0, 1.0, 0.5, 1.0]];
pub const STAIRS_W_COLLISION: &[[f64; 6]] = &[[0.0, 0.5, 0.0, 0.5, 1.0, 1.0], [0.0, 0.0, 0.0, 1.0, 0.5, 1.0]];

// === Exact outline shapes for all 5 stair families ===
pub const LOFT_N: &[[f64; 6]] = &[[0.0, 0.3125, 0.5, 1.0, 0.5, 1.0], [0.0, 0.8125, 0.0, 1.0, 1.0, 0.5]];
pub const LOFT_S: &[[f64; 6]] = &[[0.0, 0.3125, 0.0, 1.0, 0.5, 0.5], [0.0, 0.8125, 0.5, 1.0, 1.0, 1.0]];
pub const LOFT_E: &[[f64; 6]] = &[[0.0, 0.3125, 0.0, 0.5, 0.5, 1.0], [0.5, 0.8125, 0.0, 1.0, 1.0, 1.0]];
pub const LOFT_W: &[[f64; 6]] = &[[0.5, 0.3125, 0.0, 1.0, 0.5, 1.0], [0.0, 0.8125, 0.0, 0.5, 1.0, 1.0]];

pub const SKYLINE_N: &[[f64; 6]] = &[
    [0.1875, 0.0, 0.875, 0.3125, 0.375, 0.99375],
    [0.6875, 0.0, 0.875, 0.8125, 0.375, 0.99375],
    [0.0, 0.375, 0.5, 1.0, 0.5, 1.0],
    [0.0, 0.875, 0.0, 1.0, 1.0, 0.5],
    [0.1875, 0.25, 0.375, 0.3125, 0.875, 0.5],
    [0.1875, 0.25, 0.5, 0.3125, 0.375, 0.875],
    [0.1875, 0.75, 0.0, 0.3125, 0.875, 0.375],
    [0.6875, 0.25, 0.5, 0.8125, 0.375, 0.875],
    [0.6875, 0.25, 0.375, 0.8125, 0.875, 0.5],
    [0.6875, 0.75, 0.0, 0.8125, 0.875, 0.375],
];
pub const SKYLINE_S: &[[f64; 6]] = &[
    [0.6875, 0.0, 0.0, 0.8125, 0.375, 0.11875],
    [0.1875, 0.0, 0.0, 0.3125, 0.375, 0.11875],
    [0.0, 0.375, -0.00625, 1.0, 0.5, 0.49375],
    [0.0, 0.875, 0.49375, 1.0, 1.0, 0.99375],
    [0.6875, 0.25, 0.49375, 0.8125, 0.875, 0.61875],
    [0.6875, 0.25, 0.11875, 0.8125, 0.375, 0.49375],
    [0.6875, 0.75, 0.61875, 0.8125, 0.875, 0.99375],
    [0.1875, 0.25, 0.11875, 0.3125, 0.375, 0.49375],
    [0.1875, 0.25, 0.49375, 0.3125, 0.875, 0.61875],
    [0.1875, 0.75, 0.61875, 0.3125, 0.875, 0.99375],
];
pub const SKYLINE_E: &[[f64; 6]] = &[
    [0.00625, 0.0, 0.1875, 0.125, 0.375, 0.3125],
    [0.00625, 0.0, 0.6875, 0.125, 0.375, 0.8125],
    [0.0, 0.375, 0.0, 0.5, 0.5, 1.0],
    [0.5, 0.875, 0.0, 1.0, 1.0, 1.0],
    [0.5, 0.25, 0.1875, 0.625, 0.875, 0.3125],
    [0.125, 0.25, 0.1875, 0.5, 0.375, 0.3125],
    [0.625, 0.75, 0.1875, 1.0, 0.875, 0.3125],
    [0.125, 0.25, 0.6875, 0.5, 0.375, 0.8125],
    [0.5, 0.25, 0.6875, 0.625, 0.875, 0.8125],
    [0.625, 0.75, 0.6875, 1.0, 0.875, 0.8125],
];
pub const SKYLINE_W: &[[f64; 6]] = &[
    [0.875, 0.0, 0.6875, 0.99375, 0.375, 0.8125],
    [0.875, 0.0, 0.1875, 0.99375, 0.375, 0.3125],
    [0.5, 0.375, 0.0, 1.0, 0.5, 1.0],
    [0.0, 0.875, 0.0, 0.5, 1.0, 1.0],
    [0.375, 0.25, 0.6875, 0.5, 0.875, 0.8125],
    [0.5, 0.25, 0.6875, 0.875, 0.375, 0.8125],
    [0.0, 0.75, 0.6875, 0.375, 0.875, 0.8125],
    [0.5, 0.25, 0.1875, 0.875, 0.375, 0.3125],
    [0.375, 0.25, 0.1875, 0.5, 0.875, 0.3125],
    [0.0, 0.75, 0.1875, 0.375, 0.875, 0.3125],
];

pub const TERRACE_N: &[[f64; 6]] = &[
    [0.0, 0.375, 0.4375, 1.0, 0.5, 0.9375],
    [0.0, 0.875, 0.0, 1.0, 1.0, 0.5],
    [0.3125, 0.0, 0.875, 0.6875, 0.125, 1.0],
    [0.3125, 0.125, 0.75, 0.6875, 0.25, 0.875],
    [0.3125, 0.25, 0.625, 0.6875, 0.375, 0.75],
    [0.3125, 0.5, 0.375, 0.6875, 0.625, 0.5],
    [0.3125, 0.625, 0.25, 0.6875, 0.75, 0.375],
    [0.3125, 0.75, 0.125, 0.6875, 0.875, 0.25],
];
pub const TERRACE_S: &[[f64; 6]] = &[
    [0.0, 0.375, 0.0625, 1.0, 0.5, 0.5625],
    [0.0, 0.875, 0.5, 1.0, 1.0, 1.0],
    [0.3125, 0.0, 0.0, 0.6875, 0.125, 0.125],
    [0.3125, 0.125, 0.125, 0.6875, 0.25, 0.25],
    [0.3125, 0.25, 0.25, 0.6875, 0.375, 0.375],
    [0.3125, 0.5, 0.5, 0.6875, 0.625, 0.625],
    [0.3125, 0.625, 0.625, 0.6875, 0.75, 0.75],
    [0.3125, 0.75, 0.75, 0.6875, 0.875, 0.875],
];
pub const TERRACE_E: &[[f64; 6]] = &[
    [0.0625, 0.375, 0.0, 0.5625, 0.5, 1.0],
    [0.5, 0.875, 0.0, 1.0, 1.0, 1.0],
    [0.0, 0.0, 0.3125, 0.125, 0.125, 0.6875],
    [0.125, 0.125, 0.3125, 0.25, 0.25, 0.6875],
    [0.25, 0.25, 0.3125, 0.375, 0.375, 0.6875],
    [0.5, 0.5, 0.3125, 0.625, 0.625, 0.6875],
    [0.625, 0.625, 0.3125, 0.75, 0.75, 0.6875],
    [0.75, 0.75, 0.3125, 0.875, 0.875, 0.6875],
];
pub const TERRACE_W: &[[f64; 6]] = &[
    [0.4375, 0.375, 0.0, 0.9375, 0.5, 1.0],
    [0.0, 0.875, 0.0, 0.5, 1.0, 1.0],
    [0.875, 0.0, 0.3125, 1.0, 0.125, 0.6875],
    [0.75, 0.125, 0.3125, 0.875, 0.25, 0.6875],
    [0.625, 0.25, 0.3125, 0.75, 0.375, 0.6875],
    [0.375, 0.5, 0.3125, 0.5, 0.625, 0.6875],
    [0.25, 0.625, 0.3125, 0.375, 0.75, 0.6875],
    [0.125, 0.75, 0.3125, 0.25, 0.875, 0.6875],
];

pub const COMPACT_N: &[[f64; 6]] = &[
    [0.0, 0.0375, 0.338594, 1.000625, 0.6625, 0.675625],
    [0.0, 0.0, 0.674375, 1.000625, 0.33125, 1.00625],
    [0.0, 0.375, 0.006875, 1.000625, 1.0, 0.338594],
];
pub const COMPACT_S: &[[f64; 6]] = &[
    [0.0, 0.0375, 0.3375, 1.0, 0.6625, 0.675],
    [0.0, 0.0, 0.006875, 1.001094, 0.33125, 0.338875],
    [0.0, 0.375, 0.675, 1.001094, 1.0, 1.006406],
];
pub const COMPACT_E: &[[f64; 6]] = &[
    [0.33125, 0.0375, 0.00625, 0.66875, 0.6625, 1.0075],
    [0.000625, 0.0, 0.00625, 0.3325, 0.33125, 1.0075],
    [0.66875, 0.375, 0.00625, 1.0, 1.0, 1.0075],
];
pub const COMPACT_W: &[[f64; 6]] = &[
    [0.331875, 0.0375, 0.00625, 0.669687, 0.6625, 1.0075],
    [0.668438, 0.0, 0.00625, 1.0, 0.33125, 1.0075],
    [0.000625, 0.375, 0.00625, 0.331875, 1.0, 1.0075],
];

pub const BULK_N: &[[f64; 6]] = &[
    [0.125, 0.125, 0.6875, 1.0, 0.375, 0.875],
    [0.125, 0.25, 0.625, 1.0, 0.375, 0.6875],
    [0.125, 0.625, 0.25, 1.0, 0.8125, 0.375],
    [0.125, 0.75, 0.1875, 1.0, 0.8125, 0.25],
    [0.0, 0.125, 0.625, 1.0, 0.25, 1.0],
    [0.0, 0.25, 0.5, 1.0, 0.375, 1.0],
    [0.0, 0.0, 0.75, 1.0, 0.125, 1.0],
    [0.0, 0.625, 0.125, 1.0, 0.75, 0.5],
    [0.0, 0.375, 0.375, 1.0, 0.5, 1.0],
    [0.0, 0.5, 0.25, 1.0, 0.625, 0.5],
    [0.0, 0.75, 0.0, 1.0, 1.0, 0.5],
    [0.0, 0.8125, 0.5, 1.0, 1.0, 0.5625],
    [0.0, 0.3125, 1.0, 1.0, 0.5, 1.0625],
];
pub const BULK_S: &[[f64; 6]] = &[
    [0.0, 0.125, 0.125, 0.875, 0.375, 0.3125],
    [0.0, 0.25, 0.3125, 0.875, 0.375, 0.375],
    [0.0, 0.625, 0.625, 0.875, 0.8125, 0.75],
    [0.0, 0.75, 0.75, 0.875, 0.8125, 0.8125],
    [0.0, 0.125, 0.0, 1.0, 0.25, 0.375],
    [0.0, 0.25, 0.0, 1.0, 0.375, 0.5],
    [0.0, 0.0, 0.0, 1.0, 0.125, 0.25],
    [0.0, 0.625, 0.5, 1.0, 0.75, 0.875],
    [0.0, 0.375, 0.0, 1.0, 0.5, 0.625],
    [0.0, 0.5, 0.5, 1.0, 0.625, 0.75],
    [0.0, 0.75, 0.5, 1.0, 1.0, 1.0],
    [0.0, 0.8125, 0.4375, 1.0, 1.0, 0.5],
    [0.0, 0.3125, -0.0625, 1.0, 0.5, 0.0],
];
pub const BULK_E: &[[f64; 6]] = &[
    [0.125, 0.125, 0.125, 0.3125, 0.375, 1.0],
    [0.3125, 0.25, 0.125, 0.375, 0.375, 1.0],
    [0.625, 0.625, 0.125, 0.75, 0.8125, 1.0],
    [0.75, 0.75, 0.125, 0.8125, 0.8125, 1.0],
    [0.0, 0.125, 0.0, 0.375, 0.25, 1.0],
    [0.0, 0.25, 0.0, 0.5, 0.375, 1.0],
    [0.0, 0.0, 0.0, 0.25, 0.125, 1.0],
    [0.5, 0.625, 0.0, 0.875, 0.75, 1.0],
    [0.0, 0.375, 0.0, 0.625, 0.5, 1.0],
    [0.5, 0.5, 0.0, 0.75, 0.625, 1.0],
    [0.5, 0.75, 0.0, 1.0, 1.0, 1.0],
    [0.4375, 0.8125, 0.0, 0.5, 1.0, 1.0],
    [-0.0625, 0.3125, 0.0, 0.0, 0.5, 1.0],
];
pub const BULK_W: &[[f64; 6]] = &[
    [0.6875, 0.125, 0.0, 0.875, 0.375, 0.875],
    [0.625, 0.25, 0.0, 0.6875, 0.375, 0.875],
    [0.25, 0.625, 0.0, 0.375, 0.8125, 0.875],
    [0.1875, 0.75, 0.0, 0.25, 0.8125, 0.875],
    [0.625, 0.125, 0.0, 1.0, 0.25, 1.0],
    [0.5, 0.25, 0.0, 1.0, 0.375, 1.0],
    [0.75, 0.0, 0.0, 1.0, 0.125, 1.0],
    [0.125, 0.625, 0.0, 0.5, 0.75, 1.0],
    [0.375, 0.375, 0.0, 1.0, 0.5, 1.0],
    [0.25, 0.5, 0.0, 0.5, 0.625, 1.0],
    [0.0, 0.75, 0.0, 0.5, 1.0, 1.0],
    [0.5, 0.8125, 0.0, 0.5625, 1.0, 1.0],
    [1.0, 0.3125, 0.0, 1.0625, 0.5, 1.0],
];

/// Outline voxel boxes for one of the 5 stair families facing `facing`.
pub const fn stair_outline_boxes(family: Family, facing: Facing) -> &'static [[f64; 6]] {
    match (family, facing) {
        (Family::LoftStairs, Facing::North) => LOFT_N,
        (Family::LoftStairs, Facing::South) => LOFT_S,
        (Family::LoftStairs, Facing::East) => LOFT_E,
        (Family::LoftStairs, Facing::West) => LOFT_W,
        (Family::SkylineStairs, Facing::North) => SKYLINE_N,
        (Family::SkylineStairs, Facing::South) => SKYLINE_S,
        (Family::SkylineStairs, Facing::East) => SKYLINE_E,
        (Family::SkylineStairs, Facing::West) => SKYLINE_W,
        (Family::TerraceStairs, Facing::North) => TERRACE_N,
        (Family::TerraceStairs, Facing::South) => TERRACE_S,
        (Family::TerraceStairs, Facing::East) => TERRACE_E,
        (Family::TerraceStairs, Facing::West) => TERRACE_W,
        (Family::CompactStairs, Facing::North) => COMPACT_N,
        (Family::CompactStairs, Facing::South) => COMPACT_S,
        (Family::CompactStairs, Facing::East) => COMPACT_E,
        (Family::CompactStairs, Facing::West) => COMPACT_W,
        (Family::BulkStairs, Facing::North) => BULK_N,
        (Family::BulkStairs, Facing::South) => BULK_S,
        (Family::BulkStairs, Facing::East) => BULK_E,
        (Family::BulkStairs, Facing::West) => BULK_W,
        _ => &[],
    }
}

/// Collision voxel boxes shared by all 5 stair families facing `facing`.
pub const fn stair_collision_boxes(facing: Facing) -> &'static [[f64; 6]] {
    match facing {
        Facing::North => STAIRS_N_COLLISION,
        Facing::South => STAIRS_S_COLLISION,
        Facing::East => STAIRS_E_COLLISION,
        Facing::West => STAIRS_W_COLLISION,
    }
}
