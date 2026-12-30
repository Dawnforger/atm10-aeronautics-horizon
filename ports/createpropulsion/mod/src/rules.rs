//! Pure domain rules and deterministic physics/state simulation for
//! Create Propulsion: Simulated (`createpropulsion`).
//!
//! Zero Horizon types — unit-tested standalone in `tests/logic`.
//! Every constant matches `createpropulsion-1.1.5.jar` (`PropulsionConfig`,
//! `CoralGeneratorBlockEntity`, `SolidBurnerBlockEntity`, `LiquidBurnerBlockEntity`,
//! `StirlingEngineBlockEntity`, `RedstoneTransmissionBlockEntity`,
//! `AdvancedTiltAdapterBlockEntity`, and `data/createpropulsion/*_fuels/`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "createpropulsion";

/// Thrust units per kilonewton (`PropulsionConfig.THRUST_UNITS_PER_KN`).
pub const THRUST_UNITS_PER_KN: f64 = 1000.0;

// ---------------------------------------------------------------------------
// Catalog of blocks & standalone items
// ---------------------------------------------------------------------------

/// All 30 registered blocks from `PropulsionBlocks`.
pub const BLOCKS: &[&str] = &[
    "thruster",
    "creative_thruster",
    "ion_thruster",
    "vector_thruster",
    "liquid_vector_thruster",
    "solid_fuel_thruster",
    "creative_vector_thruster",
    "redstone_converter",
    "redstone_transmission",
    "solid_burner",
    "liquid_burner",
    "stirling_engine",
    "tilt_adapter",
    "advanced_tilt_adapter",
    "wing",
    "tempered_wing",
    "copycat_wing",
    "copycat_wing_8",
    "copycat_wing_12",
    "platinum_ore",
    "deepslate_platinum_ore",
    "platinum_block",
    "raw_platinum_block",
    "platinum_casing",
    "platinum_fluid_tank",
    "platinum_fluid_vessel",
    "coral_generator",
    "cable",
    "cable_hub",
    "cable_relay",
];

/// All 14 standalone non-block items (`PropulsionItems`, `ModItems`, `CableSpoolItem`).
pub const ITEMS: &[&str] = &[
    "pine_resin",
    "turpentine_bucket",
    "coral_bucket",
    "oxidizer_bucket",
    "platinum_ingot",
    "platinum_nugget",
    "platinum_sheet",
    "raw_platinum",
    "cable_spool",
    "assembler_stick",
    "auto_glue",
    "contraption_remover",
    "glued_contraption_cloner",
    "glued_contraption_mover",
];

/// Blocks that expose fluid tanks.
pub const FLUID_BLOCKS: &[&str] = &[
    "thruster",
    "liquid_vector_thruster",
    "liquid_burner",
    "coral_generator",
    "platinum_fluid_tank",
    "platinum_fluid_vessel",
];

/// Blocks that expose FE energy buffers.
pub const ENERGY_BLOCKS: &[&str] = &[
    "ion_thruster",
    "vector_thruster",
    "coral_generator",
    "cable",
    "cable_hub",
    "cable_relay",
];

/// Thruster block IDs.
pub const THRUSTER_BLOCKS: &[&str] = &[
    "thruster",
    "creative_thruster",
    "ion_thruster",
    "vector_thruster",
    "liquid_vector_thruster",
    "solid_fuel_thruster",
    "creative_vector_thruster",
];

/// Validate a Horizon resource identifier or path.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

// ---------------------------------------------------------------------------
// Configuration defaults (from PropulsionConfig.java)
// ---------------------------------------------------------------------------

/// Mirror of `PropulsionConfig` common & client defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct PropulsionConfig {
    pub base_thrust: f64,
    pub obstruction_scan_length: i32,
    pub obstruction_ignore_other_sublevels: bool,
    pub fuel_tank_capacity_mb: i32,
    pub fuel_mb_per_tick_at_full_throttle: f64,
    pub damage_entities: bool,
    pub client_particles_per_tick: i32,
    pub ion_energy_capacity_fe: i32,
    pub ion_fe_per_tick_at_full_throttle: f64,
    pub ion_base_thrust: f64,
    pub ion_multiblock_2x_thrust_mult: f64,
    pub ion_multiblock_3x_thrust_mult: f64,
    pub creative_base_thrust: f64,
    pub creative_max_thrust: f64,
    pub creative_2x_max_thrust: f64,
    pub creative_3x_max_thrust: f64,
    pub vector_base_thrust: f64,
    pub liquid_vector_base_thrust: f64,
    pub liquid_vector_tank_capacity_mb: i32,
    pub liquid_vector_mb_per_tick_full: f64,
    pub solid_base_thrust: f64,
    pub solid_nozzle_offset: f64,
    pub solid_particle_count_mult: f64,
    pub solid_particle_velocity_mult: f64,
    pub multiblock_2x_thrust_mult: f64,
    pub multiblock_3x_thrust_mult: f64,
    pub multiblock_2x_fuel_efficiency: f64,
    pub multiblock_3x_fuel_efficiency: f64,
    pub multiblock_2x_oxidizer_efficiency: f64,
    pub multiblock_3x_oxidizer_efficiency: f64,
    pub creative_vector_base_thrust: f64,
    pub creative_vector_max_thrust: f64,
    pub nozzle_offset_from_center: f64,
    pub use_atmospheric_pressure: bool,
    pub atmospheric_pressure_amount: f64,
    pub thrust_units_per_kn: f64,
    pub stirling_generated_su: f64,
    pub stirling_revolution_period: f64,
    pub stirling_crank_radius: f64,
    pub stirling_conrod_length: f64,
    pub tilt_adapter_angle_range: f64,
    pub advanced_tilt_adapter_max_angle: i32,
    pub solid_burner_fuel_consumption_mult: f64,
    pub cable_energy_transfer: i32,
}

