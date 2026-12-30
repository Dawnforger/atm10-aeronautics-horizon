//! Pure domain rules for XyCraft Override (`xycraft_override`).
//!
//! Zero Horizon or game-engine types — unit-tested directly in `tests/logic/`.
//! Every block family, template mapping, color tint, tag membership, and
//! behavioral formula is derived from `xycraft_override-0.7.53.jar` and its
//! `xycraft_core` base classes.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "xycraft_override";

/// Total number of blocks registered by XyCraft Override (2 connected + 26×5 colored).
pub const TOTAL_BLOCKS: usize = 132;

/// Total number of block families declared in `OverrideContent$Block`.
pub const TOTAL_FAMILIES: usize = 28;

/// Damage dealt by `MagmaOverrideBlock.stepOn` to non-sneaking living entities.
pub const MAGMA_HOT_FLOOR_DAMAGE: f32 = 1.0;

/// Delay (ticks) scheduled by `MagmaOverrideBlock.onPlace` and `updateShape` for bubble column updates.
pub const MAGMA_BUBBLE_TICK_DELAY: i32 = 20;

/// Denominator for `CryingObsidianOverrideBlock.animateTick` (`random.nextInt(5) == 0`).
pub const CRYING_OBSIDIAN_TICK_CHANCE: u32 = 5;

/// Offset distance from block center on the active face axis for crying obsidian tear particles.
pub const CRYING_OBSIDIAN_FACE_OFFSET: f64 = 0.6;

/// Maximum vertical scan height when updating downward bubble columns above colored magma blocks.
pub const MAX_BUBBLE_COLUMN_HEIGHT: usize = 384;

/// Gray ARGB tooltip color matching `ChatFormatting.GRAY` (`0xAAAAAA`).
pub const TOOLTIP_COLOR_GRAY: u32 = 0xFFAA_AAAA;

/// Validate a lowercase namespaced or bare identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// The five Xychorium color variants used across XyCraft Override.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum XyColor {
    Blue,
    Green,
    Red,
    Dark,
    Light,
}

impl XyColor {
    pub const ALL: [XyColor; 5] = [
        XyColor::Blue,
        XyColor::Green,
        XyColor::Red,
        XyColor::Dark,
        XyColor::Light,
    ];

    /// Lowercase suffix used in registry IDs (e.g. `stone_bricks_blue`).
    pub const fn as_str(self) -> &'static str {
        match self {
            XyColor::Blue => "blue",
            XyColor::Green => "green",
            XyColor::Red => "red",
            XyColor::Dark => "dark",
            XyColor::Light => "light",
        }
    }

    /// Cloud-overlay RGB hex color from XyCraft Override's block models.
    pub const fn rgb(self) -> u32 {
        match self {
            XyColor::Blue => 0x11_64_FF,
            XyColor::Green => 0x00_FF_00,
            XyColor::Red => 0xFF_00_00,
            XyColor::Dark => 0x1E_1E_1E,
            XyColor::Light => 0xFE_FE_FE,
        }
    }

    /// Crafting gem item ID from `xycraft_world`.
    pub const fn gem_id(self) -> &'static str {
        match self {
            XyColor::Blue => "xycraft_world:xychorium_gem_blue",
            XyColor::Green => "xycraft_world:xychorium_gem_green",
            XyColor::Red => "xycraft_world:xychorium_gem_red",
            XyColor::Dark => "xycraft_world:xychorium_gem_dark",
            XyColor::Light => "xycraft_world:xychorium_gem_light",
        }
    }

    /// Closest vanilla Minecraft `MapColor.id` matching `ColoredBlock.getClosestMaterialColor`.
    pub const fn map_color_id(self) -> u8 {
        nearest_map_color_id(self.rgb())
    }
}

