//! Pure domain rules for Silent Gear Metalworks (`sgearmetalworks`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic`.
//! Data and mechanics match Silent Gear Metalworks 1.21.1-1.5.0 (ATM10 Aeronautics).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "sgearmetalworks";

/// Port version string reported by commands and diagnostics.
pub const MOD_VERSION: &str = "0.1.0-alpha.1";

/// Fluid amount (mB) for a single metal nugget.
pub const METAL_NUGGET_MB: i32 = 10;
/// Fluid amount (mB) for a single metal ingot.
pub const METAL_INGOT_MB: i32 = 90;
/// Fluid amount (mB) for a full 9-ingot metal storage block.
pub const METAL_BLOCK_MB: i32 = 810;

/// Fluid amount (mB) for a single gem.
pub const GEM_UNIT_MB: i32 = 100;
/// Fluid amount (mB) for a full 9-gem storage block.
pub const GEM_BLOCK_MB: i32 = 900;

/// Molten steel required to pour a reusable Silent Gear cast over a template part.
pub const CAST_CREATION_STEEL_MB: i32 = 360;
/// Molten gold required to pour a Golden Nether Banana over a Nether Banana.
pub const GOLDEN_BANANA_GOLD_MB: i32 = 720;
/// Molten uru metal required to cast an Uru Metal Bee spawn egg.
pub const URU_BEE_EGG_MB: i32 = 810;

/// Default minimum melting temperature (°C) for Silent Gear metals and Silent Gems.
pub const STANDARD_MIN_MELT_TEMP: i32 = 1000;
/// Minimum melting temperature (°C) for Uru Metal.
pub const URU_MIN_MELT_TEMP: i32 = 3000;
/// Maximum melting temperature (°C) for Uru Metal.
pub const URU_MAX_MELT_TEMP: i32 = 30_000;

/// World fluid simulation properties matching `SGearMetalworksRegistrator.makeMoltenProperties`.
pub const MOLTEN_TICK_DELAY: i32 = 30;
pub const MOLTEN_DROP_OFF: i32 = 2;
pub const MOLTEN_SLOPE_FIND_DISTANCE: i32 = 4;
pub const MOLTEN_LIGHT_LEVEL: u8 = 15;

/// Sting Resist trait scaling per level (`data/silentgear/silentgear_traits/sting_resist.json`).
pub const STING_RESIST_MAX_LEVEL: u8 = 4;
pub const STING_RESIST_SCALE_PER_LEVEL: f32 = 0.25;

/// Clean-room tooltip warning shown on Silent Gear blueprint items.
pub const BLUEPRINT_TOOLTIP_TEXT: &str =
    "All metal and gem tool parts require casting in a foundry from Productive Metalworks";

/// Classification of a molten fluid's unit ratios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidKind {
    /// Metals use 10 mB nugget / 90 mB ingot / 810 mB block.
    Metal,
    /// Gems use 100 mB gem / 900 mB block.
    Gem,
}

impl FluidKind {
    /// Fluid volume (mB) required for one material unit (ingot or gem).
    pub const fn unit_mb(self) -> i32 {
        match self {
            Self::Metal => METAL_INGOT_MB,
            Self::Gem => GEM_UNIT_MB,
        }
    }

    /// Fluid volume (mB) required for one storage block (9 ingots or 9 gems).
    pub const fn block_mb(self) -> i32 {
        match self {
            Self::Metal => METAL_BLOCK_MB,
            Self::Gem => GEM_BLOCK_MB,
        }
    }

    /// Fluid volume (mB) for a nugget, if applicable.
    pub const fn nugget_mb(self) -> Option<i32> {
        match self {
            Self::Metal => Some(METAL_NUGGET_MB),
            Self::Gem => None,
        }
    }

    /// Short lowercase label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Metal => "metal",
            Self::Gem => "gem",
        }
    }
}

/// Definition of a molten fluid registered by Silent Gear Metalworks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoltenFluidDef {
    /// Registry path without namespace (e.g., `"molten_uru_metal"`).
    pub path: &'static str,
    /// Display name (e.g., `"Molten Uru Metal"`).
    pub name: &'static str,
    /// Exact ARGB color (`0xAARRGGBB`).
    pub color: u32,
    /// Metal or Gem unit ratios.
    pub kind: FluidKind,
    /// Minimum melting temperature (°C).
    pub min_temp: i32,
    /// Maximum melting temperature (°C), or `0` for unbounded.
    pub max_temp: i32,
    /// Whether this fluid belongs to the `infusing` material category (cannot use generic casts).
    pub infusing_only: bool,
    /// Whether this fluid originated from Silent Gems integration.
    pub from_silent_gems: bool,
}

impl MoltenFluidDef {
    /// Full namespaced fluid id (`sgearmetalworks:molten_<name>`).
    pub fn full_id(&self) -> String {
        format!("{MOD_ID}:{}", self.path)
    }

    /// Full namespaced bucket item id (`sgearmetalworks:molten_<name>_bucket`).
    pub fn bucket_id(&self) -> String {
        format!("{MOD_ID}:{}_bucket", self.path)
    }

    /// Common fluid tag id (`c:molten_<name>`).
    pub fn fluid_tag(&self) -> String {
        format!("c:{}", self.path)
    }