impl Default for PropulsionConfig {
    fn default() -> Self {
        Self {
            base_thrust: 533.333333333,
            obstruction_scan_length: 10,
            obstruction_ignore_other_sublevels: true,
            fuel_tank_capacity_mb: 1000,
            fuel_mb_per_tick_at_full_throttle: 1.0,
            damage_entities: true,
            client_particles_per_tick: 4,
            ion_energy_capacity_fe: 4000,
            ion_fe_per_tick_at_full_throttle: 40.0,
            ion_base_thrust: 800.0,
            ion_multiblock_2x_thrust_mult: 1.3,
            ion_multiblock_3x_thrust_mult: 1.4,
            creative_base_thrust: 666.666666667,
            creative_max_thrust: 10_000.0,
            creative_2x_max_thrust: 100_000.0,
            creative_3x_max_thrust: 5_000_000.0,
            vector_base_thrust: 733.333333333,
            liquid_vector_base_thrust: 733.333333333,
            liquid_vector_tank_capacity_mb: 1000,
            liquid_vector_mb_per_tick_full: 1.0,
            solid_base_thrust: 200.0,
            solid_nozzle_offset: 0.75,
            solid_particle_count_mult: 0.35,
            solid_particle_velocity_mult: 0.4,
            multiblock_2x_thrust_mult: 1.25,
            multiblock_3x_thrust_mult: 1.5,
            multiblock_2x_fuel_efficiency: 0.6,
            multiblock_3x_fuel_efficiency: 0.4,
            multiblock_2x_oxidizer_efficiency: 0.85,
            multiblock_3x_oxidizer_efficiency: 0.75,
            creative_vector_base_thrust: 666.666666667,
            creative_vector_max_thrust: 6666.666666667,
            nozzle_offset_from_center: 0.45,
            use_atmospheric_pressure: false,
            atmospheric_pressure_amount: 1.0,
            thrust_units_per_kn: THRUST_UNITS_PER_KN,
            stirling_generated_su: 16.0,
            stirling_revolution_period: 0.2,
            stirling_crank_radius: 0.125,
            stirling_conrod_length: 0.5,
            tilt_adapter_angle_range: 45.0,
            advanced_tilt_adapter_max_angle: 90,
            solid_burner_fuel_consumption_mult: 1.0,
            cable_energy_transfer: 1000,
        }
    }
}

/// Convert raw Sable thrust units to kilonewtons.
pub fn thrust_to_kn(units: f64, thrust_units_per_kn: f64) -> f64 {
    if thrust_units_per_kn <= 0.0 {
        return 0.0;
    }
    units / thrust_units_per_kn
}

// ---------------------------------------------------------------------------
// Fuel registries (exact values from data/createpropulsion/*_fuels/*.json)
// ---------------------------------------------------------------------------

/// A liquid thruster fuel definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiquidFuelDef {
    pub fluid_id: &'static str,
    pub thrust_multiplier: f64,
    pub consumption_multiplier: f64,
    pub required_mod: Option<&'static str>,
}

/// All 24 liquid thruster fuel definitions from `data/createpropulsion/thruster_fuels/`.
pub const LIQUID_FUELS: &[LiquidFuelDef] = &[
    LiquidFuelDef {
        fluid_id: "createpropulsion:turpentine",
        thrust_multiplier: 1.0,
        consumption_multiplier: 1.0,
        required_mod: None,
    },
    LiquidFuelDef {
        fluid_id: "createdieselgenerators:biodiesel",
        thrust_multiplier: 1.0,
        consumption_multiplier: 0.95,
        required_mod: Some("createdieselgenerators"),
    },
    LiquidFuelDef {
        fluid_id: "createdieselgenerators:diesel",
        thrust_multiplier: 1.1,
        consumption_multiplier: 0.85,
        required_mod: Some("createdieselgenerators"),
    },
    LiquidFuelDef {
        fluid_id: "createdieselgenerators:ethanol",
        thrust_multiplier: 0.95,
        consumption_multiplier: 1.0,
        required_mod: Some("createdieselgenerators"),
    },
    LiquidFuelDef {
        fluid_id: "createdieselgenerators:gasoline",
        thrust_multiplier: 1.2,
        consumption_multiplier: 0.9,
        required_mod: Some("createdieselgenerators"),
    },
    LiquidFuelDef {
        fluid_id: "createdieselgenerators:plant_oil",
        thrust_multiplier: 0.9,
        consumption_multiplier: 1.1,
        required_mod: Some("createdieselgenerators"),
    },
    LiquidFuelDef {
        fluid_id: "immersiveengineering:biodiesel",
        thrust_multiplier: 1.0,
        consumption_multiplier: 0.95,
        required_mod: Some("immersiveengineering"),
    },
    LiquidFuelDef {
        fluid_id: "immersiveengineering:ethanol",
        thrust_multiplier: 0.95,
        consumption_multiplier: 1.0,
        required_mod: Some("immersiveengineering"),
    },
    LiquidFuelDef {
        fluid_id: "immersiveengineering:plant_oil",
        thrust_multiplier: 0.9,
        consumption_multiplier: 1.1,
        required_mod: Some("immersiveengineering"),
    },
    LiquidFuelDef {
        fluid_id: "immersivepetroleum:diesel",
        thrust_multiplier: 1.1,
        consumption_multiplier: 0.85,
        required_mod: Some("immersivepetroleum"),
    },
    LiquidFuelDef {
        fluid_id: "immersivepetroleum:diesel_sulfur",
        thrust_multiplier: 1.1,
        consumption_multiplier: 0.85,
        required_mod: Some("immersivepetroleum"),
    },
    LiquidFuelDef {
        fluid_id: "immersivepetroleum:gasoline",
        thrust_multiplier: 1.2,
        consumption_multiplier: 0.9,
        required_mod: Some("immersivepetroleum"),
    },
    LiquidFuelDef {
        fluid_id: "mekanism:hydrogen",
        thrust_multiplier: 1.2,
        consumption_multiplier: 1.0,
        required_mod: Some("mekanism"),
    },
    LiquidFuelDef {
        fluid_id: "mekanismgenerators:bioethanol",
        thrust_multiplier: 1.15,
        consumption_multiplier: 0.9,
        required_mod: Some("mekanismgenerators"),
    },
    LiquidFuelDef {
        fluid_id: "northstar:biofuel",
        thrust_multiplier: 1.0,
        consumption_multiplier: 0.95,
        required_mod: Some("northstar"),
    },
    LiquidFuelDef {
        fluid_id: "northstar:hydrocarbon",
        thrust_multiplier: 1.1,
        consumption_multiplier: 0.9,
        required_mod: Some("northstar"),
    },
    LiquidFuelDef {
        fluid_id: "northstar:liquid_hydrogen",
        thrust_multiplier: 1.25,
        consumption_multiplier: 1.0,
        required_mod: Some("northstar"),
    },
    LiquidFuelDef {
        fluid_id: "northstar:methane",
        thrust_multiplier: 1.05,
        consumption_multiplier: 0.9,
        required_mod: Some("northstar"),
    },
    LiquidFuelDef {
        fluid_id: "stellaris:diesel",
        thrust_multiplier: 1.1,
        consumption_multiplier: 0.85,
        required_mod: Some("stellaris"),
    },
    LiquidFuelDef {
        fluid_id: "stellaris:fuel",
        thrust_multiplier: 1.2,
        consumption_multiplier: 0.9,
        required_mod: Some("stellaris"),
    },
    LiquidFuelDef {
        fluid_id: "tfmg:diesel",
        thrust_multiplier: 1.1,
        consumption_multiplier: 0.85,
        required_mod: Some("tfmg"),
    },
    LiquidFuelDef {
        fluid_id: "tfmg:gasoline",
        thrust_multiplier: 1.2,
        consumption_multiplier: 0.9,
        required_mod: Some("tfmg"),
    },
    LiquidFuelDef {
        fluid_id: "tfmg:kerosene",
        thrust_multiplier: 1.05,
        consumption_multiplier: 0.9,
        required_mod: Some("tfmg"),
    },
    LiquidFuelDef {
        fluid_id: "tfmg:naphtha",
        thrust_multiplier: 0.95,
        consumption_multiplier: 0.85,
        required_mod: Some("tfmg"),
    },
];