/// Vanilla Minecraft `MapColor` entries `(id, rgb)` used by `ColoredBlock.getClosestMaterialColor`.
pub const MAP_COLOR_PALETTE: &[(u8, u32)] = &[
    (1, 0x7F_B2_38),  // GRASS
    (2, 0xF7_E9_A3),  // SAND
    (3, 0xC7_C7_C7),  // WOOL
    (4, 0xFF_00_00),  // FIRE
    (5, 0xA0_A0_FF),  // ICE
    (6, 0xA7_A7_A7),  // METAL
    (7, 0x00_7C_00),  // PLANT
    (8, 0xFF_FF_FF),  // SNOW
    (9, 0xA4_A8_B8),  // CLAY
    (10, 0x97_6D_4D), // DIRT
    (11, 0x70_70_70), // STONE
    (12, 0x40_40_FF), // WATER
    (13, 0x8F_77_48), // WOOD
    (14, 0xFF_FC_F5), // QUARTZ
    (15, 0xD8_7F_33), // COLOR_ORANGE
    (16, 0xB2_4C_D8), // COLOR_MAGENTA
    (17, 0x66_99_D8), // COLOR_LIGHT_BLUE
    (18, 0xE5_E5_33), // COLOR_YELLOW
    (19, 0x7F_CC_19), // COLOR_LIGHT_GREEN
    (20, 0xF2_7F_A5), // COLOR_PINK
    (21, 0x4C_4C_4C), // COLOR_GRAY
    (22, 0x99_99_99), // COLOR_LIGHT_GRAY
    (23, 0x4C_7F_99), // COLOR_CYAN
    (24, 0x7F_3F_B2), // COLOR_PURPLE
    (25, 0x33_4C_B2), // COLOR_BLUE
    (26, 0x66_4C_33), // COLOR_BROWN
    (27, 0x66_7F_33), // COLOR_GREEN
    (28, 0x99_33_33), // COLOR_RED
    (29, 0x19_19_19), // COLOR_BLACK
    (30, 0xFA_EE_4D), // GOLD
    (31, 0x5C_DB_D5), // DIAMOND
    (32, 0x4A_80_FF), // LAPIS
    (33, 0x00_D9_3A), // EMERALD
];

/// Squared RGB Euclidean distance between two `0xRRGGBB` colors.
pub const fn color_dist_sq(a: u32, b: u32) -> u32 {
    let dr = ((a >> 16) & 0xFF) as i32 - ((b >> 16) & 0xFF) as i32;
    let dg = ((a >> 8) & 0xFF) as i32 - ((b >> 8) & 0xFF) as i32;
    let db = (a & 0xFF) as i32 - (b & 0xFF) as i32;
    (dr * dr + dg * dg + db * db) as u32
}

/// Find the closest vanilla `MapColor.id` in `MAP_COLOR_PALETTE` for an `0xRRGGBB` color.
pub const fn nearest_map_color_id(rgb: u32) -> u8 {
    let mut best_id = 0u8;
    let mut best_dist = u32::MAX;
    let mut i = 0;
    while i < MAP_COLOR_PALETTE.len() {
        let (id, cand) = MAP_COLOR_PALETTE[i];
        let d = color_dist_sq(rgb, cand);
        if d < best_dist {
            best_dist = d;
            best_id = id;
        }
        i += 1;
    }
    best_id
}

/// Behavioral class matching `tv.soaryn.xycraft.override.content.blocks.*` and `xycraft_core`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockKind {
    /// `ConnectedOverrideBlock`: single block with gray tooltip line.
    Connected,
    /// `ColoredBlock`: decorative colored block, spawn-proof by default, closest MapColor.
    Colored,
    /// `PillarColoredBlock`: axis-oriented (`x`/`y`/`z`) colored block with `allow_spawns`.
    Pillar,
    /// `CryingObsidianOverrideBlock`: dripping obsidian tear particles, diamond-tier, dragon-immune.
    CryingObsidian,
    /// `MagmaOverrideBlock`: hot-floor damage, downward bubble column, water extinguish smoke/sound, infiniburn.
    Magma,
}