    /// Whether `temp` falls within this fluid's valid melting temperature range.
    pub const fn meets_melting_temp(&self, temp: i32) -> bool {
        temp >= self.min_temp && (self.max_temp == 0 || temp <= self.max_temp)
    }

    /// Volume (mB) required for `count` material units.
    pub const fn amount_for_units(&self, count: i32) -> i32 {
        if count <= 0 {
            0
        } else {
            self.kind.unit_mb() * count
        }
    }
}

/// All 28 molten fluids registered by Silent Gear Metalworks (7 core metals + 21 Silent Gems).
pub const MOLTEN_FLUIDS: &[MoltenFluidDef] = &[
    // 7 core metals (exact ARGB values from SGearMetalworksRegistrator bytecode)
    MoltenFluidDef {
        path: "molten_crimson_iron",
        name: "Molten Crimson Iron",
        color: 0xFFF0_466E,
        kind: FluidKind::Metal,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: false,
    },
    MoltenFluidDef {
        path: "molten_crimson_steel",
        name: "Molten Crimson Steel",
        color: 0xFFD9_143B,
        kind: FluidKind::Metal,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: false,
    },
    MoltenFluidDef {
        path: "molten_blaze_gold",
        name: "Molten Blaze Gold",
        color: 0xFFD9_4708,
        kind: FluidKind::Metal,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: false,
    },
    MoltenFluidDef {
        path: "molten_azure_silver",
        name: "Molten Azure Silver",
        color: 0xFFCF_A0F3,
        kind: FluidKind::Metal,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: false,
    },
    MoltenFluidDef {
        path: "molten_azure_electrum",
        name: "Molten Azure Electrum",
        color: 0xFF0C_21DD,
        kind: FluidKind::Metal,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: false,
    },
    MoltenFluidDef {
        path: "molten_tyrian_steel",
        name: "Molten Tyrian Steel",
        color: 0xFFAE_107E,
        kind: FluidKind::Metal,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: false,
    },
    MoltenFluidDef {
        path: "molten_uru_metal",
        name: "Molten Uru Metal",
        color: 0xFF0B_2037,
        kind: FluidKind::Metal,
        min_temp: URU_MIN_MELT_TEMP,
        max_temp: URU_MAX_MELT_TEMP,
        infusing_only: true,
        from_silent_gems: false,
    },
    // 21 Silent Gems molten fluids (exact ARGB colors from silentgems materials)
    MoltenFluidDef {
        path: "molten_alexandrite",
        name: "Molten Alexandrite",
        color: 0xFFAB_37E5,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_ammolite",
        name: "Molten Ammolite",
        color: 0xFFDB_2BFF,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_aquamarine",
        name: "Molten Aquamarine",
        color: 0xFF6E_E9F4,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_black_diamond",
        name: "Molten Black Diamond",
        color: 0xFF5F_524C,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_carnelian",
        name: "Molten Carnelian",
        color: 0xFFE0_4D1D,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_citrine",
        name: "Molten Citrine",
        color: 0xFFC7_8B03,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_garnet",
        name: "Molten Garnet",
        color: 0xFF97_0000,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_heliodor",
        name: "Molten Heliodor",
        color: 0xFFE6_C51D,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_iolite",
        name: "Molten Iolite",
        color: 0xFF75_43F5,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_kyanite",
        name: "Molten Kyanite",
        color: 0xFF41_C4F3,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_moldavite",
        name: "Molten Moldavite",
        color: 0xFFA6_D923,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_opal",
        name: "Molten Opal",
        color: 0xFFDD_FFE4,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_pearl",
        name: "Molten Pearl",
        color: 0xFFD3_CBBF,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_peridot",
        name: "Molten Peridot",
        color: 0xFF29_DB18,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_rose_quartz",
        name: "Molten Rose Quartz",
        color: 0xFFFF_4EAB,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_ruby",
        name: "Molten Ruby",
        color: 0xFFE6_1D1D,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_sapphire",
        name: "Molten Sapphire",
        color: 0xFF1D_60E5,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_tanzanite",
        name: "Molten Tanzanite",
        color: 0xFF3D_00B9,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_topaz",
        name: "Molten Topaz",
        color: 0xFFE6_711D,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_turquoise",
        name: "Molten Turquoise",
        color: 0xFF3D_F4BD,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
    MoltenFluidDef {
        path: "molten_white_diamond",
        name: "Molten White Diamond",
        color: 0xFFD5_C1D2,
        kind: FluidKind::Gem,
        min_temp: STANDARD_MIN_MELT_TEMP,
        max_temp: 0,
        infusing_only: false,
        from_silent_gems: true,
    },
];

/// Definition of a Silent Gear casting recipe (34 mod casts + `minecraft:heavy_core` mace core).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastDef {
    /// Full namespaced cast item id (e.g., `"sgearmetalworks:pickaxe_cast"` or `"minecraft:heavy_core"`).
    pub cast_id: &'static str,
    /// Display name for the cast item.
    pub name: &'static str,
    /// Resulting Silent Gear compound part item id (e.g., `"silentgear:pickaxe_head"`).
    pub result_part: &'static str,
    /// Number of material units (ingots or gems) poured into the cast.
    pub material_count: i32,
    /// Required Silent Gear gear type (e.g., `"silentgear:tool"`, `"silentgear:helmet"`).
    pub gear_type: &'static str,
    /// Required Silent Gear part type (`"silentgear:main"`, `"silentgear:rod"`, `"silentgear:tip"`).
    pub part_type: &'static str,
    /// Whether pouring the part consumes the cast (`true` for `minecraft:heavy_core`).
    pub consume_cast: bool,
    /// Whether this cast belongs to `sgearmetalworks:casts` (all 34 mod casts).
    pub is_mod_cast: bool,
    /// Whether Uru Metal has a special Tyrian Steel component casting recipe for this part.
    pub has_uru_override: bool,
}