/// Look up a liquid thruster fuel definition by fluid ID.
pub fn lookup_liquid_fuel(fluid_id: &str) -> Option<&'static LiquidFuelDef> {
    LIQUID_FUELS.iter().find(|f| f.fluid_id == fluid_id)
}

/// A solid thruster fuel definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidFuelDef {
    pub id: &'static str,
    pub is_tag: bool,
    pub thrust_multiplier: f64,
    pub consumption_multiplier: f64,
    pub burn_ticks: Option<i32>,
    pub particle: &'static str,
    pub required_mod: Option<&'static str>,
}

/// All 13 solid thruster fuel definitions from `data/createpropulsion/solid_thruster_fuels/`.
pub const SOLID_FUELS: &[SolidFuelDef] = &[
    SolidFuelDef {
        id: "minecraft:coal",
        is_tag: false,
        thrust_multiplier: 1.0,
        consumption_multiplier: 0.4,
        burn_ticks: Some(4000),
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:charcoal",
        is_tag: false,
        thrust_multiplier: 0.95,
        consumption_multiplier: 0.45,
        burn_ticks: Some(3600),
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:coal_block",
        is_tag: false,
        thrust_multiplier: 1.15,
        consumption_multiplier: 0.125,
        burn_ticks: Some(16000),
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:charcoal_block",
        is_tag: false,
        thrust_multiplier: 1.1,
        consumption_multiplier: 0.125,
        burn_ticks: Some(16000),
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "create:blaze_cake",
        is_tag: false,
        thrust_multiplier: 1.5,
        consumption_multiplier: 1.0,
        burn_ticks: None,
        particle: "plasma",
        required_mod: Some("create"),
    },
    SolidFuelDef {
        id: "create:creative_blaze_cake",
        is_tag: false,
        thrust_multiplier: 2.0,
        consumption_multiplier: 1.0,
        burn_ticks: Some(51_840_000),
        particle: "plasma",
        required_mod: Some("create"),
    },
    SolidFuelDef {
        id: "minecraft:logs",
        is_tag: true,
        thrust_multiplier: 0.35,
        consumption_multiplier: 1.0,
        burn_ticks: None,
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:planks",
        is_tag: true,
        thrust_multiplier: 0.3,
        consumption_multiplier: 1.0,
        burn_ticks: None,
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:wooden_doors",
        is_tag: true,
        thrust_multiplier: 0.27,
        consumption_multiplier: 8.0,
        burn_ticks: None,
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:wooden_fences",
        is_tag: true,
        thrust_multiplier: 0.26,
        consumption_multiplier: 8.0,
        burn_ticks: None,
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:wooden_slabs",
        is_tag: true,
        thrust_multiplier: 0.25,
        consumption_multiplier: 8.0,
        burn_ticks: None,
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:wooden_stairs",
        is_tag: true,
        thrust_multiplier: 0.28,
        consumption_multiplier: 8.0,
        burn_ticks: None,
        particle: "flame",
        required_mod: None,
    },
    SolidFuelDef {
        id: "minecraft:wooden_trapdoors",
        is_tag: true,
        thrust_multiplier: 0.28,
        consumption_multiplier: 8.0,
        burn_ticks: None,
        particle: "flame",
        required_mod: None,
    },
];

/// Look up a solid thruster fuel definition by exact item ID or tag ID (with or without leading `#`).
pub fn lookup_solid_fuel(item_or_tag: &str) -> Option<&'static SolidFuelDef> {
    let trimmed = item_or_tag.trim_start_matches('#');
    SOLID_FUELS.iter().find(|f| f.id == trimmed)
}

/// Coral generator fuel rate from `data/createpropulsion/coral_generator_fuels/coral.json`.
pub const CORAL_FLUID_ID: &str = "createpropulsion:coral";
pub const CORAL_FE_PER_MB: i32 = 16;

// ---------------------------------------------------------------------------
// Atmosphere model (from data/minecraft/atmospheres/*.json)
// ---------------------------------------------------------------------------

/// Atmospheric parameters for a dimension.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AtmosphereDef {
    pub dimension_id: &'static str,
    pub height: f64,
    pub gravity: f64,
    pub sea_level: i32,
    pub sea_level_pressure: f64,
}

pub const ATMOSPHERES: &[AtmosphereDef] = &[
    AtmosphereDef {
        dimension_id: "minecraft:overworld",
        height: 200.0,
        gravity: 9.81,
        sea_level: 63,
        sea_level_pressure: 1.225,
    },
    AtmosphereDef {
        dimension_id: "minecraft:the_nether",
        height: 100.0,
        gravity: 9.81,
        sea_level: 32,
        sea_level_pressure: 0.51,
    },
    AtmosphereDef {
        dimension_id: "minecraft:the_end",
        height: 400.0,
        gravity: 9.81,
        sea_level: 0,
        sea_level_pressure: 0.9,
    },
];