impl BlockKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            BlockKind::Connected => "connected",
            BlockKind::Colored => "colored",
            BlockKind::Pillar => "pillar",
            BlockKind::CryingObsidian => "crying_obsidian",
            BlockKind::Magma => "magma",
        }
    }

    pub const fn is_colored(self) -> bool {
        !matches!(self, BlockKind::Connected)
    }
}

/// Definition of one block family from `OverrideContent$Block`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockFamily {
    pub base_id: &'static str,
    pub template: &'static str,
    pub kind: BlockKind,
    pub recipe_ingredient: &'static str,
    pub is_stone_brick_tag: bool,
    pub is_purpur_tag: bool,
    pub needs_diamond_tool: bool,
    pub dragon_immune: bool,
    pub infiniburn_overworld: bool,
}

/// Exact 28 block families verified against `OverrideContent$Block` bytecode.
pub const FAMILIES: &[BlockFamily] = &[
    BlockFamily {
        base_id: "smooth_smooth_stone",
        template: "minecraft:smooth_stone",
        kind: BlockKind::Connected,
        recipe_ingredient: "minecraft:smooth_stone",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "smooth_polished_tuff",
        template: "minecraft:polished_tuff",
        kind: BlockKind::Connected,
        recipe_ingredient: "minecraft:polished_tuff",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "stone_bricks",
        template: "minecraft:stone_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:stone_bricks",
        is_stone_brick_tag: true,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "mossy_stone_bricks",
        template: "minecraft:mossy_stone_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:mossy_stone_bricks",
        is_stone_brick_tag: true,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "chiseled_stone_bricks",
        template: "minecraft:chiseled_stone_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:chiseled_stone_bricks",
        is_stone_brick_tag: true,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "chiseled_sandstone",
        template: "minecraft:chiseled_sandstone",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:chiseled_sandstone",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "chiseled_red_sandstone",
        template: "minecraft:chiseled_red_sandstone",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:chiseled_red_sandstone",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "prismarine_bricks",
        template: "minecraft:prismarine_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:prismarine_bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "mud_bricks",
        template: "minecraft:mud_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:mud_bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "bricks",
        template: "minecraft:bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "chiseled_wood_pillar",
        template: "minecraft:oak_planks",
        kind: BlockKind::Pillar,
        recipe_ingredient: "#minecraft:planks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "polished_blackstone_bricks",
        template: "minecraft:polished_blackstone",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:polished_blackstone",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "deepslate_bricks",
        template: "minecraft:deepslate_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:polished_deepslate",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "deepslate_tiles",
        template: "minecraft:deepslate_tiles",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:deepslate_tiles",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "chiseled_deepslate",
        template: "minecraft:chiseled_deepslate",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:chiseled_deepslate",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "chiseled_nether_bricks",
        template: "minecraft:chiseled_nether_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:chiseled_nether_bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "chiseled_polished_blackstone",
        template: "minecraft:chiseled_polished_blackstone",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:chiseled_polished_blackstone",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "gilded_blackstone",
        template: "minecraft:gilded_blackstone",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:gilded_blackstone",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "end_stone_bricks",
        template: "minecraft:end_stone_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:end_stone_bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "purpur_pillar",
        template: "minecraft:purpur_pillar",
        kind: BlockKind::Pillar,
        recipe_ingredient: "minecraft:purpur_pillar",
        is_stone_brick_tag: false,
        is_purpur_tag: true,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "crying_obsidian",
        template: "minecraft:crying_obsidian",
        kind: BlockKind::CryingObsidian,
        recipe_ingredient: "minecraft:crying_obsidian",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: true,
        dragon_immune: true,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "purpur_block",
        template: "minecraft:purpur_block",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:purpur_block",
        is_stone_brick_tag: false,
        is_purpur_tag: true,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "quartz_bricks",
        template: "minecraft:quartz_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:quartz_bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "nether_bricks",
        template: "minecraft:nether_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:nether_bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "red_nether_bricks",
        template: "minecraft:red_nether_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:red_nether_bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "magma",
        template: "minecraft:magma_block",
        kind: BlockKind::Magma,
        recipe_ingredient: "minecraft:magma_block",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: true,
    },
    BlockFamily {
        base_id: "chiseled_tuff",
        template: "minecraft:chiseled_tuff",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:chiseled_tuff",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
    BlockFamily {
        base_id: "chiseled_tuff_bricks",
        template: "minecraft:chiseled_tuff_bricks",
        kind: BlockKind::Colored,
        recipe_ingredient: "minecraft:chiseled_tuff_bricks",
        is_stone_brick_tag: false,
        is_purpur_tag: false,
        needs_diamond_tool: false,
        dragon_immune: false,
        infiniburn_overworld: false,
    },
];

/// Concrete registered block entry derived from a `BlockFamily` and optional `XyColor`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockSpec {
    pub path: String,
    pub id: String,
    pub family: &'static BlockFamily,
    pub color: Option<XyColor>,
}

