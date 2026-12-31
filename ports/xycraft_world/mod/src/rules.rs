//! Pure domain rules for XyCraft World (`xycraft_world`).
//!
//! Zero Horizon types live in this module so it can be unit-tested standalone in `tests/logic`.
//! Every block ID, item ID, hardness, explosion resistance, light level, XP drop, redstone lamp
//! formula, and worldgen parameter is derived from clean-room analysis of `xycraft_world-0.7.53`.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "xycraft_world";

/// Expected exact count of blockstate-backed blocks in XyCraft World 0.7.53.
pub const EXPECTED_BLOCK_COUNT: usize = 332;

/// Expected exact count of standalone (item-only) items in XyCraft World 0.7.53.
pub const EXPECTED_STANDALONE_ITEM_COUNT: usize = 12;

/// Xychorium ore XP drop bounds (`UniformInt.of(1, 5)` in `OreColoredBlock`).
pub const XYCHORIUM_ORE_XP_MIN: i32 = 1;
pub const XYCHORIUM_ORE_XP_MAX: i32 = 5;

/// Obsidian hardness (`50.0`) divided by 3 for Immortal glass/stone/aluminum blocks.
pub const IMMORTAL_HARDNESS: f32 = 50.0 / 3.0;

/// Explosion resistance for Immortal blocks (`9001.0f` in `ImmortalGlassBlock`).
pub const IMMORTAL_RESISTANCE: f32 = 9001.0;

/// Geyser block strength (`strength(50.0f, 1200.0f)` in `GeyserBlock`).
pub const GEYSER_HARDNESS: f32 = 50.0;
pub const GEYSER_RESISTANCE: f32 = 1200.0;

/// Geyser outline/collision box in block units (`box(0, 0, 0, 16, 13, 16)`).
pub const GEYSER_SHAPE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 13.0 / 16.0, 1.0];

/// Geyser structure placement constants (`harvestable_node_set.json`).
pub const GEYSER_STRUCTURE_SPACING: u32 = 15;
pub const GEYSER_STRUCTURE_SEPARATION: u32 = 7;
pub const GEYSER_STRUCTURE_SALT: u32 = 918_273_645;
pub const GEYSER_CLEARANCE_MIN: f32 = 5.6;
pub const GEYSER_CLEARANCE_MAX: f32 = 5.7;

/// Minimum brightness multiplier for unpowered RGB lamps (`Mth.clamp(l/15, 0.2, 1.0)`).
pub const LAMP_MIN_TINT_FACTOR: f32 = 0.2;

/// Five Xychorium crystal colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum XyColor {
    Blue,
    Dark,
    Green,
    Light,
    Red,
}

impl XyColor {
    pub const ALL: [XyColor; 5] = [
        XyColor::Blue,
        XyColor::Dark,
        XyColor::Green,
        XyColor::Light,
        XyColor::Red,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            XyColor::Blue => "blue",
            XyColor::Dark => "dark",
            XyColor::Green => "green",
            XyColor::Light => "light",
            XyColor::Red => "red",
        }
    }

    pub const fn rgb(self) -> u32 {
        match self {
            XyColor::Blue => 0x00_64_FF,
            XyColor::Dark => 0x28_28_28,
            XyColor::Green => 0x00_CC_44,
            XyColor::Light => 0xEE_EE_EE,
            XyColor::Red => 0xE6_20_20,
        }
    }

    pub fn gem_item_id(self) -> String {
        format!("{MOD_ID}:xychorium_gem_{}", self.slug())
    }
}

/// Sixteen Minecraft dye colors used by Aurey blocks, RGB glass, and lamps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DyeColor {
    Black,
    Blue,
    Brown,
    Cyan,
    Gray,
    Green,
    LightBlue,
    LightGray,
    Lime,
    Magenta,
    Orange,
    Pink,
    Purple,
    Red,
    White,
    Yellow,
}

impl DyeColor {
    pub const ALL: [DyeColor; 16] = [
        DyeColor::Black,
        DyeColor::Blue,
        DyeColor::Brown,
        DyeColor::Cyan,
        DyeColor::Gray,
        DyeColor::Green,
        DyeColor::LightBlue,
        DyeColor::LightGray,
        DyeColor::Lime,
        DyeColor::Magenta,
        DyeColor::Orange,
        DyeColor::Pink,
        DyeColor::Purple,
        DyeColor::Red,
        DyeColor::White,
        DyeColor::Yellow,
    ];