/// Look up an atmosphere definition by dimension ID.
pub fn lookup_atmosphere(dim: &str) -> Option<&'static AtmosphereDef> {
    ATMOSPHERES.iter().find(|a| a.dimension_id == dim)
}

/// Compute local air pressure (in kg/m³ proxy) at altitude `y` above `sea_level`.
/// Uses smooth linear-to-vacuum fade across `atmosphere.height`.
pub fn pressure_at_altitude(atm: &AtmosphereDef, y: i32) -> f64 {
    let alt = (y - atm.sea_level) as f64;
    if alt <= 0.0 {
        return atm.sea_level_pressure;
    }
    if alt >= atm.height {
        return 0.0;
    }
    let ratio = 1.0 - (alt / atm.height);
    atm.sea_level_pressure * ratio
}

/// Atmospheric thrust multiplier when `use_atmospheric_pressure` is enabled.
pub fn atmospheric_thrust_factor(dim: &str, y: i32, cfg: &PropulsionConfig) -> f64 {
    if !cfg.use_atmospheric_pressure {
        return 1.0;
    }
    let Some(atm) = lookup_atmosphere(dim) else {
        return 1.0;
    };
    let p = pressure_at_altitude(atm, y);
    let normalized = (p / 1.225).clamp(0.0, 1.5);
    // Higher pressure slightly boosts jet-like efficiency or reduces vacuum loss based on config amount
    let delta = (1.0 - normalized) * 0.25 * cfg.atmospheric_pressure_amount.clamp(0.0, 2.0);
    (1.0 - delta).clamp(0.2, 1.5)
}

// ---------------------------------------------------------------------------
// Thruster physics & state machine
// ---------------------------------------------------------------------------

/// Variant of thruster block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThrusterKind {
    Standard,
    Creative,
    Ion,
    Vector,
    LiquidVector,
    SolidFuel,
    CreativeVector,
}

impl ThrusterKind {
    pub fn from_block_id(id: &str) -> Option<Self> {
        let name = id.strip_prefix("createpropulsion:").unwrap_or(id);
        match name {
            "thruster" => Some(Self::Standard),
            "creative_thruster" => Some(Self::Creative),
            "ion_thruster" => Some(Self::Ion),
            "vector_thruster" => Some(Self::Vector),
            "liquid_vector_thruster" => Some(Self::LiquidVector),
            "solid_fuel_thruster" => Some(Self::SolidFuel),
            "creative_vector_thruster" => Some(Self::CreativeVector),
            _ => None,
        }
    }

    pub fn block_name(self) -> &'static str {
        match self {
            Self::Standard => "thruster",
            Self::Creative => "creative_thruster",
            Self::Ion => "ion_thruster",
            Self::Vector => "vector_thruster",
            Self::LiquidVector => "liquid_vector_thruster",
            Self::SolidFuel => "solid_fuel_thruster",
            Self::CreativeVector => "creative_vector_thruster",
        }
    }

    pub fn base_thrust(self, cfg: &PropulsionConfig) -> f64 {
        match self {
            Self::Standard => cfg.base_thrust,
            Self::Creative => cfg.creative_base_thrust,
            Self::Ion => cfg.ion_base_thrust,
            Self::Vector => cfg.vector_base_thrust,
            Self::LiquidVector => cfg.liquid_vector_base_thrust,
            Self::SolidFuel => cfg.solid_base_thrust,
            Self::CreativeVector => cfg.creative_vector_base_thrust,
        }
    }

    pub fn multiblock_thrust_multiplier(self, size: u8, cfg: &PropulsionConfig) -> f64 {
        match (self, size) {
            (Self::Standard | Self::Creative, 2) => cfg.multiblock_2x_thrust_mult,
            (Self::Standard | Self::Creative, 3) => cfg.multiblock_3x_thrust_mult,
            (Self::Ion, 2) => cfg.ion_multiblock_2x_thrust_mult,
            (Self::Ion, 3) => cfg.ion_multiblock_3x_thrust_mult,
            _ => 1.0,
        }
    }

    pub fn multiblock_fuel_efficiency(self, size: u8, cfg: &PropulsionConfig) -> f64 {
        match (self, size) {
            (Self::Standard, 2) => cfg.multiblock_2x_fuel_efficiency,
            (Self::Standard, 3) => cfg.multiblock_3x_fuel_efficiency,
            _ => 1.0,
        }
    }

    pub fn multiblock_oxidizer_efficiency(self, size: u8, cfg: &PropulsionConfig) -> f64 {
        match (self, size) {
            (Self::Standard, 2) => cfg.multiblock_2x_oxidizer_efficiency,
            (Self::Standard, 3) => cfg.multiblock_3x_oxidizer_efficiency,
            _ => 1.0,
        }
    }

    pub fn max_thrust(self, size: u8, cfg: &PropulsionConfig) -> Option<f64> {
        match (self, size) {
            (Self::Creative, 3) => Some(cfg.creative_3x_max_thrust),
            (Self::Creative, 2) => Some(cfg.creative_2x_max_thrust),
            (Self::Creative, _) => Some(cfg.creative_max_thrust),
            (Self::CreativeVector, _) => Some(cfg.creative_vector_max_thrust),
            _ => None,
        }
    }

    pub fn nozzle_offset(self, cfg: &PropulsionConfig) -> f64 {
        match self {
            Self::SolidFuel => cfg.solid_nozzle_offset,
            _ => cfg.nozzle_offset_from_center,
        }
    }

    pub fn uses_liquid_fuel(self) -> bool {
        matches!(self, Self::Standard | Self::LiquidVector)
    }

    pub fn uses_energy(self) -> bool {
        matches!(self, Self::Ion | Self::Vector)
    }

    pub fn uses_solid_fuel(self) -> bool {
        matches!(self, Self::SolidFuel)
    }

    pub fn is_creative(self) -> bool {
        matches!(self, Self::Creative | Self::CreativeVector)
    }

    pub fn tank_capacity_mb(self, cfg: &PropulsionConfig) -> i32 {
        match self {
            Self::Standard => cfg.fuel_tank_capacity_mb,
            Self::LiquidVector => cfg.liquid_vector_tank_capacity_mb,
            _ => 0,
        }
    }

    pub fn energy_capacity_fe(self, cfg: &PropulsionConfig) -> i32 {
        match self {
            Self::Ion | Self::Vector => cfg.ion_energy_capacity_fe,
            _ => 0,
        }
    }
}