/// Enumerate all 132 concrete block definitions in deterministic registration order.
pub fn all_blocks() -> Vec<BlockSpec> {
    let mut out = Vec::with_capacity(TOTAL_BLOCKS);
    for family in FAMILIES {
        if family.kind.is_colored() {
            for color in XyColor::ALL {
                let path = format!("{}_{}", family.base_id, color.as_str());
                let id = format!("{MOD_ID}:{path}");
                out.push(BlockSpec {
                    path,
                    id,
                    family,
                    color: Some(color),
                });
            }
        } else {
            let path = family.base_id.to_string();
            let id = format!("{MOD_ID}:{path}");
            out.push(BlockSpec {
                path,
                id,
                family,
                color: None,
            });
        }
    }
    out
}

/// Strip an optional `xycraft_override:` prefix from a block identifier.
fn strip_mod_prefix(id: &str) -> Option<&str> {
    if let Some(rest) = id.strip_prefix("xycraft_override:") {
        Some(rest)
    } else if id.contains(':') {
        None
    } else {
        Some(id)
    }
}

/// Look up a `xycraft_override` block spec by full ID (`xycraft_override:...`) or bare path.
pub fn lookup_block(id: &str) -> Option<BlockSpec> {
    let path = strip_mod_prefix(id)?;
    for family in FAMILIES {
        if !family.kind.is_colored() {
            if path == family.base_id {
                return Some(BlockSpec {
                    path: family.base_id.to_string(),
                    id: format!("{MOD_ID}:{}", family.base_id),
                    family,
                    color: None,
                });
            }
        } else if let Some(rest) = path.strip_prefix(family.base_id).and_then(|s| s.strip_prefix('_'))
        {
            for color in XyColor::ALL {
                if rest == color.as_str() {
                    return Some(BlockSpec {
                        path: path.to_string(),
                        id: format!("{MOD_ID}:{path}"),
                        family,
                        color: Some(color),
                    });
                }
            }
        }
    }
    None
}

/// Filter all blocks matching a `BlockKind`.
pub fn blocks_of_kind(kind: BlockKind) -> Vec<BlockSpec> {
    all_blocks()
        .into_iter()
        .filter(|b| b.family.kind == kind)
        .collect()
}

/// Parse a CLI filter word for `/xycraft_override list <category:word>`.
pub fn parse_kind_filter(word: &str) -> Option<Option<BlockKind>> {
    match word {
        "all" => Some(None),
        "connected" => Some(Some(BlockKind::Connected)),
        "colored" => Some(Some(BlockKind::Colored)),
        "pillar" | "pillars" => Some(Some(BlockKind::Pillar)),
        "crying_obsidian" | "obsidian" => Some(Some(BlockKind::CryingObsidian)),
        "magma" => Some(Some(BlockKind::Magma)),
        _ => None,
    }
}

/// Whether a block ID is one of the 5 colored magma override blocks.
pub fn is_magma_block(id: &str) -> bool {
    lookup_block(id).is_some_and(|b| b.family.kind == BlockKind::Magma)
}