    pub const fn slug(self) -> &'static str {
        match self {
            DyeColor::Black => "black",
            DyeColor::Blue => "blue",
            DyeColor::Brown => "brown",
            DyeColor::Cyan => "cyan",
            DyeColor::Gray => "gray",
            DyeColor::Green => "green",
            DyeColor::LightBlue => "light_blue",
            DyeColor::LightGray => "light_gray",
            DyeColor::Lime => "lime",
            DyeColor::Magenta => "magenta",
            DyeColor::Orange => "orange",
            DyeColor::Pink => "pink",
            DyeColor::Purple => "purple",
            DyeColor::Red => "red",
            DyeColor::White => "white",
            DyeColor::Yellow => "yellow",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.slug() == slug)
    }

    pub const fn rgb(self) -> u32 {
        match self {
            DyeColor::Black => 0x1D_1D_21,
            DyeColor::Blue => 0x3C_44_AA,
            DyeColor::Brown => 0x83_54_32,
            DyeColor::Cyan => 0x16_9C_9C,
            DyeColor::Gray => 0x47_4F_52,
            DyeColor::Green => 0x5E_7C_16,
            DyeColor::LightBlue => 0x3A_B3_DA,
            DyeColor::LightGray => 0x9D_9D_97,
            DyeColor::Lime => 0x80_C7_1F,
            DyeColor::Magenta => 0xC7_4E_BD,
            DyeColor::Orange => 0xF9_80_1D,
            DyeColor::Pink => 0xF3_8B_AA,
            DyeColor::Purple => 0x89_32_B8,
            DyeColor::Red => 0xB0_2E_26,
            DyeColor::White => 0xF9_FF_FE,
            DyeColor::Yellow => 0xFE_D8_3D,
        }
    }

    pub fn dye_item_id(self) -> String {
        format!("minecraft:{}_dye", self.slug())
    }

    pub fn from_dye_item_id(item_id: &str) -> Option<Self> {
        let path = item_id.strip_prefix("minecraft:")?;
        let color = path.strip_suffix("_dye")?;
        Self::from_slug(color)
    }
}

/// Functional category of a XyCraft World block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockKind {
    AluminumBlock,
    AluminumOre,
    AluminumPillar,
    AureyBlock,
    Geyser,
    GlassViewer,
    ImmortalBlock,
    ImmortalGlass,
    KiviPillar,
    KiviStone,
    LampPole,
    PhantomGlass,
    PillarLamp,
    RgbGlass,
    RgbLamp,
    SidedLamp,
    Torch,
    WallTorch,
    XychoriumDecor,
    XychoriumOre,
    XychoriumStorage,
}

/// Pure property description for declaring a block in Horizon.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockSpec {
    /// Namespaced ID (`xycraft_world:<path>`).
    pub id: String,
    pub kind: BlockKind,
    /// Vanilla template block ID (`minecraft:<path>`).
    pub template: &'static str,
    pub hardness: f32,
    pub explosion_resistance: f32,
    pub light: u8,
    /// Real vanilla block ID used for sound events (never sound-group names).
    pub sounds: &'static str,
    pub requires_tool: bool,
    pub occludes: bool,
    pub redstone_conductor: Option<bool>,
    pub has_item: bool,
    pub wall_block: Option<String>,
    pub pick_item: Option<String>,
    pub xy_color: Option<XyColor>,
    pub dye_color: Option<DyeColor>,
    pub inverted: bool,
    pub glowing: bool,
}

impl BlockSpec {
    fn base(path: impl Into<String>, kind: BlockKind, template: &'static str) -> Self {
        Self {
            id: format!("{MOD_ID}:{}", path.into()),
            kind,
            template,
            hardness: 1.5,
            explosion_resistance: 6.0,
            light: 0,
            sounds: "minecraft:stone",
            requires_tool: true,
            occludes: true,
            redstone_conductor: None,
            has_item: true,
            wall_block: None,
            pick_item: None,
            xy_color: None,
            dye_color: None,
            inverted: false,
            glowing: false,
        }
    }
}

/// Pure property description for declaring a standalone item in Horizon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemSpec {
    pub id: String,
    pub template: &'static str,
    pub max_stack_size: u8,
}

/// Returns true for valid lowercase namespaced Horizon identifiers.
pub fn is_valid_id(id: &str) -> bool {
    let Some((ns, path)) = id.split_once(':') else {
        return false;
    };
    !ns.is_empty()
        && !path.is_empty()
        && !path.contains(':')
        && ns
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.'))
        && path.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b'/')
        })
}