impl CastDef {
    /// Fluid volume (mB) required for a given fluid kind.
    pub const fn fluid_required_mb(&self, kind: FluidKind) -> i32 {
        kind.unit_mb() * self.material_count
    }

    /// Registry path when `is_mod_cast` is true.
    pub fn cast_path(&self) -> &str {
        self.cast_id.split_once(':').map_or(self.cast_id, |(_, p)| p)
    }
}

/// All 35 `sgearmetalworks:sg_gear_casting` definitions (34 reusable casts + consumable heavy core).
pub const GEAR_CASTS: &[CastDef] = &[
    CastDef {
        cast_id: "sgearmetalworks:sword_cast",
        name: "Sword Cast",
        result_part: "silentgear:sword_blade",
        material_count: 2,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:katana_cast",
        name: "Katana Cast",
        result_part: "silentgear:katana_blade",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:machete_cast",
        name: "Machete Cast",
        result_part: "silentgear:machete_blade",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:spear_cast",
        name: "Spear Cast",
        result_part: "silentgear:spear_tip",
        material_count: 1,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:trident_cast",
        name: "Trident Cast",
        result_part: "silentgear:trident_prongs",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:knife_cast",
        name: "Knife Cast",
        result_part: "silentgear:knife_blade",
        material_count: 1,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:dagger_cast",
        name: "Dagger Cast",
        result_part: "silentgear:dagger_blade",
        material_count: 1,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:pickaxe_cast",
        name: "Pickaxe Cast",
        result_part: "silentgear:pickaxe_head",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:shovel_cast",
        name: "Shovel Cast",
        result_part: "silentgear:shovel_head",
        material_count: 1,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:axe_cast",
        name: "Axe Cast",
        result_part: "silentgear:axe_head",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:paxel_cast",
        name: "Paxel Cast",
        result_part: "silentgear:paxel_head",
        material_count: 5,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:hammer_cast",
        name: "Hammer Cast",
        result_part: "silentgear:hammer_head",
        material_count: 6,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:excavator_cast",
        name: "Excavator Cast",
        result_part: "silentgear:excavator_head",
        material_count: 5,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:hoe_cast",
        name: "Hoe Cast",
        result_part: "silentgear:hoe_head",
        material_count: 2,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:mattock_cast",
        name: "Mattock Cast",
        result_part: "silentgear:mattock_head",
        material_count: 4,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:prospector_hammer_cast",
        name: "Prospector Hammer Cast",
        result_part: "silentgear:prospector_hammer_head",
        material_count: 2,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:saw_cast",
        name: "Saw Cast",
        result_part: "silentgear:saw_blade",
        material_count: 5,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:sickle_cast",
        name: "Sickle Cast",
        result_part: "silentgear:sickle_blade",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:shears_cast",
        name: "Shears Cast",
        result_part: "silentgear:shear_blades",
        material_count: 2,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:fishing_rod_cast",
        name: "Fishing Rod Cast",
        result_part: "silentgear:fishing_reel_and_hook",
        material_count: 2,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:bow_cast",
        name: "Bow Cast",
        result_part: "silentgear:bow_limbs",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:crossbow_cast",
        name: "Crossbow Cast",
        result_part: "silentgear:crossbow_limbs",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:slingshot_cast",
        name: "Slingshot Cast",
        result_part: "silentgear:slingshot_limbs",
        material_count: 2,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:arrow_cast",
        name: "Arrow Cast",
        result_part: "silentgear:arrow_heads",
        material_count: 1,
        gear_type: "silentgear:projectile",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:ring_cast",
        name: "Ring Cast",
        result_part: "silentgear:ring_shank",
        material_count: 2,
        gear_type: "silentgear:curio",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:bracelet_cast",
        name: "Bracelet Cast",
        result_part: "silentgear:bracelet_band",
        material_count: 3,
        gear_type: "silentgear:curio",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:necklace_cast",
        name: "Necklace Cast",
        result_part: "silentgear:necklace_chain",
        material_count: 3,
        gear_type: "silentgear:curio",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:helmet_cast",
        name: "Helmet Cast",
        result_part: "silentgear:helmet_plates",
        material_count: 5,
        gear_type: "silentgear:helmet",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:chestplate_cast",
        name: "Chestplate Cast",
        result_part: "silentgear:chestplate_plates",
        material_count: 8,
        gear_type: "silentgear:chestplate",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:leggings_cast",
        name: "Leggings Cast",
        result_part: "silentgear:legging_plates",
        material_count: 7,
        gear_type: "silentgear:leggings",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:boots_cast",
        name: "Boots Cast",
        result_part: "silentgear:boot_plates",
        material_count: 4,
        gear_type: "silentgear:boots",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:shield_cast",
        name: "Shield Cast",
        result_part: "silentgear:shield_plate",
        material_count: 2,
        gear_type: "silentgear:armor",
        part_type: "silentgear:main",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: true,
    },
    CastDef {
        cast_id: "sgearmetalworks:tool_rod_cast",
        name: "Tool Rod Cast",
        result_part: "silentgear:rod",
        material_count: 2,
        gear_type: "silentgear:tool",
        part_type: "silentgear:rod",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: false,
    },
    CastDef {
        cast_id: "sgearmetalworks:tip_cast",
        name: "Tip Cast",
        result_part: "silentgear:tip",
        material_count: 2,
        gear_type: "silentgear:tool",
        part_type: "silentgear:tip",
        consume_cast: false,
        is_mod_cast: true,
        has_uru_override: false,
    },
    // Non-mod cast handled by ModEventHandler.getCastingRecipe
    CastDef {
        cast_id: "minecraft:heavy_core",
        name: "Heavy Core",
        result_part: "silentgear:mace_core",
        material_count: 3,
        gear_type: "silentgear:tool",
        part_type: "silentgear:main",
        consume_cast: true,
        is_mod_cast: false,
        has_uru_override: true,
    },
];