/// Compute obstruction efficiency in `0.0..=1.0` from unobstructed distance behind the nozzle.
pub fn obstruction_efficiency(empty_blocks: i32, scan_length: i32) -> f64 {
    if scan_length <= 0 {
        return 1.0;
    }
    (empty_blocks.clamp(0, scan_length) as f64) / (scan_length as f64)
}

/// Step coordinates along the plume ray behind a nozzle given facing vector `(dx, dy, dz)`.
pub fn plume_ray_positions(origin: [i32; 3], exhaust_dir: [i32; 3], scan_length: i32) -> Vec<[i32; 3]> {
    let mut out = Vec::with_capacity(scan_length.max(0) as usize);
    for step in 1..=scan_length.max(0) {
        out.push([
            origin[0] + exhaust_dir[0] * step,
            origin[1] + exhaust_dir[1] * step,
            origin[2] + exhaust_dir[2] * step,
        ]);
    }
    out
}

/// Result of a single simulation tick for a thruster.
#[derive(Clone, Debug, PartialEq)]
pub struct ThrusterTickResult {
    pub active: bool,
    pub throttle: f64,
    pub obstruction_efficiency: f64,
    pub thrust_units: f64,
    pub thrust_kn: f64,
    pub consumed_fuel_mb: i32,
    pub consumed_fe: i32,
    pub plume_damage: f32,
}

/// Complete server-side simulation state for one thruster block.
#[derive(Clone, Debug, PartialEq)]
pub struct ThrusterState {
    pub kind: ThrusterKind,
    pub redstone_power: u8,
    pub digital_input: Option<f64>,
    pub empty_blocks: i32,
    pub multiblock_size: u8,
    pub fuel_mb: i32,
    pub fuel_id: Option<String>,
    pub has_oxidizer: bool,
    pub energy_fe: i32,
    pub solid_burn_ticks: i32,
    pub solid_total_burn_ticks: i32,
    pub solid_fuel_id: Option<String>,
    pub creative_override_thrust: Option<f64>,
    pub fuel_drain_accum: f64,
    pub energy_drain_accum: f64,
    pub last_thrust_units: f64,
}

impl ThrusterState {
    pub fn new(kind: ThrusterKind, cfg: &PropulsionConfig) -> Self {
        Self {
            kind,
            redstone_power: 0,
            digital_input: None,
            empty_blocks: cfg.obstruction_scan_length,
            multiblock_size: 1,
            fuel_mb: 0,
            fuel_id: None,
            has_oxidizer: false,
            energy_fe: 0,
            solid_burn_ticks: 0,
            solid_total_burn_ticks: 0,
            solid_fuel_id: None,
            creative_override_thrust: None,
            fuel_drain_accum: 0.0,
            energy_drain_accum: 0.0,
            last_thrust_units: 0.0,
        }
    }

    /// Effective throttle in `0.0..=1.0`.
    pub fn throttle(&self) -> f64 {
        if let Some(d) = self.digital_input {
            return d.clamp(0.0, 1.0);
        }
        (self.redstone_power.min(15) as f64) / 15.0
    }

    /// Fill liquid fuel tank, returning mB accepted.
    pub fn fill_fuel(&mut self, fluid_id: &str, amount_mb: i32, cfg: &PropulsionConfig) -> i32 {
        if !self.kind.uses_liquid_fuel() || amount_mb <= 0 {
            return 0;
        }
        if lookup_liquid_fuel(fluid_id).is_none() {
            return 0;
        }
        let cap = self.kind.tank_capacity_mb(cfg);
        if self.fuel_mb > 0 && self.fuel_id.as_deref() != Some(fluid_id) {
            return 0;
        }
        let room = (cap - self.fuel_mb).max(0);
        let added = amount_mb.min(room);
        if added > 0 {
            self.fuel_mb += added;
            self.fuel_id = Some(fluid_id.to_owned());
        }
        added
    }

    /// Insert FE into an energy-powered thruster, returning FE accepted.
    pub fn insert_energy(&mut self, amount_fe: i32, cfg: &PropulsionConfig) -> i32 {
        if !self.kind.uses_energy() || amount_fe <= 0 {
            return 0;
        }
        let cap = self.kind.energy_capacity_fe(cfg);
        let room = (cap - self.energy_fe).max(0);
        let added = amount_fe.min(room);
        self.energy_fe += added;
        added
    }

    /// Load a solid fuel item into a solid-fuel thruster if idle.
    pub fn load_solid_fuel(&mut self, item_id: &str) -> bool {
        if !self.kind.uses_solid_fuel() || self.solid_burn_ticks > 0 {
            return false;
        }
        let Some(def) = lookup_solid_fuel(item_id) else {
            return false;
        };
        let ticks = def.burn_ticks.unwrap_or(1600);
        self.solid_burn_ticks = ticks;
        self.solid_total_burn_ticks = ticks;
        self.solid_fuel_id = Some(item_id.to_owned());
        true
    }

    /// Compute instantaneous thrust for a given base, redstone power (`0..=15`), and empty blocks.
    pub fn compute_raw_thrust(
        base_thrust: f64,
        redstone_power: u8,
        empty_blocks: i32,
        scan_length: i32,
        fuel_thrust_mult: f64,
    ) -> f64 {
        let throttle = (redstone_power.min(15) as f64) / 15.0;
        let obstr = obstruction_efficiency(empty_blocks, scan_length);
        base_thrust * throttle * obstr * fuel_thrust_mult
    }