/// Build the complete, exact catalog of all 332 XyCraft World blocks.
pub fn all_blocks() -> Vec<BlockSpec> {
    let mut out = Vec::with_capacity(EXPECTED_BLOCK_COUNT);

    // --- Aluminum blocks & ores (28 + raw_aluminum_block = 29) ---
    for path in ["aluminum_bricks", "aluminum_tiles"] {
        let mut b = BlockSpec::base(path, BlockKind::AluminumBlock, "minecraft:iron_block");
        b.hardness = 3.0;
        b.explosion_resistance = 6.0;
        b.sounds = "minecraft:iron_block";
        out.push(b);
    }
    let mut alum_store = BlockSpec::base("aluminum_storage", BlockKind::AluminumBlock, "minecraft:iron_block");
    alum_store.hardness = 5.0;
    alum_store.explosion_resistance = 6.0;
    alum_store.sounds = "minecraft:iron_block";
    out.push(alum_store);

    let mut raw_alum = BlockSpec::base("raw_aluminum_block", BlockKind::AluminumBlock, "minecraft:raw_iron_block");
    raw_alum.hardness = 5.0;
    raw_alum.explosion_resistance = 6.0;
    raw_alum.sounds = "minecraft:stone";
    out.push(raw_alum);

    for (path, template, hardness, sounds) in [
        ("aluminum_ore_stone", "minecraft:iron_ore", 3.0, "minecraft:stone"),
        ("aluminum_ore_deepslate", "minecraft:deepslate_iron_ore", 4.5, "minecraft:deepslate"),
        ("aluminum_ore_kivi", "minecraft:iron_ore", 3.5, "minecraft:stone"),
    ] {
        let mut b = BlockSpec::base(path, BlockKind::AluminumOre, template);
        b.hardness = hardness;
        b.explosion_resistance = 3.0;
        b.sounds = sounds;
        out.push(b);
    }

    for c in XyColor::ALL {
        for prefix in ["aluminum_bricks_cloud", "aluminum_tiles_cloud", "aluminum_trim"] {
            let mut b = BlockSpec::base(
                format!("{prefix}_{}", c.slug()),
                BlockKind::AluminumBlock,
                "minecraft:iron_block",
            );
            b.hardness = 3.0;
            b.explosion_resistance = 6.0;
            b.sounds = "minecraft:iron_block";
            b.xy_color = Some(c);
            out.push(b);
        }
        let mut p = BlockSpec::base(
            format!("aluminum_pillar_{}", c.slug()),
            BlockKind::AluminumPillar,
            "minecraft:quartz_pillar",
        );
        p.hardness = 3.0;
        p.explosion_resistance = 6.0;
        p.sounds = "minecraft:iron_block";
        p.xy_color = Some(c);
        out.push(p);
    }

    // --- Torches (2 standing + 2 wall = 4) ---
    for (base_name, wall_name) in [
        ("aluminum_torch", "aluminum_torch_wall"),
        ("copper_torch", "copper_torch_wall"),
    ] {
        let mut standing = BlockSpec::base(base_name, BlockKind::Torch, "minecraft:torch");
        standing.hardness = 0.0;
        standing.explosion_resistance = 0.0;
        standing.light = 15;
        standing.sounds = "minecraft:oak_planks";
        standing.requires_tool = false;
        standing.occludes = false;
        standing.wall_block = Some(format!("{MOD_ID}:{wall_name}"));
        out.push(standing);

        let mut wall = BlockSpec::base(wall_name, BlockKind::WallTorch, "minecraft:wall_torch");
        wall.hardness = 0.0;
        wall.explosion_resistance = 0.0;
        wall.light = 15;
        wall.sounds = "minecraft:oak_planks";
        wall.requires_tool = false;
        wall.occludes = false;
        wall.has_item = false;
        out.push(wall);
    }

    // --- Geyser (1) ---
    let mut geyser = BlockSpec::base("geyser", BlockKind::Geyser, "minecraft:obsidian");
    geyser.hardness = GEYSER_HARDNESS;
    geyser.explosion_resistance = GEYSER_RESISTANCE;
    geyser.sounds = "minecraft:stone";
    geyser.occludes = false;
    out.push(geyser);

    // --- Kivi stone & decor (25) ---
    for (path, hardness) in [
        ("kivi", 1.5),
        ("kivi_rajan", 1.5),
        ("smooth_kivi", 2.0),
        ("kivi_bricks", 1.5),
        ("kivi_tiles", 1.5),
    ] {
        let mut b = BlockSpec::base(path, BlockKind::KiviStone, "minecraft:stone");
        b.hardness = hardness;
        b.explosion_resistance = 6.0;
        b.sounds = "minecraft:stone";
        out.push(b);
    }
    for c in XyColor::ALL {
        for prefix in ["kivi_bricks_cloud", "kivi_tiles_cloud", "kivi_trim"] {
            let mut b = BlockSpec::base(
                format!("{prefix}_{}", c.slug()),
                BlockKind::KiviStone,
                "minecraft:stone",
            );
            b.hardness = 1.5;
            b.explosion_resistance = 6.0;
            b.sounds = "minecraft:stone";
            b.xy_color = Some(c);
            out.push(b);
        }
        let mut p = BlockSpec::base(
            format!("kivi_pillar_{}", c.slug()),
            BlockKind::KiviPillar,
            "minecraft:quartz_pillar",
        );
        p.hardness = 1.5;
        p.explosion_resistance = 6.0;
        p.sounds = "minecraft:stone";
        p.xy_color = Some(c);
        out.push(p);
    }

    // --- Immortal blocks (10) ---
    for c in XyColor::ALL {
        for (prefix, sounds) in [
            ("immortal_aluminum", "minecraft:iron_block"),
            ("immortal_stone", "minecraft:stone"),
        ] {
            let mut b = BlockSpec::base(
                format!("{prefix}_{}", c.slug()),
                BlockKind::ImmortalBlock,
                "minecraft:obsidian",
            );
            b.hardness = IMMORTAL_HARDNESS;
            b.explosion_resistance = IMMORTAL_RESISTANCE;
            b.sounds = sounds;
            b.xy_color = Some(c);
            out.push(b);
        }
    }

    // --- Xychorium storage, ores, inverted, matte (35) ---
    for c in XyColor::ALL {
        let mut st = BlockSpec::base(
            format!("xychorium_storage_{}", c.slug()),
            BlockKind::XychoriumStorage,
            "minecraft:amethyst_block",
        );
        st.hardness = 3.0;
        st.explosion_resistance = 6.0;
        st.sounds = "minecraft:amethyst_block";
        st.xy_color = Some(c);
        out.push(st);

        for (prefix, template, hardness, sounds) in [
            ("xychorium_ore_stone", "minecraft:iron_ore", 3.0, "minecraft:stone"),
            ("xychorium_ore_deepslate", "minecraft:deepslate_iron_ore", 4.5, "minecraft:deepslate"),
            ("xychorium_ore_kivi", "minecraft:iron_ore", 3.5, "minecraft:stone"),
        ] {
            let mut ore = BlockSpec::base(
                format!("{prefix}_{}", c.slug()),
                BlockKind::XychoriumOre,
                template,
            );
            ore.hardness = hardness;
            ore.explosion_resistance = 3.0;
            ore.sounds = sounds;
            ore.xy_color = Some(c);
            out.push(ore);
        }

        for prefix in [
            "inverted_bricks_cloud",
            "inverted_tiles_cloud",
            "matte_xychorium_bricks",
            "matte_xychorium_bricks_shiny",
            "matte_xychorium_layers_shiny",
        ] {
            let mut d = BlockSpec::base(
                format!("{prefix}_{}", c.slug()),
                BlockKind::XychoriumDecor,
                "minecraft:stone",
            );
            d.hardness = 1.5;
            d.explosion_resistance = 6.0;
            d.sounds = "minecraft:amethyst_block";
            d.xy_color = Some(c);
            out.push(d);
        }
    }

    // --- Aurey blocks (64: fx, fx_glowing, matte, matte_glowing × 16 dyes) ---
    // Mirrors AureyBlock: calls `.instabreak()` (hardness 0.0) and drops/picks matte pink.
    for dye in DyeColor::ALL {
        for (prefix, glowing) in [
            ("aurey_block_fx", false),
            ("aurey_block_fx_glowing", true),
            ("aurey_block_matte", false),
            ("aurey_block_matte_glowing", true),
        ] {
            let mut b = BlockSpec::base(
                format!("{prefix}_{}", dye.slug()),
                BlockKind::AureyBlock,
                "minecraft:amethyst_block",
            );
            b.hardness = 0.0;
            b.explosion_resistance = 0.0;
            b.light = if glowing { 15 } else { 0 };
            b.sounds = "minecraft:amethyst_block";
            b.requires_tool = false;
            b.pick_item = Some(if glowing {
                format!("{MOD_ID}:aurey_block_matte_glowing_pink")
            } else {
                format!("{MOD_ID}:aurey_block_matte_pink")
            });
            b.dye_color = Some(dye);
            b.glowing = glowing;
            out.push(b);
        }
    }

    // --- Glass viewers (11 special + 32 RGB = 43) ---
    for (path, template, hardness, resistance, light, kind) in [
        ("glass_viewer", "minecraft:glass", 0.3, 0.3, 0, BlockKind::GlassViewer),
        ("glass_viewer_silicon", "minecraft:glass", 0.3, 0.3, 0, BlockKind::GlassViewer),
        ("glass_viewer_dire", "minecraft:glass", 0.3, 0.3, 0, BlockKind::GlassViewer),
        ("glass_viewer_glowing", "minecraft:glass", 0.3, 0.3, 15, BlockKind::GlassViewer),
        ("glass_viewer_glowing_clear", "minecraft:glass", 0.3, 0.3, 15, BlockKind::GlassViewer),
        ("glass_viewer_dark", "minecraft:tinted_glass", 0.3, 0.3, 0, BlockKind::GlassViewer),
        ("glass_viewer_reinforced", "minecraft:glass", 5.0, 1200.0, 0, BlockKind::GlassViewer),
        ("glass_viewer_immortal", "minecraft:glass", IMMORTAL_HARDNESS, IMMORTAL_RESISTANCE, 0, BlockKind::ImmortalGlass),
        ("glass_viewer_phantom", "minecraft:glass", 0.3, 0.3, 0, BlockKind::PhantomGlass),
        ("glass_viewer_phantom_glowing", "minecraft:glass", 0.3, 0.3, 15, BlockKind::PhantomGlass),
        ("glass_viewer_phantom_dark", "minecraft:tinted_glass", 0.3, 0.3, 0, BlockKind::PhantomGlass),
    ] {
        let mut g = BlockSpec::base(path, kind, template);
        g.hardness = hardness;
        g.explosion_resistance = resistance;
        g.light = light;
        g.sounds = "minecraft:glass";
        g.requires_tool = false;
        g.occludes = false;
        g.glowing = light > 0;
        out.push(g);
    }

    for dye in DyeColor::ALL {
        for (prefix, glowing) in [
            ("glass_viewer_rgb", false),
            ("glass_viewer_rgb_glowing", true),
        ] {
            let mut g = BlockSpec::base(
                format!("{prefix}_{}", dye.slug()),
                BlockKind::RgbGlass,
                "minecraft:glass",
            );
            g.hardness = 0.3;
            g.explosion_resistance = 0.3;
            g.light = if glowing { 15 } else { 0 };
            g.sounds = "minecraft:glass";
            g.requires_tool = false;
            g.occludes = false;
            g.pick_item = Some(format!("{MOD_ID}:{prefix}_white"));
            g.dye_color = Some(dye);
            g.glowing = glowing;
            out.push(g);
        }
    }

    // --- Lamps (cube 16, flush 16, lantern 16, pillar 16, pole 17, rgb 16, rgb_inverted 16 = 113) ---
    // Mirrors SidedLightSourceBlock: `.noOcclusion().destroyTime(2.0f)` and white pick/loot drops.
    for dye in DyeColor::ALL {
        for prefix in ["lamp_cube", "lamp_flush", "lamp_lantern"] {
            let mut l = BlockSpec::base(
                format!("{prefix}_{}", dye.slug()),
                BlockKind::SidedLamp,
                "minecraft:lantern",
            );
            l.hardness = 2.0;
            l.explosion_resistance = 2.0;
            l.light = 15;
            l.sounds = "minecraft:lantern";
            l.occludes = false;
            l.pick_item = Some(format!("{MOD_ID}:{prefix}_white"));
            l.dye_color = Some(dye);
            l.glowing = true;
            out.push(l);
        }

        let mut pillar = BlockSpec::base(
            format!("lamp_pillar_{}", dye.slug()),
            BlockKind::PillarLamp,
            "minecraft:lantern",
        );
        pillar.hardness = 2.0;
        pillar.explosion_resistance = 2.0;
        pillar.light = 15;
        pillar.sounds = "minecraft:lantern";
        pillar.occludes = false;
        pillar.pick_item = Some(format!("{MOD_ID}:lamp_pillar_white"));
        pillar.dye_color = Some(dye);
        pillar.glowing = true;
        out.push(pillar);

        let mut pole = BlockSpec::base(
            format!("lamp_pole_{}", dye.slug()),
            BlockKind::LampPole,
            "minecraft:iron_bars",
        );
        pole.hardness = 3.5;
        pole.explosion_resistance = 3.5;
        pole.light = 0;
        pole.sounds = "minecraft:lantern";
        pole.occludes = false;
        pole.has_item = false;
        pole.pick_item = Some(format!("{MOD_ID}:lamp_pole"));
        pole.dye_color = Some(dye);
        out.push(pole);

        for (prefix, inverted) in [
            ("lamp_rgb_glowing", false),
            ("lamp_rgb_glowing_inverted", true),
        ] {
            let mut lamp = BlockSpec::base(
                format!("{prefix}_{}", dye.slug()),
                BlockKind::RgbLamp,
                "minecraft:glass",
            );
            lamp.hardness = 0.3;
            lamp.explosion_resistance = 0.3;
            lamp.light = if inverted { 15 } else { 0 };
            lamp.sounds = "minecraft:amethyst_block";
            lamp.requires_tool = false;
            lamp.redstone_conductor = Some(false);
            lamp.pick_item = Some(format!("{MOD_ID}:{prefix}_white"));
            lamp.dye_color = Some(dye);
            lamp.inverted = inverted;
            lamp.glowing = inverted;
            out.push(lamp);
        }
    }

    let mut base_pole = BlockSpec::base("lamp_pole", BlockKind::LampPole, "minecraft:iron_bars");
    base_pole.hardness = 3.5;
    base_pole.explosion_resistance = 3.5;
    base_pole.light = 0;
    base_pole.sounds = "minecraft:lantern";
    base_pole.occludes = false;
    out.push(base_pole);

    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Build the complete catalog of all 12 standalone (item-only) items.
pub fn all_items() -> Vec<ItemSpec> {
    let mut items = vec![
        ItemSpec { id: format!("{MOD_ID}:aluminum_ingot"), template: "minecraft:iron_ingot", max_stack_size: 64 },
        ItemSpec { id: format!("{MOD_ID}:aluminum_nugget"), template: "minecraft:iron_nugget", max_stack_size: 64 },
        ItemSpec { id: format!("{MOD_ID}:lamp_cube"), template: "minecraft:lantern", max_stack_size: 64 },
        ItemSpec { id: format!("{MOD_ID}:lamp_pillar"), template: "minecraft:lantern", max_stack_size: 64 },
        ItemSpec { id: format!("{MOD_ID}:raw_aluminum"), template: "minecraft:raw_iron", max_stack_size: 64 },
        ItemSpec { id: format!("{MOD_ID}:test_block"), template: "minecraft:stone", max_stack_size: 64 },
        ItemSpec { id: format!("{MOD_ID}:xychorium_gem"), template: "minecraft:amethyst_shard", max_stack_size: 64 },
    ];
    for c in XyColor::ALL {
        items.push(ItemSpec {
            id: c.gem_item_id(),
            template: "minecraft:amethyst_shard",
            max_stack_size: 64,
        });
    }
    items.sort_by(|a, b| a.id.cmp(&b.id));
    items
}

/// Compute RGB lamp light emission from neighbor redstone signal (`0..=15`) and inversion flag.
/// Matches `LampColoredBlock`: normal emits `signal`, inverted emits `15 - signal`.
pub fn lamp_light_value(signal: i32, inverted: bool) -> u8 {
    let clamped = signal.clamp(0, 15) as u8;
    if inverted {
        15 - clamped
    } else {
        clamped
    }
}

/// Brightness multiplier applied to RGB lamp tint (`Mth.clamp(light / 15.0, 0.2, 1.0)`).
pub fn lamp_tint_multiplier(light_value: u8) -> f32 {
    let raw = (light_value.min(15) as f32) / 15.0;
    raw.clamp(LAMP_MIN_TINT_FACTOR, 1.0)
}

/// Multiply an `0xRRGGBB` color by a scalar factor in `[0.0, 1.0]`.
pub fn multiply_rgb(rgb: u32, factor: f32) -> u32 {
    let f = factor.clamp(0.0, 1.0);
    let r = ((((rgb >> 16) & 0xFF) as f32) * f).round() as u32;
    let g = ((((rgb >> 8) & 0xFF) as f32) * f).round() as u32;
    let b = (((rgb & 0xFF) as f32) * f).round() as u32;
    (r.min(255) << 16) | (g.min(255) << 8) | b.min(255)
}

/// Convert HSB (`h` wrapped to `[0, 1)`, `s`/`b` clamped to `[0, 1]`) to `0xRRGGBB`.
pub fn hsb_to_rgb(hue: f32, saturation: f32, brightness: f32) -> u32 {
    let h = hue.rem_euclid(1.0) * 6.0;
    let s = saturation.clamp(0.0, 1.0);
    let v = brightness.clamp(0.0, 1.0);
    let i = h.floor() as u32 % 6;
    let f = h - h.floor();
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match i {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    (((r * 255.0).round() as u32) << 16)
        | (((g * 255.0).round() as u32) << 8)
        | ((b * 255.0).round() as u32)
}

/// Parse an RGB lamp block ID into `(DyeColor, inverted)`.
pub fn rgb_lamp_info(block_id: &str) -> Option<(DyeColor, bool)> {
    let path = block_id.strip_prefix(&format!("{MOD_ID}:"))?;
    if let Some(slug) = path.strip_prefix("lamp_rgb_glowing_inverted_") {
        return DyeColor::from_slug(slug).map(|d| (d, true));
    }
    if let Some(slug) = path.strip_prefix("lamp_rgb_glowing_") {
        return DyeColor::from_slug(slug).map(|d| (d, false));
    }
    None
}

/// Format an RGB lamp block ID from `(DyeColor, inverted)`.
pub fn rgb_lamp_id(dye: DyeColor, inverted: bool) -> String {
    if inverted {
        format!("{MOD_ID}:lamp_rgb_glowing_inverted_{}", dye.slug())
    } else {
        format!("{MOD_ID}:lamp_rgb_glowing_{}", dye.slug())
    }
}

/// Parse an RGB glass viewer block ID into `(DyeColor, glowing)`.
pub fn rgb_glass_info(block_id: &str) -> Option<(DyeColor, bool)> {
    let path = block_id.strip_prefix(&format!("{MOD_ID}:"))?;
    if let Some(slug) = path.strip_prefix("glass_viewer_rgb_glowing_") {
        return DyeColor::from_slug(slug).map(|d| (d, true));
    }
    if let Some(slug) = path.strip_prefix("glass_viewer_rgb_") {
        return DyeColor::from_slug(slug).map(|d| (d, false));
    }
    None
}

/// Format an RGB glass viewer block ID from `(DyeColor, glowing)`.
pub fn rgb_glass_id(dye: DyeColor, glowing: bool) -> String {
    if glowing {
        format!("{MOD_ID}:glass_viewer_rgb_glowing_{}", dye.slug())
    } else {
        format!("{MOD_ID}:glass_viewer_rgb_{}", dye.slug())
    }
}

/// Parse an Aurey block ID into `(DyeColor, is_fx, glowing)`.
pub fn aurey_block_info(block_id: &str) -> Option<(DyeColor, bool, bool)> {
    let path = block_id.strip_prefix(&format!("{MOD_ID}:"))?;
    if let Some(slug) = path.strip_prefix("aurey_block_fx_glowing_") {
        return DyeColor::from_slug(slug).map(|d| (d, true, true));
    }
    if let Some(slug) = path.strip_prefix("aurey_block_fx_") {
        return DyeColor::from_slug(slug).map(|d| (d, true, false));
    }
    if let Some(slug) = path.strip_prefix("aurey_block_matte_glowing_") {
        return DyeColor::from_slug(slug).map(|d| (d, false, true));
    }
    if let Some(slug) = path.strip_prefix("aurey_block_matte_") {
        return DyeColor::from_slug(slug).map(|d| (d, false, false));
    }
    None
}

/// Format an Aurey block ID from `(DyeColor, is_fx, glowing)`.
pub fn aurey_block_id(dye: DyeColor, is_fx: bool, glowing: bool) -> String {
    match (is_fx, glowing) {
        (true, true) => format!("{MOD_ID}:aurey_block_fx_glowing_{}", dye.slug()),
        (true, false) => format!("{MOD_ID}:aurey_block_fx_{}", dye.slug()),
        (false, true) => format!("{MOD_ID}:aurey_block_matte_glowing_{}", dye.slug()),
        (false, false) => format!("{MOD_ID}:aurey_block_matte_{}", dye.slug()),
    }
}

/// Returns true for blocks immune to explosions and non-player entity destruction.
pub fn is_immortal_block(block_id: &str) -> bool {
    let Some(path) = block_id.strip_prefix(&format!("{MOD_ID}:")) else {
        return false;
    };
    path == "glass_viewer_immortal"
        || path.starts_with("immortal_aluminum_")
        || path.starts_with("immortal_stone_")
}

/// Returns true if an entity type ID represents a player (allowed to break Immortal blocks).
pub fn is_player_entity_type(entity_type_id: &str) -> bool {
    entity_type_id == "minecraft:player"
}

/// Returns true for Xychorium ore blocks (`OreColoredBlock`).
pub fn is_xychorium_ore(block_id: &str) -> bool {
    let Some(path) = block_id.strip_prefix(&format!("{MOD_ID}:")) else {
        return false;
    };
    path.starts_with("xychorium_ore_")
}

/// Sample XP drop for `OreColoredBlock` (`UniformInt.of(1, 5)`) from a unit float in `[0.0, 1.0)`.
pub fn xychorium_ore_xp(roll_unit: f32) -> i32 {
    let span = (XYCHORIUM_ORE_XP_MAX - XYCHORIUM_ORE_XP_MIN + 1) as f32;
    let clamped = roll_unit.clamp(0.0, 0.999_999);
    XYCHORIUM_ORE_XP_MIN + (clamped * span).floor() as i32
}

/// Deterministic position-seeded XP roll for Xychorium ores (avoids relying on host RNG APIs).
pub fn deterministic_ore_xp(pos: [i32; 3]) -> i32 {
    let mut h: u64 = 0x9E37_79B9_7F4A_7C15;
    for c in pos {
        h ^= (c as u32) as u64;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 30;
    }
    let span = (XYCHORIUM_ORE_XP_MAX - XYCHORIUM_ORE_XP_MIN + 1) as u64;
    XYCHORIUM_ORE_XP_MIN + (h % span) as i32
}

/// Returns true for the Geyser block.
pub fn is_geyser(block_id: &str) -> bool {
    block_id == format!("{MOD_ID}:geyser")
}

/// Axis-aligned integer cuboid matching `CuboidDescriptor` used by `AtmosphereVolumeCache`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CuboidDescriptor {
    pub min: [i32; 3],
    pub max: [i32; 3],
}

impl CuboidDescriptor {
    /// Construct a normalized cuboid (swapping reversed min/max corners automatically).
    pub fn new(a: [i32; 3], b: [i32; 3]) -> Self {
        Self {
            min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
            max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
        }
    }

    pub fn contains(&self, pos: [i32; 3]) -> bool {
        (0..3).all(|i| pos[i] >= self.min[i] && pos[i] <= self.max[i])
    }

    pub fn block_volume(&self) -> u64 {
        let dx = (i64::from(self.max[0]) - i64::from(self.min[0]) + 1).max(0) as u64;
        let dy = (i64::from(self.max[1]) - i64::from(self.min[1]) + 1).max(0) as u64;
        let dz = (i64::from(self.max[2]) - i64::from(self.min[2]) + 1).max(0) as u64;
        dx.saturating_mul(dy).saturating_mul(dz)
    }
}

/// An active atmosphere volume anchored at `origin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtmosphereVolume {
    pub origin: [i32; 3],
    pub bounds: CuboidDescriptor,
}