/// A fluid ingredient entry in an alloying recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FluidIngredient {
    /// Fluid tag (`c:...`) or direct fluid id (`allthemodium:...`).
    pub id: &'static str,
    /// Required volume in mB.
    pub amount_mb: i32,
}

/// Definition of a `productivemetalworks:fluid_alloying` recipe shipped by `sgearmetalworks`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlloyRecipeDef {
    /// Unique recipe identifier (`molten_blaze_gold`, `molten_uru_metal_atm`, etc.).
    pub id: &'static str,
    /// Output fluid id.
    pub result_fluid: &'static str,
    /// Output fluid volume (mB).
    pub result_mb: i32,
    /// Alloying speed multiplier.
    pub speed: i32,
    /// Required input fluids.
    pub inputs: &'static [FluidIngredient],
    /// Whether this recipe requires the `allthemodium` mod to be loaded (`Some(true)`),
    /// absent (`Some(false)`), or has no mod gate (`None`).
    pub requires_allthemodium: Option<bool>,
}

/// All 6 fluid alloying recipes from `data/productivemetalworks/recipe/alloying/`.
pub const ALLOY_RECIPES: &[AlloyRecipeDef] = &[
    AlloyRecipeDef {
        id: "molten_blaze_gold",
        result_fluid: "sgearmetalworks:molten_blaze_gold",
        result_mb: 90,
        speed: 1,
        inputs: &[
            FluidIngredient { id: "c:molten_gold", amount_mb: 90 },
            FluidIngredient { id: "c:molten_blaze", amount_mb: 200 },
        ],
        requires_allthemodium: None,
    },
    AlloyRecipeDef {
        id: "molten_azure_electrum",
        result_fluid: "sgearmetalworks:molten_azure_electrum",
        result_mb: 90,
        speed: 1,
        inputs: &[
            FluidIngredient { id: "c:molten_azure_silver", amount_mb: 360 },
            FluidIngredient { id: "c:molten_gold", amount_mb: 180 },
            FluidIngredient { id: "c:molten_ender", amount_mb: 100 },
        ],
        requires_allthemodium: None,
    },
    AlloyRecipeDef {
        id: "molten_crimson_steel",
        result_fluid: "sgearmetalworks:molten_crimson_steel",
        result_mb: 270,
        speed: 1,
        inputs: &[
            FluidIngredient { id: "c:molten_crimson_iron", amount_mb: 810 },
            FluidIngredient { id: "c:molten_blaze", amount_mb: 200 },
            FluidIngredient { id: "c:molten_magma_cream", amount_mb: 100 },
        ],
        requires_allthemodium: None,
    },
    AlloyRecipeDef {
        id: "molten_tyrian_steel",
        result_fluid: "sgearmetalworks:molten_tyrian_steel",
        result_mb: 360,
        speed: 1,
        inputs: &[
            FluidIngredient { id: "c:molten_crimson_steel", amount_mb: 90 },
            FluidIngredient { id: "c:molten_azure_electrum", amount_mb: 90 },
            FluidIngredient { id: "c:molten_shulker_shell", amount_mb: 100 },
            FluidIngredient { id: "c:molten_ancient_debris", amount_mb: 100 },
        ],
        requires_allthemodium: None,
    },
    AlloyRecipeDef {
        id: "molten_uru_metal_atm",
        result_fluid: "sgearmetalworks:molten_uru_metal",
        result_mb: 90,
        speed: 1,
        inputs: &[
            FluidIngredient { id: "c:molten_heavy_core", amount_mb: 180 },
            FluidIngredient { id: "c:meat", amount_mb: 180 },
            FluidIngredient { id: "c:molten_tyrian_steel", amount_mb: 90 },
            FluidIngredient { id: "allthemodium:molten_allthemodium", amount_mb: 90 },
            FluidIngredient { id: "allthemodium:molten_vibranium", amount_mb: 90 },
            FluidIngredient { id: "allthemodium:molten_unobtainium", amount_mb: 90 },
        ],
        requires_allthemodium: Some(true),
    },
    AlloyRecipeDef {
        id: "molten_uru_metal",
        result_fluid: "sgearmetalworks:molten_uru_metal",
        result_mb: 90,
        speed: 1,
        inputs: &[
            FluidIngredient { id: "c:molten_heavy_core", amount_mb: 180 },
            FluidIngredient { id: "c:meat", amount_mb: 180 },
            FluidIngredient { id: "c:molten_azure_electrum", amount_mb: 90 },
            FluidIngredient { id: "c:molten_tyrian_steel", amount_mb: 90 },
            FluidIngredient { id: "c:molten_shulker_shell", amount_mb: 100 },
            FluidIngredient { id: "c:molten_ancient_debris", amount_mb: 100 },
        ],
        requires_allthemodium: Some(false),
    },
];