/// Whether a block ID is one of the 5 colored crying obsidian override blocks.
pub fn is_crying_obsidian_block(id: &str) -> bool {
    lookup_block(id).is_some_and(|b| b.family.kind == BlockKind::CryingObsidian)
}

/// Whether a block ID is one of the 10 colored pillar override blocks.
pub fn is_pillar_block(id: &str) -> bool {
    lookup_block(id).is_some_and(|b| b.family.kind == BlockKind::Pillar)
}

/// Whether a block ID is one of the 2 connected override blocks.
pub fn is_connected_block(id: &str) -> bool {
    lookup_block(id).is_some_and(|b| b.family.kind == BlockKind::Connected)
}

/// Whether a block ID is a spawn-proof-by-default colored block (`ColoredBlock`).
pub fn is_colored_block(id: &str) -> bool {
    lookup_block(id).is_some_and(|b| b.family.kind.is_colored())
}

/// Translation key for `ConnectedOverrideBlock.appendToolTip` (`getToolTipKey(0)`).
/// Matches upstream `en_us.json` (`block.xycraft_override.<id>.tooltip.0`).
pub fn tooltip_key(id: &str) -> Option<String> {
    let spec = lookup_block(id)?;
    if spec.family.kind == BlockKind::Connected {
        Some(format!("block.{MOD_ID}.{}.tooltip.0", spec.path))
    } else {
        None
    }
}

/// Whether a magma block should emit fire-extinguish sound/smoke when checked against a fluid.
/// Matches `FluidState.canExtinguish` (in Horizon 26.4.1 `minecraft:fluid` has only `empty`, `water`, `lava`).
pub fn is_extinguishing_fluid_id(fluid_id: &str) -> bool {
    matches!(fluid_id, "minecraft:water" | "water")
}

/// Whether `MagmaOverrideBlock.stepOn` should inflict `hot_floor` damage.
pub const fn should_magma_damage(is_living: bool, is_stepping_carefully: bool) -> bool {
    is_living && !is_stepping_carefully
}

/// Whether `MagmaOverrideBlock.updateShape` should schedule a 20-tick bubble-column update.
pub const fn should_schedule_bubble_tick(direction_is_up: bool, neighbour_is_water: bool) -> bool {
    direction_is_up && neighbour_is_water
}

/// Pitch calculation matching `MagmaOverrideBlock.randomTick`:
/// `2.6f + (random.nextFloat() - random.nextFloat()) * 0.8f`.
pub fn extinguish_sound_pitch(r1: f32, r2: f32) -> f32 {
    2.6 + (r1 - r2) * 0.8
}

/// Count how many blocks directly above a colored magma block should be converted
/// to downward bubble columns (`minecraft:bubble_column[drag=true]`), matching
/// vanilla `BubbleColumnBlock.updateColumn`.
///
/// `blocks_above` lists `(block_id, drag_prop)` starting at `y + 1` upwards.
/// Stops at the first block that is neither `minecraft:water` nor `minecraft:bubble_column`.
pub fn bubble_column_offsets_to_set(blocks_above: &[(&str, Option<&str>)]) -> Vec<i32> {
    let mut updates = Vec::new();
    for (idx, (block_id, drag)) in blocks_above
        .iter()
        .take(MAX_BUBBLE_COLUMN_HEIGHT)
        .enumerate()
    {
        let dy = (idx + 1) as i32;
        if *block_id == "minecraft:water" {
            updates.push(dy);
        } else if *block_id == "minecraft:bubble_column" {
            if *drag != Some("true") {
                updates.push(dy);
            }
        } else {
            break;
        }
    }
    updates
}

/// Compute whether `CryingObsidianOverrideBlock.animateTick` emits a tear particle.
///
/// Matches Java bytecode:
/// - `random.nextInt(5) == 0`
/// - `direction != Direction.UP` (`step != [0, 1, 0]`)
/// - `!state.canOcclude() || !neighbor.isFaceSturdy(opposite)`
pub const fn should_emit_obsidian_tear(
    roll_0_to_4: u32,
    dir_step: [i32; 3],
    self_occludes: bool,
    neighbour_face_sturdy: bool,
) -> bool {
    if roll_0_to_4 != 0 {
        return false;
    }
    if dir_step[0] == 0 && dir_step[1] == 1 && dir_step[2] == 0 {
        return false;
    }
    !self_occludes || !neighbour_face_sturdy
}