/// Per-dimension spatial cache mirroring `Atmosphere` / `AtmosphereVolumeCache`.
#[derive(Clone, Debug, Default)]
pub struct AtmosphereVolumeCache {
    by_dim: BTreeMap<String, BTreeMap<[i32; 3], AtmosphereVolume>>,
}

impl AtmosphereVolumeCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace an atmosphere volume keyed by `(dimension, origin)`.
    pub fn add(&mut self, dimension: impl Into<String>, origin: [i32; 3], bounds: CuboidDescriptor) {
        self.by_dim
            .entry(dimension.into())
            .or_default()
            .insert(origin, AtmosphereVolume { origin, bounds });
    }

    /// Remove the volume anchored at `(dimension, origin)`.
    pub fn remove(&mut self, dimension: &str, origin: [i32; 3]) -> Option<AtmosphereVolume> {
        let map = self.by_dim.get_mut(dimension)?;
        let removed = map.remove(&origin);
        if map.is_empty() {
            self.by_dim.remove(dimension);
        }
        removed
    }

    /// Return all active volumes in `dimension` whose cuboid contains `pos`.
    pub fn find(&self, dimension: &str, pos: [i32; 3]) -> Vec<AtmosphereVolume> {
        let Some(map) = self.by_dim.get(dimension) else {
            return Vec::new();
        };
        map.values()
            .filter(|v| v.bounds.contains(pos))
            .copied()
            .collect()
    }

    /// Total number of registered volumes across all dimensions.
    pub fn total_volumes(&self) -> usize {
        self.by_dim.values().map(BTreeMap::len).sum()
    }

    /// Clear all volumes belonging to `dimension`.
    pub fn clear_dimension(&mut self, dimension: &str) {
        self.by_dim.remove(dimension);
    }
}