/// All 35 blueprint items in `c:blueprint_override` that receive the foundry warning tooltip.
pub const BLUEPRINT_OVERRIDES: &[&str] = &[
    "silentgear:rod_blueprint",
    "silentgear:pickaxe_blueprint",
    "silentgear:axe_blueprint",
    "silentgear:shovel_blueprint",
    "silentgear:sword_blueprint",
    "silentgear:sickle_blueprint",
    "silentgear:saw_blueprint",
    "silentgear:knife_blueprint",
    "silentgear:katana_blueprint",
    "silentgear:hoe_blueprint",
    "silentgear:bow_blueprint",
    "silentgear:crossbow_blueprint",
    "silentgear:shield_blueprint",
    "silentgear:helmet_blueprint",
    "silentgear:chestplate_blueprint",
    "silentgear:leggings_blueprint",
    "silentgear:boots_blueprint",
    "silentgear:bracelet_blueprint",
    "silentgear:necklace_blueprint",
    "silentgear:ring_blueprint",
    "silentgear:shears_blueprint",
    "silentgear:tip_blueprint",
    "silentgear:arrow_blueprint",
    "silentgear:machete_blueprint",
    "silentgear:trident_blueprint",
    "silentgear:spear_blueprint",
    "silentgear:dagger_blueprint",
    "silentgear:fishing_rod_blueprint",
    "silentgear:mattock_blueprint",
    "silentgear:slingshot_blueprint",
    "silentgear:mace_blueprint",
    "silentgear:hammer_blueprint",
    "silentgear:paxel_blueprint",
    "silentgear:excavator_blueprint",
    "silentgear:prospector_hammer_blueprint",
];

/// Custom material categories matching `CastingMaterialCategories.java`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastingMaterialCategory {
    /// Material requires foundry casting (`casting` category).
    Casting,
    /// Material requires infusing onto a Tyrian Steel cast (`casting` + `infusing`, e.g., Uru Metal).
    Infusing,
    /// Material uses crude hand-crafting (`crude`, e.g., Bone).
    Crude,
    /// Standard craftable material (not overridden by `sgearmetalworks`, e.g., Flint, Wood).
    Standard,
}

impl CastingMaterialCategory {
    /// Lowercase name matching `CastingMaterialCategories::getName`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Casting => "casting",
            Self::Infusing => "infusing",
            Self::Crude => "crude",
            Self::Standard => "standard",
        }
    }
}