    /// Advance this thruster by one server tick.
    pub fn tick(&mut self, dim: &str, y: i32, cfg: &PropulsionConfig) -> ThrusterTickResult {
        let throttle = self.throttle();
        let obstr = obstruction_efficiency(self.empty_blocks, cfg.obstruction_scan_length);
        let atm = atmospheric_thrust_factor(dim, y, cfg);
        let size = self.multiblock_size.clamp(1, 3);
        let mb_thrust_mult = self.kind.multiblock_thrust_multiplier(size, cfg);

        if throttle <= 1e-4 {
            self.last_thrust_units = 0.0;
            return ThrusterTickResult {
                active: false,
                throttle: 0.0,
                obstruction_efficiency: obstr,
                thrust_units: 0.0,
                thrust_kn: 0.0,
                consumed_fuel_mb: 0,
                consumed_fe: 0,
                plume_damage: 0.0,
            };
        }

        let mut consumed_fuel_mb = 0;
        let mut consumed_fe = 0;
        let mut active = false;
        let mut fuel_thrust_mult = 1.0;

        match self.kind {
            ThrusterKind::Creative | ThrusterKind::CreativeVector => {
                active = true;
            }
            ThrusterKind::Standard | ThrusterKind::LiquidVector => {
                if self.fuel_mb > 0 {
                    if let Some(def) = self.fuel_id.as_deref().and_then(lookup_liquid_fuel) {
                        fuel_thrust_mult = def.thrust_multiplier;
                        let base_rate = if self.kind == ThrusterKind::LiquidVector {
                            cfg.liquid_vector_mb_per_tick_full
                        } else {
                            cfg.fuel_mb_per_tick_at_full_throttle
                        };
                        let mb_eff = self.kind.multiblock_fuel_efficiency(size, cfg);
                        let ox_mult = if self.has_oxidizer {
                            self.kind.multiblock_oxidizer_efficiency(size, cfg)
                        } else {
                            1.0
                        };
                        self.fuel_drain_accum +=
                            base_rate * throttle * def.consumption_multiplier * mb_eff * ox_mult;
                        let drain = self.fuel_drain_accum.floor() as i32;
                        if drain > 0 {
                            let actual = drain.min(self.fuel_mb);
                            self.fuel_mb -= actual;
                            consumed_fuel_mb = actual;
                            self.fuel_drain_accum -= actual as f64;
                        }
                        active = true;
                    }
                }
            }
            ThrusterKind::Ion | ThrusterKind::Vector => {
                if self.energy_fe > 0 {
                    let rate = cfg.ion_fe_per_tick_at_full_throttle * throttle;
                    self.energy_drain_accum += rate;
                    let drain = self.energy_drain_accum.floor() as i32;
                    if drain > 0 {
                        if self.energy_fe >= drain {
                            self.energy_fe -= drain;
                            consumed_fe = drain;
                            self.energy_drain_accum -= drain as f64;
                            active = true;
                        } else {
                            // Not enough FE left for this full tick
                            self.energy_drain_accum = 0.0;
                            active = false;
                        }
                    } else {
                        active = true;
                    }
                }
            }
            ThrusterKind::SolidFuel => {
                if self.solid_burn_ticks > 0 {
                    if let Some(def) = self.solid_fuel_id.as_deref().and_then(lookup_solid_fuel) {
                        fuel_thrust_mult = def.thrust_multiplier;
                    }
                    self.solid_burn_ticks = (self.solid_burn_ticks - 1).max(0);
                    active = true;
                    if self.solid_burn_ticks == 0 {
                        self.solid_fuel_id = None;
                        self.solid_total_burn_ticks = 0;
                    }
                }
            }
        }

        if !active {
            self.last_thrust_units = 0.0;
            return ThrusterTickResult {
                active: false,
                throttle,
                obstruction_efficiency: obstr,
                thrust_units: 0.0,
                thrust_kn: 0.0,
                consumed_fuel_mb,
                consumed_fe,
                plume_damage: 0.0,
            };
        }

        let base = if self.kind.is_creative() {
            self.creative_override_thrust
                .unwrap_or_else(|| self.kind.base_thrust(cfg))
        } else {
            self.kind.base_thrust(cfg)
        };

        let mut units = base * throttle * obstr * fuel_thrust_mult * mb_thrust_mult * atm;
        if let Some(cap) = self.kind.max_thrust(size, cfg) {
            units = units.min(cap);
        }
        self.last_thrust_units = units;

        let plume_damage = if cfg.damage_entities && obstr > 0.0 {
            (2.0 * throttle * (fuel_thrust_mult.max(0.5))) as f32
        } else {
            0.0
        };

        ThrusterTickResult {
            active: true,
            throttle,
            obstruction_efficiency: obstr,
            thrust_units: units,
            thrust_kn: thrust_to_kn(units, cfg.thrust_units_per_kn),
            consumed_fuel_mb,
            consumed_fe,
            plume_damage,
        }
    }
}

// ---------------------------------------------------------------------------
// Coral Generator (exact constants from CoralGeneratorBlockEntity.java)
// ---------------------------------------------------------------------------

pub const CORAL_GEN_ENERGY_CAPACITY: i32 = 1_000_000;
pub const CORAL_GEN_FLUID_CAPACITY_MB: i32 = 8_000;
pub const CORAL_GEN_FLUID_CONSUMPTION_PER_TICK_MB: i32 = 10;

/// Simulation state for one Coral Generator block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoralGeneratorState {
    pub coral_mb: i32,
    pub energy_fe: i32,
}

impl Default for CoralGeneratorState {
    fn default() -> Self {
        Self {
            coral_mb: 0,
            energy_fe: 0,
        }
    }
}

impl CoralGeneratorState {
    /// Insert coral fluid into the internal 8000 mB tank. Returns mB accepted.
    pub fn fill_coral(&mut self, amount_mb: i32) -> i32 {
        if amount_mb <= 0 {
            return 0;
        }
        let room = (CORAL_GEN_FLUID_CAPACITY_MB - self.coral_mb).max(0);
        let added = amount_mb.min(room);
        self.coral_mb += added;
        added
    }

    /// Consume `10 mB` coral for `160 FE` when tank & energy room allow. Returns FE produced.
    pub fn tick(&mut self) -> i32 {
        let fe_gain = CORAL_FE_PER_MB * CORAL_GEN_FLUID_CONSUMPTION_PER_TICK_MB;
        if self.coral_mb >= CORAL_GEN_FLUID_CONSUMPTION_PER_TICK_MB
            && self.energy_fe + fe_gain <= CORAL_GEN_ENERGY_CAPACITY
        {
            self.coral_mb -= CORAL_GEN_FLUID_CONSUMPTION_PER_TICK_MB;
            self.energy_fe += fe_gain;
            fe_gain
        } else {
            0
        }
    }