/// Overworld ore generation specification matching `data/xycraft_world/worldgen/` and biome modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OreFeatureSpec {
    pub name: &'static str,
    pub step: &'static str,
    pub vein_size: u32,
    pub count: Option<u32>,
    pub rarity_chance: Option<u32>,
    pub is_trapezoid: bool,
    pub is_absolute_y: bool,
    pub min_y: i32,
    pub max_y: i32,
}

/// Exact 7 ore features from `xycraft_world-0.7.53.jar`.
pub const ORE_FEATURES: [OreFeatureSpec; 7] = [
    OreFeatureSpec {
        name: "ore_kivi",
        step: "raw_generation",
        vein_size: 64,
        count: None,
        rarity_chance: Some(2),
        is_trapezoid: false,
        is_absolute_y: true,
        min_y: 0,
        max_y: 60,
    },
    OreFeatureSpec {
        name: "ore_aluminum",
        step: "underground_ores",
        vein_size: 28,
        count: None,
        rarity_chance: Some(2),
        is_trapezoid: false,
        is_absolute_y: false,
        min_y: 30,
        max_y: 120,
    },
    OreFeatureSpec {
        name: "ore_xy_blue",
        step: "underground_ores",
        vein_size: 8,
        count: Some(2),
        rarity_chance: None,
        is_trapezoid: true,
        is_absolute_y: false,
        min_y: 40,
        max_y: 120,
    },
    OreFeatureSpec {
        name: "ore_xy_dark",
        step: "underground_ores",
        vein_size: 8,
        count: Some(2),
        rarity_chance: None,
        is_trapezoid: true,
        is_absolute_y: false,
        min_y: 40,
        max_y: 120,
    },
    OreFeatureSpec {
        name: "ore_xy_green",
        step: "underground_ores",
        vein_size: 8,
        count: Some(2),
        rarity_chance: None,
        is_trapezoid: true,
        is_absolute_y: false,
        min_y: 40,
        max_y: 120,
    },
    OreFeatureSpec {
        name: "ore_xy_light",
        step: "underground_ores",
        vein_size: 8,
        count: Some(2),
        rarity_chance: None,
        is_trapezoid: true,
        is_absolute_y: false,
        min_y: 40,
        max_y: 120,
    },
    OreFeatureSpec {
        name: "ore_xy_red",
        step: "underground_ores",
        vein_size: 8,
        count: Some(2),
        rarity_chance: None,
        is_trapezoid: true,
        is_absolute_y: false,
        min_y: 40,
        max_y: 120,
    },
];