/// All 62 Silent Gear material category overrides shipped in `sgearmetalworks`.
pub const MATERIAL_CATEGORIES: &[(&str, CastingMaterialCategory)] = &[
    // sgearmetalworks (2)
    ("sgearmetalworks:meat", CastingMaterialCategory::Casting),
    ("sgearmetalworks:uru_metal", CastingMaterialCategory::Infusing),
    // silentgear metals & alloys (29)
    ("silentgear:aluminum", CastingMaterialCategory::Casting),
    ("silentgear:azure_electrum", CastingMaterialCategory::Casting),
    ("silentgear:azure_silver", CastingMaterialCategory::Casting),
    ("silentgear:blaze_gold", CastingMaterialCategory::Casting),
    ("silentgear:brass", CastingMaterialCategory::Casting),
    ("silentgear:bronze", CastingMaterialCategory::Casting),
    ("silentgear:copper", CastingMaterialCategory::Casting),
    ("silentgear:crimson_iron", CastingMaterialCategory::Casting),
    ("silentgear:crimson_steel", CastingMaterialCategory::Casting),
    ("silentgear:electrum", CastingMaterialCategory::Casting),
    ("silentgear:enderium", CastingMaterialCategory::Casting),
    ("silentgear:gold", CastingMaterialCategory::Casting),
    ("silentgear:invar", CastingMaterialCategory::Casting),
    ("silentgear:iron", CastingMaterialCategory::Casting),
    ("silentgear:lead", CastingMaterialCategory::Casting),
    ("silentgear:lumium", CastingMaterialCategory::Casting),
    ("silentgear:netherite", CastingMaterialCategory::Casting),
    ("silentgear:nickel", CastingMaterialCategory::Casting),
    ("silentgear:osmium", CastingMaterialCategory::Casting),
    ("silentgear:platinum", CastingMaterialCategory::Casting),
    ("silentgear:redstone", CastingMaterialCategory::Casting),
    ("silentgear:refined_glowstone", CastingMaterialCategory::Casting),
    ("silentgear:refined_obsidian", CastingMaterialCategory::Casting),
    ("silentgear:signalum", CastingMaterialCategory::Casting),
    ("silentgear:silver", CastingMaterialCategory::Casting),
    ("silentgear:steel", CastingMaterialCategory::Casting),
    ("silentgear:tin", CastingMaterialCategory::Casting),
    ("silentgear:tyrian_steel", CastingMaterialCategory::Casting),
    ("silentgear:uranium", CastingMaterialCategory::Casting),
    ("silentgear:zinc", CastingMaterialCategory::Casting),
    // silentgear gems / dusts / rock / organic (10)
    ("silentgear:amethyst", CastingMaterialCategory::Casting),
    ("silentgear:diamond", CastingMaterialCategory::Casting),
    ("silentgear:emerald", CastingMaterialCategory::Casting),
    ("silentgear:glowstone", CastingMaterialCategory::Casting),
    ("silentgear:lapis_lazuli", CastingMaterialCategory::Casting),
    ("silentgear:obsidian", CastingMaterialCategory::Casting),
    ("silentgear:quartz", CastingMaterialCategory::Casting),
    ("silentgear:bone", CastingMaterialCategory::Crude),
    ("silentgear:flint", CastingMaterialCategory::Standard),
    // silentgems (21)
    ("silentgems:alexandrite", CastingMaterialCategory::Casting),
    ("silentgems:ammolite", CastingMaterialCategory::Casting),
    ("silentgems:aquamarine", CastingMaterialCategory::Casting),
    ("silentgems:black_diamond", CastingMaterialCategory::Casting),
    ("silentgems:carnelian", CastingMaterialCategory::Casting),
    ("silentgems:citrine", CastingMaterialCategory::Casting),
    ("silentgems:garnet", CastingMaterialCategory::Casting),
    ("silentgems:heliodor", CastingMaterialCategory::Casting),
    ("silentgems:iolite", CastingMaterialCategory::Casting),
    ("silentgems:kyanite", CastingMaterialCategory::Casting),
    ("silentgems:moldavite", CastingMaterialCategory::Casting),
    ("silentgems:opal", CastingMaterialCategory::Casting),
    ("silentgems:pearl", CastingMaterialCategory::Casting),
    ("silentgems:peridot", CastingMaterialCategory::Casting),
    ("silentgems:rose_quartz", CastingMaterialCategory::Casting),
    ("silentgems:ruby", CastingMaterialCategory::Casting),
    ("silentgems:sapphire", CastingMaterialCategory::Casting),
    ("silentgems:tanzanite", CastingMaterialCategory::Casting),
    ("silentgems:topaz", CastingMaterialCategory::Casting),
    ("silentgems:turquoise", CastingMaterialCategory::Casting),
    ("silentgems:white_diamond", CastingMaterialCategory::Casting),
];

/// Outcome of matching a foundry casting attempt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CastingOutcome {
    /// Resulting item id.
    pub result_item: &'static str,
    /// Exact fluid volume consumed (mB).
    pub fluid_consumed_mb: i32,
    /// Number of material units stamped onto the part (0 for non-compound recipes).
    pub material_count: i32,
    /// Whether the cast item itself is consumed.
    pub consume_cast: bool,
}

/// Errors produced when a casting attempt cannot match any recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CastingError {
    /// Casting recipes require a casting table (not a casting basin).
    NotCastingTable,
    /// Cast item is not recognized.
    UnknownCast,
    /// Fluid is not a registered molten metal or gem.
    UnknownFluid,
    /// Fluid belongs to the `infusing` category (Uru Metal) and requires a Tyrian Steel part cast.
    RequiresInfusingCast,
    /// Supplied fluid amount is below the required volume.
    InsufficientFluid { required_mb: i32, provided_mb: i32 },
}

/// Validate a Horizon-style namespaced or simple identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Normalize an identifier by prepending `default_ns:` when no namespace is given.
pub fn normalize_id(raw: &str, default_ns: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.contains(':') {
        trimmed.to_owned()
    } else {
        format!("{default_ns}:{trimmed}")
    }
}

/// Look up a molten fluid by full id (`sgearmetalworks:molten_uru_metal`), path (`molten_uru_metal`),
/// or short name (`uru_metal`).
pub fn find_fluid(query: &str) -> Option<&'static MoltenFluidDef> {
    let q = query.trim();
    let path = q.split_once(':').map_or(q, |(ns, p)| {
        if ns == MOD_ID || ns == "c" { p } else { "" }
    });
    if path.is_empty() {
        return None;
    }
    let with_prefix = if path.starts_with("molten_") {
        path.to_owned()
    } else {
        format!("molten_{path}")
    };
    MOLTEN_FLUIDS
        .iter()
        .find(|f| f.path == path || f.path == with_prefix)
}

/// Look up a molten fluid by its bucket item id (`sgearmetalworks:molten_*_bucket`).
pub fn find_fluid_by_bucket(item_id: &str) -> Option<&'static MoltenFluidDef> {
    let path = item_id.strip_prefix("sgearmetalworks:")?.strip_suffix("_bucket")?;
    MOLTEN_FLUIDS.iter().find(|f| f.path == path)
}