    /// Extract up to `max_fe` energy to push to adjacent cables/machines.
    pub fn extract_energy(&mut self, max_fe: i32) -> i32 {
        let taken = max_fe.max(0).min(self.energy_fe);
        self.energy_fe -= taken;
        taken
    }
}

// ---------------------------------------------------------------------------
// Burners & Stirling Engine
// ---------------------------------------------------------------------------

pub const SOLID_BURNER_MAX_HEAT: f32 = 400.0;
pub const LIQUID_BURNER_MAX_HEAT: f32 = 600.0;
pub const LIQUID_BURNER_FUEL_CONSUMPTION_MB: i32 = 2;
pub const LIQUID_BURNER_BASE_BURN_DURATION: i32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BurnerKind {
    Solid,
    Liquid,
}

impl BurnerKind {
    pub fn max_heat(self) -> f32 {
        match self {
            Self::Solid => SOLID_BURNER_MAX_HEAT,
            Self::Liquid => LIQUID_BURNER_MAX_HEAT,
        }
    }
}

/// Simulation state for a Solid or Liquid Burner.
#[derive(Clone, Debug, PartialEq)]
pub struct BurnerState {
    pub kind: BurnerKind,
    pub heat: f32,
    pub burn_ticks: i32,
    pub fluid_mb: i32,
}

impl BurnerState {
    pub fn new(kind: BurnerKind) -> Self {
        Self {
            kind,
            heat: 0.0,
            burn_ticks: 0,
            fluid_mb: 0,
        }
    }

    pub fn is_lit(&self) -> bool {
        self.burn_ticks > 0
    }

    pub fn heat_per_tick(&self) -> f32 {
        if !self.is_lit() {
            return 0.0;
        }
        match self.kind {
            BurnerKind::Solid => 1.5,
            BurnerKind::Liquid => 2.5,
        }
    }

    pub fn add_solid_fuel(&mut self, burn_ticks: i32, cfg: &PropulsionConfig) -> bool {
        if self.kind != BurnerKind::Solid || burn_ticks <= 0 {
            return false;
        }
        let mult = cfg.solid_burner_fuel_consumption_mult.max(0.01);
        let scaled = ((burn_ticks as f64) / mult).round().max(1.0) as i32;
        self.burn_ticks += scaled;
        true
    }

    pub fn fill_liquid_fuel(&mut self, amount_mb: i32, cap_mb: i32) -> i32 {
        if self.kind != BurnerKind::Liquid || amount_mb <= 0 {
            return 0;
        }
        let room = (cap_mb - self.fluid_mb).max(0);
        let added = amount_mb.min(room);
        self.fluid_mb += added;
        added
    }

    /// Tick burner: consume fuel as needed, build or cool heat.
    pub fn tick(&mut self) -> f32 {
        if self.kind == BurnerKind::Liquid && self.burn_ticks == 0 && self.fluid_mb >= LIQUID_BURNER_FUEL_CONSUMPTION_MB {
            self.fluid_mb -= LIQUID_BURNER_FUEL_CONSUMPTION_MB;
            self.burn_ticks = LIQUID_BURNER_BASE_BURN_DURATION;
        }
        if self.burn_ticks > 0 {
            self.burn_ticks -= 1;
            self.heat = (self.heat + self.heat_per_tick()).min(self.kind.max_heat());
        } else {
            self.heat = (self.heat - 0.5).max(0.0);
        }
        self.heat
    }
}

pub const STIRLING_MAX_RPM: f32 = 256.0;
pub const STIRLING_HEAT_CONSUMPTION_RATE: f32 = 1.0;

/// Simulation state for a Stirling Engine.
#[derive(Clone, Debug, PartialEq)]
pub struct StirlingEngineState {
    pub target_rpm: f32,
    pub active: bool,
    pub crank_angle_rad: f64,
}

impl Default for StirlingEngineState {
    fn default() -> Self {
        Self {
            target_rpm: 64.0,
            active: false,
            crank_angle_rad: 0.0,
        }
    }
}

impl StirlingEngineState {
    pub fn generated_su(&self, cfg: &PropulsionConfig) -> f64 {
        if self.active {
            cfg.stirling_generated_su * (self.target_rpm.clamp(0.0, STIRLING_MAX_RPM) as f64)
        } else {
            0.0
        }
    }

    /// Slider-crank piston displacement using `STIRLING_CRANK_RADIUS` and `STIRLING_CONROD_LENGTH`.
    pub fn piston_displacement(&self, cfg: &PropulsionConfig) -> f64 {
        let r = cfg.stirling_crank_radius;
        let l = cfg.stirling_conrod_length.max(r);
        let sin_t = self.crank_angle_rad.sin();
        let cos_t = self.crank_angle_rad.cos();
        r * cos_t + (l * l - r * r * sin_t * sin_t).max(0.0).sqrt()
    }

    /// Advance Stirling engine by one tick given available burner heat.
    pub fn tick(&mut self, burner_heat: f32, cfg: &PropulsionConfig) -> bool {
        self.active = burner_heat >= STIRLING_HEAT_CONSUMPTION_RATE;
        if self.active {
            let dtheta = std::f64::consts::TAU / (cfg.stirling_revolution_period.max(0.05) * 20.0);
            self.crank_angle_rad = (self.crank_angle_rad + dtheta) % std::f64::consts::TAU;
        }
        self.active
    }
}

// ---------------------------------------------------------------------------
// Redstone Transmission & Tilt Adapters
// ---------------------------------------------------------------------------

pub const TRANSMISSION_FLICKER_THRESHOLD: i32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransmissionMode {
    Analog,
    Digital,
    Invert,
}