/// Relative particle offset inside/outside the crying obsidian block.
///
/// For each axis: if `step[i] == 0`, uses `rand_01[i]`; otherwise uses
/// `0.5 + step[i] as f64 * 0.6`. Returns `None` for `Direction.UP` (`[0, 1, 0]`).
pub fn obsidian_tear_offset(step: [i32; 3], rand_01: [f64; 3]) -> Option<[f64; 3]> {
    if step == [0, 1, 0] {
        return None;
    }
    let axis = |s: i32, r: f64| {
        if s == 0 {
            r
        } else {
            0.5 + (s as f64) * CRYING_OBSIDIAN_FACE_OFFSET
        }
    };
    Some([
        axis(step[0], rand_01[0]),
        axis(step[1], rand_01[1]),
        axis(step[2], rand_01[2]),
    ])
}

/// The six cardinal directions in Minecraft's `Direction.values()` order:
/// Down, Up, North, South, West, East.
pub const DIRECTIONS: [[i32; 3]; 6] = [
    [0, -1, 0], // down
    [0, 1, 0],  // up
    [0, 0, -1], // north
    [0, 0, 1],  // south
    [-1, 0, 0], // west
    [1, 0, 0],  // east
];

/// Pillar axis (`"x"`, `"y"`, or `"z"`) from a clicked face normal step vector.
pub const fn axis_from_face_step(step: [i32; 3]) -> &'static str {
    if step[0] != 0 {
        "x"
    } else if step[2] != 0 {
        "z"
    } else {
        "y"
    }
}

/// Rotate a pillar axis matching `PillarColoredBlock.rotatePillar`.
/// `quarter_turns` is 0 (None), 1 (Clockwise90), 2 (Clockwise180), or 3 (Counterclockwise90).
pub fn rotate_pillar_axis(axis: &str, quarter_turns: u8) -> &'static str {
    let odd = quarter_turns % 2 == 1;
    match (axis, odd) {
        ("x", true) => "z",
        ("z", true) => "x",
        ("x", false) => "x",
        ("z", false) => "z",
        _ => "y",
    }
}

/// Whether a block prevents natural mob spawning (`ColoredBlock` defaults `allow_spawns=false`).
pub fn blocks_natural_spawn(id: &str, allow_spawns_prop: Option<&str>) -> bool {
    is_colored_block(id) && allow_spawns_prop != Some("true")
}

/// Tag summary string for `/xycraft_override check <block:id>`.
pub fn format_block_report(id: &str) -> Option<String> {
    let spec = lookup_block(id)?;
    let color_str = spec.color.map_or("none", XyColor::as_str);
    let map_color = spec
        .color
        .map_or_else(|| "template".to_string(), |c| c.map_color_id().to_string());
    let mut tags = vec!["mineable/pickaxe"];
    if spec.family.needs_diamond_tool {
        tags.push("needs_diamond_tool");
    }
    if spec.family.dragon_immune {
        tags.push("dragon_immune");
    }
    if spec.family.infiniburn_overworld {
        tags.push("infiniburn_overworld");
    }
    if spec.family.is_stone_brick_tag {
        tags.push("stone_bricks");
    }
    if spec.family.is_purpur_tag {
        tags.push("xycraft_override:purpur_blocks");
    }
    let spawn_proof = if spec.family.kind.is_colored() {
        "true (allow_spawns=false default)"
    } else {
        "false"
    };
    Some(format!(
        "[xycraft_override] {} | kind={} | template={} | color={} | map_color={} | spawn_proof={} | tags=[{}]",
        spec.id,
        spec.family.kind.as_str(),
        spec.family.template,
        color_str,
        map_color,
        spawn_proof,
        tags.join(", ")
    ))
}