/// Look up a gear cast by full id (`sgearmetalworks:pickaxe_cast`, `minecraft:heavy_core`)
/// or short path (`pickaxe_cast`).
pub fn find_cast(query: &str) -> Option<&'static CastDef> {
    let q = query.trim();
    if q == "minecraft:heavy_core" || q == "heavy_core" {
        return GEAR_CASTS.iter().find(|c| c.cast_id == "minecraft:heavy_core");
    }
    let normalized = normalize_id(q, MOD_ID);
    GEAR_CASTS
        .iter()
        .find(|c| c.cast_id == normalized || c.cast_path() == q)
}

/// Look up a cast by the Silent Gear part it produces (`silentgear:pickaxe_head`).
pub fn find_cast_for_part(part_id: &str) -> Option<&'static CastDef> {
    let normalized = normalize_id(part_id, "silentgear");
    GEAR_CASTS.iter().find(|c| c.result_part == normalized)
}

/// Look up an alloying recipe by id (`molten_tyrian_steel`, `molten_uru_metal_atm`)
/// or result fluid id (`sgearmetalworks:molten_tyrian_steel`).
pub fn find_alloy(query: &str) -> Option<&'static AlloyRecipeDef> {
    let q = query.trim();
    let short = q.split_once(':').map_or(q, |(_, p)| p);
    ALLOY_RECIPES
        .iter()
        .find(|a| a.id == short || a.result_fluid == q || a.result_fluid == format!("{MOD_ID}:{short}"))
}

/// Look up the `CastingMaterialCategory` for a material id (`silentgear:iron`, `sgearmetalworks:uru_metal`, etc.).
pub fn material_category(material_id: &str) -> CastingMaterialCategory {
    let normalized = if material_id.contains(':') {
        material_id.trim().to_owned()
    } else if matches!(material_id.trim(), "uru_metal" | "meat") {
        format!("{MOD_ID}:{}", material_id.trim())
    } else {
        format!("silentgear:{}", material_id.trim())
    };
    MATERIAL_CATEGORIES
        .iter()
        .find(|(id, _)| *id == normalized)
        .map_or(CastingMaterialCategory::Standard, |(_, cat)| *cat)
}

/// Whether `item_id` is in `c:blueprint_override` and displays the foundry warning tooltip.
pub fn is_blueprint_override(item_id: &str) -> bool {
    BLUEPRINT_OVERRIDES.contains(&item_id)
}

/// Cache key format matching `cy.jdkdigital.sgearmetalworks.util.RecipeHelper`.
pub fn recipe_cache_key(cast_id: &str, fluid_id: &str) -> String {
    format!("{cast_id}|{fluid_id}")
}

/// Match a standard `sgearmetalworks:sg_gear_casting` recipe on a casting table.
/// Mirrors `ModEventHandler.getCastingRecipe` + `SilentGearCastingRecipe.matches`.
pub fn match_casting_recipe(
    cast_id: &str,
    fluid_id: &str,
    fluid_amount_mb: i32,
    is_casting_table: bool,
) -> Result<CastingOutcome, CastingError> {
    let cast = find_cast(cast_id).ok_or(CastingError::UnknownCast)?;
    // `ModEventHandler`: either (is_table && #sgearmetalworks:casts) OR minecraft:heavy_core.
    if cast.is_mod_cast && !is_casting_table {
        return Err(CastingError::NotCastingTable);
    }
    let fluid = find_fluid(fluid_id).ok_or(CastingError::UnknownFluid)?;
    if fluid.infusing_only {
        return Err(CastingError::RequiresInfusingCast);
    }
    let required_mb = cast.fluid_required_mb(fluid.kind);
    if fluid_amount_mb < required_mb {
        return Err(CastingError::InsufficientFluid {
            required_mb,
            provided_mb: fluid_amount_mb,
        });
    }
    Ok(CastingOutcome {
        result_item: cast.result_part,
        fluid_consumed_mb: required_mb,
        material_count: cast.material_count,
        consume_cast: cast.consume_cast,
    })
}

/// Match an Uru Metal special casting recipe (requires a Tyrian Steel component part as cast).
pub fn match_uru_casting(part_id: &str, cast_material_id: &str, fluid_amount_mb: i32) -> Result<CastingOutcome, CastingError> {
    let cast = find_cast_for_part(part_id).ok_or(CastingError::UnknownCast)?;
    if !cast.has_uru_override || cast_material_id != "silentgear:tyrian_steel" {
        return Err(CastingError::RequiresInfusingCast);
    }
    let required_mb = cast.material_count * METAL_INGOT_MB;
    if fluid_amount_mb < required_mb {
        return Err(CastingError::InsufficientFluid {
            required_mb,
            provided_mb: fluid_amount_mb,
        });
    }
    Ok(CastingOutcome {
        result_item: cast.result_part,
        fluid_consumed_mb: required_mb,
        material_count: cast.material_count,
        consume_cast: true,
    })
}