impl TransmissionMode {
    pub fn next(self) -> Self {
        match self {
            Self::Analog => Self::Digital,
            Self::Digital => Self::Invert,
            Self::Invert => Self::Analog,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Analog => "analog",
            Self::Digital => "digital",
            Self::Invert => "invert",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RedstoneTransmissionState {
    pub mode: TransmissionMode,
    pub shift_level: i32,
    pub flicker_score: i32,
}

impl Default for RedstoneTransmissionState {
    fn default() -> Self {
        Self {
            mode: TransmissionMode::Analog,
            shift_level: 0,
            flicker_score: 0,
        }
    }
}

impl RedstoneTransmissionState {
    /// Rotation speed modifier matching `RedstoneTransmissionBlockEntity.getRotationSpeedModifier`.
    pub fn rotation_speed_modifier(&self) -> f32 {
        if self.shift_level == 0 {
            0.0
        } else {
            (self.shift_level as f32) / 256.0
        }
    }

    /// Attempt to apply a redstone power level (`0..=15`) with flicker guard.
    pub fn apply_signal(&mut self, signal: u8) -> bool {
        let s = signal.min(15) as i32;
        let desired = match self.mode {
            TransmissionMode::Analog => (s * 256) / 15,
            TransmissionMode::Digital => {
                if s > 0 {
                    256
                } else {
                    0
                }
            }
            TransmissionMode::Invert => ((15 - s) * 256) / 15,
        };
        if desired == self.shift_level {
            return false;
        }
        if self.flicker_score > TRANSMISSION_FLICKER_THRESHOLD {
            return false;
        }
        self.shift_level = desired;
        self.flicker_score += 20;
        true
    }

    pub fn decay_flicker(&mut self) {
        self.flicker_score = (self.flicker_score - 1).max(0);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TiltAdapterState {
    pub advanced: bool,
    pub left_limit_deg: i32,
    pub right_limit_deg: i32,
    pub shared_angles: bool,
    pub current_angle_deg: f64,
}

impl TiltAdapterState {
    pub fn new(advanced: bool, cfg: &PropulsionConfig) -> Self {
        let default_limit = cfg.tilt_adapter_angle_range.round() as i32;
        Self {
            advanced,
            left_limit_deg: default_limit,
            right_limit_deg: default_limit,
            shared_angles: true,
            current_angle_deg: 0.0,
        }
    }

    /// Compute target angle in degrees from opposing positive/negative redstone signals (`0..=15`).
    pub fn target_angle(&self, pos_signal: u8, neg_signal: u8, cfg: &PropulsionConfig) -> f64 {
        let max_cap = if self.advanced {
            cfg.advanced_tilt_adapter_max_angle as f64
        } else {
            cfg.tilt_adapter_angle_range
        };
        let pos_lim = (self.right_limit_deg as f64).clamp(0.0, max_cap);
        let neg_lim = (self.left_limit_deg as f64).clamp(0.0, max_cap);
        let diff = (pos_signal.min(15) as i32) - (neg_signal.min(15) as i32);
        if diff > 0 {
            ((diff as f64) / 15.0) * pos_lim
        } else if diff < 0 {
            ((diff as f64) / 15.0) * neg_lim
        } else {
            0.0
        }
    }
}

// ---------------------------------------------------------------------------
// Cable network energy transfer
// ---------------------------------------------------------------------------

/// Split up to `transfer_cap` FE fairly (water-filling) across `sink_rooms` remaining capacities.
pub fn distribute_energy(available_fe: i32, transfer_cap: i32, sink_rooms: &[i32]) -> Vec<i32> {
    let mut alloc = vec![0i32; sink_rooms.len()];
    let mut budget = available_fe.max(0).min(transfer_cap.max(0));
    while budget > 0 {
        let remaining_indices: Vec<usize> = sink_rooms
            .iter()
            .enumerate()
            .filter_map(|(i, &room)| if room > alloc[i] { Some(i) } else { None })
            .collect();
        if remaining_indices.is_empty() {
            break;
        }
        let share = budget / (remaining_indices.len() as i32);
        if share == 0 {
            for &i in &remaining_indices {
                if budget <= 0 {
                    break;
                }
                alloc[i] += 1;
                budget -= 1;
            }
            break;
        }
        let mut progressed = false;
        for &i in &remaining_indices {
            let extra = (sink_rooms[i] - alloc[i]).min(share).min(budget);
            if extra > 0 {
                alloc[i] += extra;
                budget -= extra;
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }
    alloc
}

// ---------------------------------------------------------------------------
// Assembler Stick / Contraption Flood-Fill Scanner
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanBounds {
    pub block_count: usize,
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub truncated: bool,
}

/// Bounded 6-connected BFS flood-fill for `assembler_stick` and contraption tools.
pub fn scan_connected_structure<F>(start: [i32; 3], max_blocks: usize, mut is_part: F) -> Option<ScanBounds>
where
    F: FnMut([i32; 3]) -> bool,
{
    if max_blocks == 0 || !is_part(start) {
        return None;
    }
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(start);
    queue.push_back(start);

    let mut min = start;
    let mut max = start;
    let mut truncated = false;

    const DIRS: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];

    while let Some(pos) = queue.pop_front() {
        for axis in 0..3 {
            min[axis] = min[axis].min(pos[axis]);
            max[axis] = max[axis].max(pos[axis]);
        }
        for d in DIRS {
            let n = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
            if visited.contains(&n) {
                continue;
            }
            if !is_part(n) {
                continue;
            }
            if visited.len() >= max_blocks {
                truncated = true;
                return Some(ScanBounds {
                    block_count: visited.len(),
                    min,
                    max,
                    truncated,
                });
            }
            visited.insert(n);
            queue.push_back(n);
        }
    }

    Some(ScanBounds {
        block_count: visited.len(),
        min,
        max,
        truncated,
    })
}

/// Default assembly blacklist entries from `data/createpropulsion/assembly_blacklist/minecraft.json`.
pub fn is_blacklisted_block(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:spawner"
            | "minecraft:barrier"
            | "minecraft:bedrock"
            | "minecraft:end_portal_frame"
            | "minecraft:end_portal"
            | "minecraft:end_gateway"
            | "minecraft:nether_portal"
            | "minecraft:command_block"
            | "minecraft:water"
            | "minecraft:lava"
    )
}

// ---------------------------------------------------------------------------
// Runtime debug float variables (mirrors PropulsionCommands / PropulsionDebug)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct DebugVars {
    pub values: BTreeMap<String, f32>,
}

impl DebugVars {
    pub fn set(&mut self, key: impl Into<String>, value: f32) {
        self.values.insert(key.into(), value);
    }

    pub fn get(&self, key: &str) -> Option<f32> {
        self.values.get(key).copied()
    }
}

/// Distance between two integer block positions.
pub fn block_distance(a: [i32; 3], b: [i32; 3]) -> f64 {
    let dx = (a[0] - b[0]) as f64;
    let dy = (a[1] - b[1]) as f64;
    let dz = (a[2] - b[2]) as f64;
    (dx * dx + dy * dy + dz * dz).sqrt()
}