/// Summary text returned by `/xycraft_world info`.
pub fn info_summary(volume_count: usize) -> String {
    let blocks = all_blocks();
    let items = all_items();
    let lamps = blocks
        .iter()
        .filter(|b| {
            matches!(
                b.kind,
                BlockKind::RgbLamp | BlockKind::SidedLamp | BlockKind::PillarLamp | BlockKind::LampPole
            )
        })
        .count();
    let glass = blocks
        .iter()
        .filter(|b| {
            matches!(
                b.kind,
                BlockKind::GlassViewer | BlockKind::ImmortalGlass | BlockKind::PhantomGlass | BlockKind::RgbGlass
            )
        })
        .count();
    let immortal = blocks.iter().filter(|b| is_immortal_block(&b.id)).count();
    format!(
        "XyCraft World: {} blocks, {} standalone items, {} ore features, {} lamp blocks, {} glass viewers, {} immortal blocks, {} atmosphere volumes (CLEAN_ROOM_ORIGINAL)",
        blocks.len(),
        items.len(),
        ORE_FEATURES.len(),
        lamps,
        glass,
        immortal,
        volume_count
    )
}

/// Summary text returned by `/xycraft_world catalog <category>`.
pub fn catalog_summary(category: &str) -> Result<String, String> {
    let blocks = all_blocks();
    let matches: Vec<&str> = match category {
        "ores" => blocks
            .iter()
            .filter(|b| matches!(b.kind, BlockKind::AluminumOre | BlockKind::XychoriumOre))
            .map(|b| b.id.as_str())
            .collect(),
        "lamps" => blocks
            .iter()
            .filter(|b| {
                matches!(
                    b.kind,
                    BlockKind::RgbLamp | BlockKind::SidedLamp | BlockKind::PillarLamp | BlockKind::LampPole
                )
            })
            .map(|b| b.id.as_str())
            .collect(),
        "glass" => blocks
            .iter()
            .filter(|b| {
                matches!(
                    b.kind,
                    BlockKind::GlassViewer | BlockKind::ImmortalGlass | BlockKind::PhantomGlass | BlockKind::RgbGlass
                )
            })
            .map(|b| b.id.as_str())
            .collect(),
        "kivi" => blocks
            .iter()
            .filter(|b| matches!(b.kind, BlockKind::KiviStone | BlockKind::KiviPillar))
            .map(|b| b.id.as_str())
            .collect(),
        "aluminum" => blocks
            .iter()
            .filter(|b| matches!(b.kind, BlockKind::AluminumBlock | BlockKind::AluminumPillar))
            .map(|b| b.id.as_str())
            .collect(),
        "xychorium" => blocks
            .iter()
            .filter(|b| matches!(b.kind, BlockKind::XychoriumStorage | BlockKind::XychoriumDecor))
            .map(|b| b.id.as_str())
            .collect(),
        "aurey" => blocks
            .iter()
            .filter(|b| b.kind == BlockKind::AureyBlock)
            .map(|b| b.id.as_str())
            .collect(),
        "immortal" => blocks
            .iter()
            .filter(|b| is_immortal_block(&b.id))
            .map(|b| b.id.as_str())
            .collect(),
        "torches" => blocks
            .iter()
            .filter(|b| matches!(b.kind, BlockKind::Torch | BlockKind::WallTorch))
            .map(|b| b.id.as_str())
            .collect(),
        other => {
            return Err(format!(
                "Unknown category '{other}'. Valid: ores, lamps, glass, kivi, aluminum, xychorium, aurey, immortal, torches"
            ))
        }
    };
    let sample = matches.iter().take(4).copied().collect::<Vec<_>>().join(", ");
    Ok(format!("xycraft_world/{category}: {} blocks (e.g. {sample})", matches.len()))
}