/// Match creating a reusable cast by pouring 360 mB molten steel over a Silent Gear part.
pub fn match_cast_creation(part_id: &str, fluid_tag_or_id: &str, fluid_amount_mb: i32) -> Result<CastingOutcome, CastingError> {
    let cast = find_cast_for_part(part_id).ok_or(CastingError::UnknownCast)?;
    if !cast.is_mod_cast {
        return Err(CastingError::UnknownCast);
    }
    let is_steel = matches!(
        fluid_tag_or_id,
        "c:molten_steel" | "productivemetalworks:molten_steel" | "molten_steel"
    );
    if !is_steel {
        return Err(CastingError::UnknownFluid);
    }
    if fluid_amount_mb < CAST_CREATION_STEEL_MB {
        return Err(CastingError::InsufficientFluid {
            required_mb: CAST_CREATION_STEEL_MB,
            provided_mb: fluid_amount_mb,
        });
    }
    Ok(CastingOutcome {
        result_item: cast.cast_id,
        fluid_consumed_mb: CAST_CREATION_STEEL_MB,
        material_count: 0,
        consume_cast: true,
    })
}

/// Match crafting a Golden Nether Banana by pouring 720 mB molten gold over a Nether Banana.
pub fn match_golden_nether_banana(cast_id: &str, fluid_tag_or_id: &str, fluid_amount_mb: i32) -> Result<CastingOutcome, CastingError> {
    if cast_id != "silentgear:nether_banana" {
        return Err(CastingError::UnknownCast);
    }
    let is_gold = matches!(
        fluid_tag_or_id,
        "c:molten_gold" | "productivemetalworks:molten_gold" | "molten_gold"
    );
    if !is_gold {
        return Err(CastingError::UnknownFluid);
    }
    if fluid_amount_mb < GOLDEN_BANANA_GOLD_MB {
        return Err(CastingError::InsufficientFluid {
            required_mb: GOLDEN_BANANA_GOLD_MB,
            provided_mb: fluid_amount_mb,
        });
    }
    Ok(CastingOutcome {
        result_item: "silentgear:golden_nether_banana",
        fluid_consumed_mb: GOLDEN_BANANA_GOLD_MB,
        material_count: 0,
        consume_cast: true,
    })
}

/// Compute remaining damage after applying `silentgear:sting_resist` trait negation.
/// Matches `data/silentgear/silentgear_traits/sting_resist.json`:
/// `negated_damage_scale = 0.25`, `max_level = 4`, tag = `sgearmetalworks:uru_metal_negate_damage` (`minecraft:sting`).
pub fn apply_sting_resist(damage_type: &str, amount: f32, level: u8) -> f32 {
    if amount <= 0.0 || level == 0 {
        return amount;
    }
    if !is_uru_negated_damage(damage_type) {
        return amount;
    }
    let clamped = level.min(STING_RESIST_MAX_LEVEL);
    let reduction = (f32::from(clamped) * STING_RESIST_SCALE_PER_LEVEL).clamp(0.0, 1.0);
    (amount * (1.0 - reduction)).max(0.0)
}

/// Whether `damage_type` is in `sgearmetalworks:uru_metal_negate_damage`.
pub fn is_uru_negated_damage(damage_type: &str) -> bool {
    matches!(damage_type, "minecraft:sting" | "sting")
}

/// Whether `damage_type` is fire-based damage negated by the `fireproof` effect of `sting_resist`.
pub fn is_fire_damage(damage_type: &str) -> bool {
    matches!(
        damage_type,
        "minecraft:in_fire"
            | "minecraft:on_fire"
            | "minecraft:lava"
            | "minecraft:hot_floor"
            | "minecraft:campfire"
            | "minecraft:fireball"
            | "minecraft:unattributed_fireball"
            | "in_fire"
            | "on_fire"
            | "lava"
            | "hot_floor"
            | "campfire"
            | "fireball"
            | "unattributed_fireball"
    )
}

/// Match an active fluid alloying recipe against available `(fluid_or_tag, amount_mb)` entries.
pub fn match_alloy_inputs(
    available: &[(&str, i32)],
    allthemodium_loaded: bool,
) -> Option<&'static AlloyRecipeDef> {
    active_alloy_recipes(allthemodium_loaded).into_iter().find(|recipe| {
        recipe.inputs.iter().all(|req| {
            let short = req.id.split_once(':').map_or(req.id, |(_, p)| p);
            let total: i32 = available
                .iter()
                .filter(|(id, _)| {
                    *id == req.id || id.split_once(':').map_or(*id, |(_, p)| p) == short
                })
                .map(|(_, amt)| *amt)
                .sum();
            total >= req.amount_mb
        })
    })
}

/// Compute damage remaining when a piece of fireproof / sting-resist gear is worn.
pub fn evaluate_uru_defense(damage_type: &str, amount: f32, sting_resist_level: u8, fireproof: bool) -> f32 {
    if fireproof && is_fire_damage(damage_type) {
        return 0.0;
    }
    apply_sting_resist(damage_type, amount, sting_resist_level)
}

/// Check if an alloy recipe is active for the given `allthemodium_loaded` state.
pub fn active_alloy_recipes(allthemodium_loaded: bool) -> Vec<&'static AlloyRecipeDef> {
    ALLOY_RECIPES
        .iter()
        .filter(|a| match a.requires_allthemodium {
            None => true,
            Some(need) => need == allthemodium_loaded,
        })
        .collect()
}

/// Format an ARGB color as `#AARRGGBB`.
pub fn format_argb(color: u32) -> String {
    format!("#{:08X}", color)
}
