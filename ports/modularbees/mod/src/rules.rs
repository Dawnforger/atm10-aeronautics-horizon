//! Pure domain rules for ModularBees (`modularbees`).
//!
//! Zero Horizon types and zero external crate dependencies; unit-tested directly
//! in `tests/logic/`. Constants match `MBConfig.java`, `MBSingletons.java`, and
//! `ProductiveBeesConfig.General` defaults from the ATM10 Aeronautics jars.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "modularbees";

// ---------------------------------------------------------------------------
// Block & Item Identifiers
// ---------------------------------------------------------------------------

pub const BLOCK_BEEHIVE_CORE: &str = "modularbees:modular_beehive_core";
pub const BLOCK_BEEHIVE_PART: &str = "modularbees:modular_beehive_part";
pub const BLOCK_BEEHIVE_ALVEARY: &str = "modularbees:modular_beehive_alveary";
pub const BLOCK_BEEHIVE_FEEDER: &str = "modularbees:modular_beehive_feeder";
pub const BLOCK_BEEHIVE_OVERCLOCKER: &str = "modularbees:modular_beehive_overclocker";
pub const BLOCK_BEEHIVE_TREATER: &str = "modularbees:modular_treater";
pub const BLOCK_BEEHIVE_EXPORT: &str = "modularbees:modular_export";
pub const BLOCK_BEEHIVE_DRAGON: &str = "modularbees:modular_dragon_hive";
pub const BLOCK_BEEHIVE_STACKER: &str = "modularbees:modular_beehive_stacker";
pub const BLOCK_ME_BEEHIVE_EXPORT: &str = "modularbees:me_beehive_export";

pub const BLOCK_CENTRIFUGE_CORE: &str = "modularbees:modular_centrifuge_core";
pub const BLOCK_CENTRIFUGE_PART: &str = "modularbees:modular_centrifuge_part";
pub const BLOCK_CENTRIFUGE_OVERCLOCKER: &str = "modularbees:modular_centrifuge_overclocker";
pub const BLOCK_CENTRIFUGE_EXPORT: &str = "modularbees:modular_centrifuge_export";
pub const BLOCK_CENTRIFUGE_IMPORT: &str = "modularbees:modular_centrifuge_import";
pub const BLOCK_CENTRIFUGE_HEATER: &str = "modularbees:modular_centrifuge_heater";
pub const BLOCK_CENTRIFUGE_GEARBOX: &str = "modularbees:modular_centrifuge_gearbox";
pub const BLOCK_ME_CENTRIFUGE_EXPORT: &str = "modularbees:me_centrifuge_export";
pub const BLOCK_ME_CENTRIFUGE_IMPORT: &str = "modularbees:me_centrifuge_import";

pub const BLOCK_BEE_EXTRACTOR: &str = "modularbees:bee_extractor";
pub const BLOCK_SCENTED_PLANK: &str = "modularbees:scented_plank";
pub const BLOCK_DRAGON_BREATH: &str = "modularbees:dragon_breath";

pub const ITEM_ELECTRODE_COPPER: &str = "modularbees:electrode_copper";
pub const ITEM_ELECTRODE_IRON: &str = "modularbees:electrode_iron";
pub const ITEM_ELECTRODE_GOLD: &str = "modularbees:electrode_gold";
pub const ITEM_ELECTRODE_NETHERITE: &str = "modularbees:electrode_netherite";
pub const ITEM_DRAGON_BREATH_BUCKET: &str = "modularbees:dragon_breath_bucket";
pub const ITEM_HONEY_JELLY: &str = "modularbees:honey_jelly";
pub const ITEM_ROYAL_TREAT: &str = "modularbees:royal_treat";
pub const ITEM_ENDER_TREAT: &str = "modularbees:ender_treat";
pub const ITEM_SOUL_TREAT: &str = "modularbees:soul_treat";

pub const RECIPE_TYPE_ELECTRODE: &str = "modularbees:overclocker_electrode";
pub const RECIPE_TYPE_TREATER: &str = "modularbees:treater_food";

/// All blocks that implement ModularBees' `Hive` marker interface.
pub const HIVE_BLOCKS: [&str; 10] = [
    BLOCK_BEEHIVE_CORE,
    BLOCK_BEEHIVE_PART,
    BLOCK_BEEHIVE_ALVEARY,
    BLOCK_BEEHIVE_FEEDER,
    BLOCK_BEEHIVE_OVERCLOCKER,
    BLOCK_BEEHIVE_TREATER,
    BLOCK_BEEHIVE_EXPORT,
    BLOCK_BEEHIVE_DRAGON,
    BLOCK_BEEHIVE_STACKER,
    BLOCK_ME_BEEHIVE_EXPORT,
];

/// All blocks that implement ModularBees' `Centrifuge` marker interface.
pub const CENTRIFUGE_BLOCKS: [&str; 9] = [
    BLOCK_CENTRIFUGE_CORE,
    BLOCK_CENTRIFUGE_PART,
    BLOCK_CENTRIFUGE_OVERCLOCKER,
    BLOCK_CENTRIFUGE_EXPORT,
    BLOCK_CENTRIFUGE_IMPORT,
    BLOCK_CENTRIFUGE_HEATER,
    BLOCK_CENTRIFUGE_GEARBOX,
    BLOCK_ME_CENTRIFUGE_EXPORT,
    BLOCK_ME_CENTRIFUGE_IMPORT,
];

/// All 22 registered blocks.
pub const ALL_BLOCKS: [&str; 22] = [
    BLOCK_BEEHIVE_CORE,
    BLOCK_BEEHIVE_PART,
    BLOCK_BEEHIVE_ALVEARY,
    BLOCK_BEEHIVE_FEEDER,
    BLOCK_BEEHIVE_OVERCLOCKER,
    BLOCK_BEEHIVE_TREATER,
    BLOCK_BEEHIVE_EXPORT,
    BLOCK_BEEHIVE_DRAGON,
    BLOCK_BEEHIVE_STACKER,
    BLOCK_ME_BEEHIVE_EXPORT,
    BLOCK_CENTRIFUGE_CORE,
    BLOCK_CENTRIFUGE_PART,
    BLOCK_CENTRIFUGE_OVERCLOCKER,
    BLOCK_CENTRIFUGE_EXPORT,
    BLOCK_CENTRIFUGE_IMPORT,
    BLOCK_CENTRIFUGE_HEATER,
    BLOCK_CENTRIFUGE_GEARBOX,
    BLOCK_ME_CENTRIFUGE_EXPORT,
    BLOCK_ME_CENTRIFUGE_IMPORT,
    BLOCK_BEE_EXTRACTOR,
    BLOCK_SCENTED_PLANK,
    BLOCK_DRAGON_BREATH,
];

/// All 9 standalone items.
pub const ALL_ITEMS: [&str; 9] = [
    ITEM_ELECTRODE_COPPER,
    ITEM_ELECTRODE_IRON,
    ITEM_ELECTRODE_GOLD,
    ITEM_ELECTRODE_NETHERITE,
    ITEM_DRAGON_BREATH_BUCKET,
    ITEM_HONEY_JELLY,
    ITEM_ROYAL_TREAT,
    ITEM_ENDER_TREAT,
    ITEM_SOUL_TREAT,
];

/// Validate a Horizon resource identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

pub fn is_hive_block(id: &str) -> bool {
    HIVE_BLOCKS.contains(&id)
}

pub fn is_centrifuge_block(id: &str) -> bool {
    CENTRIFUGE_BLOCKS.contains(&id)
}

// ---------------------------------------------------------------------------
// Configuration (matches MBConfig.java + ProductiveBeesConfig.General defaults)
// ---------------------------------------------------------------------------

/// Default config constants matching upstream `MBConfig` and `ProductiveBeesConfig`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MbConfig {
    /// `general.overclocker_energy_usage` (FE/t per active unit), default 100.
    pub overclocker_power_usage: u32,
    /// `general.stacker_multiplier`, default 3 (range 2..=10).
    pub stacker_multiplier: u32,
    /// `hive.auto_output_interval` (ticks), default 8.
    pub auto_export_interval: u32,
    /// `hive.auto_input_interval` (ticks), default 8.
    pub auto_import_interval: u32,
    /// `hive.honey_base` (mB per bee cycle), default 300.
    pub honey_produce_base: u32,
    /// `hive.dragon_breath_base` (mB per draconic bee cycle), default 400.
    pub dragon_breath_produce_base: u32,
    /// `centrifuge.gearbox_wax`, default 40.
    pub gearbox_wax: u32,
    /// `centrifuge.gearbox_boost`, default 1.5 (range 1.0..=2.0).
    pub gearbox_boost: f32,
    /// `machine.bee_extractor_time` (ticks), default 100.
    pub bee_extractor_time: u32,
    /// `machine.bee_extractor_energy_usage` (FE/t), default 500.
    pub bee_extractor_power_usage: u32,
    /// `ae2.me_output_interval` (ticks), default 20.
    pub me_export_interval: u32,
    /// `ae2.me_input_interval` (ticks), default 3.
    pub me_import_interval: u32,
    /// `ProductiveBeesConfig.GENERAL.timeInHive`, default 4800 ticks.
    pub pb_time_in_hive: u32,
    /// `ProductiveBeesConfig.GENERAL.centrifugeProcessingTime`, default 300 ticks.
    pub pb_centrifuge_time: u32,
    /// `ProductiveBeesConfig.GENERAL.centrifugePowerUse`, default 10 FE/t.
    pub pb_centrifuge_power_use: u32,
}

impl Default for MbConfig {
    fn default() -> Self {
        Self {
            overclocker_power_usage: 100,
            stacker_multiplier: 3,
            auto_export_interval: 8,
            auto_import_interval: 8,
            honey_produce_base: 300,
            dragon_breath_produce_base: 400,
            gearbox_wax: 40,
            gearbox_boost: 1.5,
            bee_extractor_time: 100,
            bee_extractor_power_usage: 500,
            me_export_interval: 20,
            me_import_interval: 3,
            pb_time_in_hive: 4800,
            pb_centrifuge_time: 300,
            pb_centrifuge_power_use: 10,
        }
    }
}

impl MbConfig {
    /// `TileModularBeehive.WAITING_TICKS_FULL = timeInHive + 450`.
    pub fn hive_waiting_ticks_full(&self) -> u32 {
        self.pb_time_in_hive + 450
    }

    /// `TileModularBeehive.WAITING_TICKS_HALF = timeInHive / 2 + 450`.
    pub fn hive_waiting_ticks_half(&self) -> u32 {
        self.pb_time_in_hive / 2 + 450
    }
}

// Capacity constants from tile entity constructors
pub const HIVE_OUTPUT_SLOTS: usize = 18;
pub const HIVE_UPGRADE_SLOTS: usize = 4;
pub const HIVE_HONEY_TANK_MB: u32 = 8000;
pub const HIVE_BOTTLE_FILL_MB: u32 = 250;
pub const HIVE_BUCKET_FILL_MB: u32 = 1000;
pub const TREATER_FOOD_SLOTS: usize = 6;
pub const HEATER_ENERGY_CAPACITY: u32 = 2_000_000;
pub const OVERCLOCKER_ENERGY_CAPACITY: u32 = 100_000;
pub const GEARBOX_MAX_WAX: u32 = 1000;
pub const HEATER_SPEED_MULTIPLIER: f32 = 3.0;
pub const BEE_EXTRACTOR_ENERGY_CAPACITY: u32 = 100_000;

// ---------------------------------------------------------------------------
// Electrodes (`overclocker_electrode` recipes + `ItemElectrode` durabilities)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElectrodeKind {
    Copper,
    Iron,
    Gold,
    Netherite,
}

impl ElectrodeKind {
    pub const ALL: [ElectrodeKind; 4] = [
        Self::Copper,
        Self::Iron,
        Self::Gold,
        Self::Netherite,
    ];

    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            ITEM_ELECTRODE_COPPER => Some(Self::Copper),
            ITEM_ELECTRODE_IRON => Some(Self::Iron),
            ITEM_ELECTRODE_GOLD => Some(Self::Gold),
            ITEM_ELECTRODE_NETHERITE => Some(Self::Netherite),
            _ => None,
        }
    }

    pub fn item_id(self) -> &'static str {
        match self {
            Self::Copper => ITEM_ELECTRODE_COPPER,
            Self::Iron => ITEM_ELECTRODE_IRON,
            Self::Gold => ITEM_ELECTRODE_GOLD,
            Self::Netherite => ITEM_ELECTRODE_NETHERITE,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Copper => "Copper Electrode",
            Self::Iron => "Iron Electrode",
            Self::Gold => "Gold Electrode",
            Self::Netherite => "Netherite Electrode",
        }
    }

    /// Exact max durability from `MBSingletons.<clinit>`.
    pub fn max_durability(self) -> u32 {
        match self {
            Self::Copper => 6_000,
            Self::Iron => 18_000,
            Self::Gold => 14_400,
            Self::Netherite => 30_000,
        }
    }

    /// Exact speed multiplier from `data/modularbees/recipe/electrode/*.json`.
    pub fn speed_multiplier(self) -> f32 {
        match self {
            Self::Copper => 1.2,
            Self::Iron => 1.5,
            Self::Gold => 2.8,
            Self::Netherite => 5.0,
        }
    }

    /// Additive boost contribution returned by `TileMBOverclocker.getBoostAndConsume`.
    pub fn speed_bonus(self) -> f32 {
        (self.speed_multiplier() - 1.0).max(0.0)
    }
}

/// Exact damage formula from `TileMBOverclocker.damage(int n)`:
/// `((n / 15.0) + 1.0) * Math.pow(1.03, n)` truncated to integer.
pub fn overclocker_electrode_damage(active_count: u32) -> u32 {
    if active_count == 0 {
        return 0;
    }
    let factor = (active_count as f32 / 15.0) + 1.0;
    let exp = 1.03_f64.powi(active_count as i32) as f32;
    (factor * exp) as u32
}

/// Exact FE/t cost from `TileMBOverclocker.getBoostAndConsume(int n)`.
pub fn overclocker_fe_cost(active_count: u32, config: &MbConfig) -> u32 {
    active_count.saturating_mul(config.overclocker_power_usage)
}

// ---------------------------------------------------------------------------
// Treater Foods (`data/modularbees/recipe/treater/*.json`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreaterFood {
    pub item_id: &'static str,
    pub boost: f32,
    pub byproduct: Option<&'static str>,
}

/// All 8 treater foods in exact ascending boost order from the jar.
pub const TREATER_FOODS: [TreaterFood; 8] = [
    TreaterFood {
        item_id: "minecraft:honey_bottle",
        boost: 1.03,
        byproduct: Some("minecraft:glass_bottle"),
    },
    TreaterFood {
        item_id: "productivebees:honey_treat",
        boost: 1.06,
        byproduct: None,
    },
    TreaterFood {
        item_id: "minecraft:honey_block",
        boost: 1.15,
        byproduct: None,
    },
    TreaterFood {
        item_id: "productivebees:honey_bucket",
        boost: 1.15,
        byproduct: Some("minecraft:bucket"),
    },
    TreaterFood {
        item_id: ITEM_HONEY_JELLY,
        boost: 1.4,
        byproduct: None,
    },
    TreaterFood {
        item_id: ITEM_ROYAL_TREAT,
        boost: 2.0,
        byproduct: None,
    },
    TreaterFood {
        item_id: ITEM_ENDER_TREAT,
        boost: 3.0,
        byproduct: None,
    },
    TreaterFood {
        item_id: ITEM_SOUL_TREAT,
        boost: 4.5,
        byproduct: None,
    },
];

pub fn lookup_treater_food(item_id: &str) -> Option<TreaterFood> {
    TREATER_FOODS.iter().copied().find(|f| f.item_id == item_id)
}

/// Returns the tooltip speed boost string for an electrode item, if applicable.
pub fn electrode_tooltip(item_id: &str) -> Option<String> {
    let e = ElectrodeKind::from_item_id(item_id)?;
    Some(format!("Gives x{:.1} speed boost", e.speed_multiplier()))
}

/// Returns the tooltip productivity boost string for a ModularBees treat item, if applicable.
pub fn treat_tooltip(item_id: &str) -> Option<String> {
    if !matches!(
        item_id,
        ITEM_HONEY_JELLY | ITEM_ROYAL_TREAT | ITEM_ENDER_TREAT | ITEM_SOUL_TREAT
    ) {
        return None;
    }
    let f = lookup_treater_food(item_id)?;
    Some(format!("Productivity +{:.2}", f.boost - 1.0))
}

// ---------------------------------------------------------------------------
// 3x3x3 Multiblock Geometry & Validation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Facing {
    North,
    South,
    East,
    West,
}

impl Facing {
    pub const ALL: [Facing; 4] = [Self::North, Self::South, Self::East, Self::West];

    /// Unit step `(dx, dz)` pointing outward from the controller face.
    pub fn step(self) -> (i32, i32) {
        match self {
            Self::North => (0, -1),
            Self::South => (0, 1),
            Self::East => (1, 0),
            Self::West => (-1, 0),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
            Self::East => "east",
            Self::West => "west",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Self::North),
            "south" => Some(Self::South),
            "east" => Some(Self::East),
            "west" => Some(Self::West),
            _ => None,
        }
    }
}

/// Exact port of `TileModularBeehive.getPoses()` / `TileModularCentrifuge.getPoses()`.
///
/// The controller sits at the center of one horizontal face of a 3×3×3 cube,
/// extending 2 blocks back opposite `facing`, ±1 perpendicular, and ±1 vertically.
pub fn cube_positions(core: [i32; 3], facing: Facing) -> Vec<[i32; 3]> {
    let [cx, cy, cz] = core;
    let (sx, sz) = facing.step();
    let (min_x, max_x, min_z, max_z) = if sx != 0 {
        let a = cx - sx * 2;
        let b = cx;
        (a.min(b), a.max(b), cz - 1, cz + 1)
    } else {
        let a = cz - sz * 2;
        let b = cz;
        (cx - 1, cx + 1, a.min(b), a.max(b))
    };

    let mut out = Vec::with_capacity(27);
    for y in (cy - 1)..=(cy + 1) {
        for x in min_x..=max_x {
            for z in min_z..=max_z {
                out.push([x, y, z]);
            }
        }
    }
    out
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HiveComponents {
    pub alvearies: u32,
    pub feeders: u32,
    pub overclockers: u32,
    pub treaters: u32,
    pub dragon_hives: u32,
    pub stackers: u32,
    pub export_hatches: u32,
    pub me_export_hatches: u32,
    pub parts: u32,
}

impl HiveComponents {
    /// Stacker multiplier contribution (`1 + stackers * (config.stacker_multiplier - 1)` when >0).
    pub fn effective_stack_multiplier(&self, config: &MbConfig) -> u32 {
        if self.stackers == 0 {
            1
        } else {
            self.stackers.saturating_mul(config.stacker_multiplier)
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CentrifugeComponents {
    pub overclockers: u32,
    pub heaters: u32,
    pub gearboxes: u32,
    pub import_hatches: u32,
    pub export_hatches: u32,
    pub me_import_hatches: u32,
    pub me_export_hatches: u32,
    pub parts: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureError {
    InvalidBlock { pos: [i32; 3], found: String },
    MultipleHeaters { pos: [i32; 3] },
}

impl StructureError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidBlock { pos, found } => {
                format!(
                    "Invalid block at X: {}, Y: {}, Z: {} ({})",
                    pos[0], pos[1], pos[2], found
                )
            }
            Self::MultipleHeaters { .. } => {
                "Found multiple heaters in the same centrifuge".to_string()
            }
        }
    }
}

/// Validate a Modular Beehive 3×3×3 cube for one `facing`.
pub fn validate_hive<F>(core: [i32; 3], facing: Facing, mut block_at: F) -> Result<HiveComponents, StructureError>
where
    F: FnMut([i32; 3]) -> String,
{
    let mut comps = HiveComponents::default();
    for pos in cube_positions(core, facing) {
        if pos == core {
            continue;
        }
        let id = block_at(pos);
        if !is_hive_block(&id) {
            return Err(StructureError::InvalidBlock { pos, found: id });
        }
        match id.as_str() {
            BLOCK_BEEHIVE_ALVEARY => comps.alvearies += 1,
            BLOCK_BEEHIVE_FEEDER => comps.feeders += 1,
            BLOCK_BEEHIVE_OVERCLOCKER => comps.overclockers += 1,
            BLOCK_BEEHIVE_TREATER => comps.treaters += 1,
            BLOCK_BEEHIVE_DRAGON => comps.dragon_hives += 1,
            BLOCK_BEEHIVE_STACKER => comps.stackers += 1,
            BLOCK_BEEHIVE_EXPORT => comps.export_hatches += 1,
            BLOCK_ME_BEEHIVE_EXPORT => comps.me_export_hatches += 1,
            _ => comps.parts += 1,
        }
    }
    Ok(comps)
}

/// Validate a Modular Beehive against all 4 horizontal facings, picking the first valid one.
pub fn validate_hive_any_facing<F>(
    core: [i32; 3],
    mut block_at: F,
) -> Result<(Facing, HiveComponents), StructureError>
where
    F: FnMut([i32; 3]) -> String,
{
    let mut first_err = None;
    for facing in Facing::ALL {
        match validate_hive(core, facing, &mut block_at) {
            Ok(comps) => return Ok((facing, comps)),
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
        }
    }
    Err(first_err.unwrap())
}

/// Validate a Modular Centrifuge 3×3×3 cube for one `facing`.
/// Enforces the upstream rule: at most 1 `modular_centrifuge_heater`.
pub fn validate_centrifuge<F>(
    core: [i32; 3],
    facing: Facing,
    mut block_at: F,
) -> Result<CentrifugeComponents, StructureError>
where
    F: FnMut([i32; 3]) -> String,
{
    let mut comps = CentrifugeComponents::default();
    for pos in cube_positions(core, facing) {
        if pos == core {
            continue;
        }
        let id = block_at(pos);
        if !is_centrifuge_block(&id) {
            return Err(StructureError::InvalidBlock { pos, found: id });
        }
        match id.as_str() {
            BLOCK_CENTRIFUGE_OVERCLOCKER => comps.overclockers += 1,
            BLOCK_CENTRIFUGE_HEATER => {
                comps.heaters += 1;
                if comps.heaters > 1 {
                    return Err(StructureError::MultipleHeaters { pos });
                }
            }
            BLOCK_CENTRIFUGE_GEARBOX => comps.gearboxes += 1,
            BLOCK_CENTRIFUGE_IMPORT => comps.import_hatches += 1,
            BLOCK_CENTRIFUGE_EXPORT => comps.export_hatches += 1,
            BLOCK_ME_CENTRIFUGE_IMPORT => comps.me_import_hatches += 1,
            BLOCK_ME_CENTRIFUGE_EXPORT => comps.me_export_hatches += 1,
            _ => comps.parts += 1,
        }
    }
    Ok(comps)
}

/// Validate a Modular Centrifuge against all 4 horizontal facings.
pub fn validate_centrifuge_any_facing<F>(
    core: [i32; 3],
    mut block_at: F,
) -> Result<(Facing, CentrifugeComponents), StructureError>
where
    F: FnMut([i32; 3]) -> String,
{
    let mut best_err: Option<StructureError> = None;
    for facing in Facing::ALL {
        match validate_centrifuge(core, facing, &mut block_at) {
            Ok(comps) => return Ok((facing, comps)),
            Err(e) => {
                // Prioritize reporting MultipleHeaters if any facing had one.
                if matches!(e, StructureError::MultipleHeaters { .. }) || best_err.is_none() {
                    best_err = Some(e);
                }
            }
        }
    }
    Err(best_err.unwrap())
}

// ---------------------------------------------------------------------------
// Component & Multiblock State Machines
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct OverclockerState {
    pub electrode: Option<ElectrodeKind>,
    pub durability: u32,
    pub energy: u32,
}

impl Default for OverclockerState {
    fn default() -> Self {
        Self {
            electrode: None,
            durability: 0,
            energy: 0,
        }
    }
}

impl OverclockerState {
    pub fn insert_electrode(&mut self, kind: ElectrodeKind, remaining: Option<u32>) -> Option<(ElectrodeKind, u32)> {
        let prev = self.electrode.map(|k| (k, self.durability));
        self.electrode = Some(kind);
        self.durability = remaining.unwrap_or_else(|| kind.max_durability()).min(kind.max_durability());
        prev
    }

    pub fn add_energy(&mut self, amount: u32) -> u32 {
        let room = OVERCLOCKER_ENERGY_CAPACITY.saturating_sub(self.energy);
        let accepted = amount.min(room);
        self.energy += accepted;
        accepted
    }

    /// Mirrors `TileMBOverclocker.getBoostAndConsume(active_count)`.
    pub fn get_boost_and_consume(&mut self, active_count: u32, config: &MbConfig) -> f32 {
        if active_count == 0 {
            return 0.0;
        }
        let Some(kind) = self.electrode else { return 0.0 };
        let bonus = kind.speed_bonus();
        if bonus <= 0.0 {
            return 0.0;
        }
        let cost = overclocker_fe_cost(active_count, config);
        if self.energy < cost {
            return 0.0;
        }
        self.energy -= cost;
        let dmg = overclocker_electrode_damage(active_count);
        if dmg >= self.durability {
            self.electrode = None;
            self.durability = 0;
        } else {
            self.durability -= dmg;
        }
        bonus
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TreaterState {
    pub slots: Vec<(&'static str, u32)>,
    pub byproducts: BTreeMap<&'static str, u32>,
}

impl Default for TreaterState {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            byproducts: BTreeMap::new(),
        }
    }
}

impl TreaterState {
    /// Insert food item if it matches one of the 8 `modularbees:treater_food` recipes.
    pub fn add_food(&mut self, item_id: &str, count: u32) -> bool {
        let Some(food) = lookup_treater_food(item_id) else {
            return false;
        };
        if count == 0 {
            return false;
        }
        if let Some((_, existing)) = self.slots.iter_mut().find(|(id, _)| *id == food.item_id) {
            *existing = existing.saturating_add(count);
            return true;
        }
        if self.slots.len() >= TREATER_FOOD_SLOTS {
            return false;
        }
        self.slots.push((food.item_id, count));
        true
    }

    pub fn peek_boost(&self) -> f32 {
        self.slots
            .iter()
            .filter_map(|(id, c)| if *c > 0 { lookup_treater_food(id) } else { None })
            .map(|f| f.boost - 1.0)
            .next()
            .unwrap_or(0.0)
    }

    /// Consume 1 unit of the first available treater food and return its additive boost (`boost - 1.0`).
    pub fn consume_boost(&mut self) -> f32 {
        self.consume_boost_for_bees(1)
    }

    /// Exact port of `TileBeehiveTreater.getBoostAndConsume(int bees)`.
    ///
    /// Consumes up to `bees` units of the first available treater food, produces
    /// `consumed` byproducts (e.g., glass bottles or buckets), and returns the
    /// proportional additive boost `(boost - 1.0) * (consumed / bees)`.
    pub fn consume_boost_for_bees(&mut self, bees: u32) -> f32 {
        if bees == 0 {
            return 0.0;
        }
        let Some(idx) = self.slots.iter().position(|(_, c)| *c > 0) else {
            return 0.0;
        };
        let (id, count) = self.slots[idx];
        let Some(food) = lookup_treater_food(id) else {
            return 0.0;
        };
        let consumed = count.min(bees);
        if count <= consumed {
            self.slots.remove(idx);
        } else {
            self.slots[idx].1 -= consumed;
        }
        if let Some(by) = food.byproduct {
            *self.byproducts.entry(by).or_insert(0) += consumed;
        }
        let bonus = (food.boost - 1.0).max(0.0);
        if consumed == bees {
            bonus
        } else {
            bonus * (consumed as f32 / bees as f32)
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GearboxState {
    pub wax: u32,
}

impl GearboxState {
    pub fn add_wax(&mut self, amount: u32) -> u32 {
        let room = GEARBOX_MAX_WAX.saturating_sub(self.wax);
        let accepted = amount.min(room);
        self.wax += accepted;
        accepted
    }

    /// Mirrors `TileCentrifugeGearbox.getBoostAndConsume()`.
    pub fn get_boost_and_consume(&mut self, config: &MbConfig) -> f32 {
        if self.wax >= config.gearbox_wax {
            self.wax -= config.gearbox_wax;
            config.gearbox_boost
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeaterState {
    pub energy: u32,
}

impl HeaterState {
    pub fn add_energy(&mut self, amount: u32) -> u32 {
        let room = HEATER_ENERGY_CAPACITY.saturating_sub(self.energy);
        let accepted = amount.min(room);
        self.energy += accepted;
        accepted
    }

    pub fn try_heat(&mut self, active_count: u32, config: &MbConfig) -> bool {
        let cost = active_count.saturating_mul(config.pb_centrifuge_power_use);
        if self.energy >= cost {
            self.energy -= cost;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HiveState {
    pub facing: Facing,
    pub components: HiveComponents,
    pub honey_mb: u32,
    pub dragon_breath_mb: u32,
    pub process: f32,
    pub waiting_ticks: u32,
    pub tick_speed: f32,
    pub upgrade_multiplier: f32,
    pub gene_drop_chance: f32,
    pub bee_count: u32,
    pub dragon_bee_count: u32,
    pub completed_cycles: u64,
}

impl HiveState {
    pub fn new(facing: Facing, components: HiveComponents, config: &MbConfig) -> Self {
        Self {
            facing,
            components,
            honey_mb: 0,
            dragon_breath_mb: 0,
            process: 0.0,
            waiting_ticks: config.hive_waiting_ticks_full(),
            tick_speed: 1.0,
            upgrade_multiplier: 1.0,
            gene_drop_chance: 0.0,
            bee_count: 1,
            dragon_bee_count: 0,
            completed_cycles: 0,
        }
    }

    /// Compute speed multiplier for a tick (1.0 + sum of active overclocker bonuses).
    pub fn compute_speed(&self, overclocker_bonuses: &[f32]) -> f32 {
        let bonus: f32 = overclocker_bonuses.iter().copied().filter(|b| *b > 0.0).sum();
        (1.0 + bonus).max(1.0)
    }

    /// Advance the hive by one tick. Returns `true` if a production cycle completed.
    pub fn tick(&mut self, speed_multiplier: f32, treat_bonus: f32, config: &MbConfig) -> bool {
        let mult = speed_multiplier.max(1.0);
        self.process += mult * self.tick_speed;
        if self.process < self.waiting_ticks as f32 {
            return false;
        }
        self.process = 0.0;
        self.waiting_ticks = config.hive_waiting_ticks_half();
        self.completed_cycles += 1;

        let prod_mult = (1.0 + treat_bonus.max(0.0)) * self.upgrade_multiplier.max(1.0);
        let honey_gain = (config.honey_produce_base as f32 * prod_mult * self.bee_count.max(1) as f32) as u32;
        self.honey_mb = (self.honey_mb + honey_gain).min(HIVE_HONEY_TANK_MB);

        if self.components.dragon_hives > 0 && self.dragon_bee_count > 0 {
            let db_gain = (config.dragon_breath_produce_base as f32
                * prod_mult
                * self.dragon_bee_count as f32) as u32;
            self.dragon_breath_mb = self.dragon_breath_mb.saturating_add(db_gain);
        }
        true
    }

    /// Fill one glass bottle (250 mB) from the hive's honey tank.
    pub fn fill_bottle(&mut self) -> bool {
        if self.honey_mb >= HIVE_BOTTLE_FILL_MB {
            self.honey_mb -= HIVE_BOTTLE_FILL_MB;
            true
        } else {
            false
        }
    }

    /// Fill one empty bucket (1000 mB) from the hive's honey tank.
    pub fn fill_bucket(&mut self) -> bool {
        if self.honey_mb >= HIVE_BUCKET_FILL_MB {
            self.honey_mb -= HIVE_BUCKET_FILL_MB;
            true
        } else {
            false
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "Hive [{}] formed | Alvearies:{} Feeders:{} Overclockers:{} Treaters:{} Dragon:{} Stackers:{} | Honey:{}/{}mB | Progress:{:.0}/{} | Cycles:{}",
            self.facing.name(),
            self.components.alvearies,
            self.components.feeders,
            self.components.overclockers,
            self.components.treaters,
            self.components.dragon_hives,
            self.components.stackers,
            self.honey_mb,
            HIVE_HONEY_TANK_MB,
            self.process,
            self.waiting_ticks,
            self.completed_cycles
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CentrifugeState {
    pub facing: Facing,
    pub components: CentrifugeComponents,
    pub process: f32,
    pub waiting_ticks: u32,
    pub tick_speed: f32,
    pub combs_queued: u32,
    pub wax_produced: u32,
    pub honey_mb: u32,
    pub completed_cycles: u64,
}

impl CentrifugeState {
    pub fn new(facing: Facing, components: CentrifugeComponents, config: &MbConfig) -> Self {
        Self {
            facing,
            components,
            process: 0.0,
            waiting_ticks: config.pb_centrifuge_time,
            tick_speed: 1.0,
            combs_queued: 0,
            wax_produced: 0,
            honey_mb: 0,
            completed_cycles: 0,
        }
    }

    /// Advance the centrifuge by one tick.
    /// Mirrors `TileModularCentrifuge.logicTick`:
    /// - if a heater is present and unpowered (`!heated`), the centrifuge stalls
    /// - active heater sets base speed to `HEATER_SPEED_MULTIPLIER` (3.0×), then
    ///   overclockers add their bonus (`power - 1.0`)
    /// - gearbox bonus is additive on top of `1.0` (`1.0 + bonus`, default 2.5×
    ///   for one active gearbox) and is applied/consumed ONLY on cycle finish.
    pub fn tick(
        &mut self,
        heated: bool,
        overclocker_bonus: f32,
        gearbox_bonus: f32,
        config: &MbConfig,
    ) -> bool {
        self.tick_with_gearbox(heated, overclocker_bonus, config, || gearbox_bonus)
    }

    /// Advance the centrifuge by one tick, invoking `consume_gearbox_bonus` ONLY
    /// when a processing cycle finishes (matching `TileModularCentrifuge.logicTick`
    /// offsets 608-709 so gearbox wax is consumed once per cycle, not per tick).
    pub fn tick_with_gearbox(
        &mut self,
        heated: bool,
        overclocker_bonus: f32,
        _config: &MbConfig,
        consume_gearbox_bonus: impl FnOnce() -> f32,
    ) -> bool {
        if self.combs_queued == 0 {
            return false;
        }
        let mut mult = 1.0_f32;
        if self.components.heaters > 0 {
            if !heated {
                return false;
            }
            mult *= HEATER_SPEED_MULTIPLIER;
        }
        mult = (mult + overclocker_bonus.max(0.0)).max(1.0);
        self.process += mult * self.tick_speed;
        if self.process < self.waiting_ticks as f32 {
            return false;
        }
        self.process = 0.0;
        self.combs_queued -= 1;
        self.completed_cycles += 1;

        let out_mult = (1.0 + consume_gearbox_bonus().max(0.0)).max(1.0);
        self.wax_produced = self.wax_produced.saturating_add((1.0 * out_mult).round() as u32);
        self.honey_mb = self.honey_mb.saturating_add((50.0 * out_mult).round() as u32);
        true
    }

    pub fn summary(&self) -> String {
        format!(
            "Centrifuge [{}] formed | Overclockers:{} Heaters:{} Gearboxes:{} In:{} Out:{} | Combs:{} Wax:{} Honey:{}mB | Progress:{:.0}/{} | Cycles:{}",
            self.facing.name(),
            self.components.overclockers,
            self.components.heaters,
            self.components.gearboxes,
            self.components.import_hatches + self.components.me_import_hatches,
            self.components.export_hatches + self.components.me_export_hatches,
            self.combs_queued,
            self.wax_produced,
            self.honey_mb,
            self.process,
            self.waiting_ticks,
            self.completed_cycles
        )
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BeeExtractorState {
    pub energy: u32,
    pub progress: u32,
    pub queued: u32,
    pub extracted: u64,
}

impl BeeExtractorState {
    pub fn add_energy(&mut self, amount: u32) -> u32 {
        let room = BEE_EXTRACTOR_ENERGY_CAPACITY.saturating_sub(self.energy);
        let accepted = amount.min(room);
        self.energy += accepted;
        accepted
    }

    /// Mirrors `TileBeeExtractor`: 100 ticks at 500 FE/t by default.
    pub fn tick(&mut self, config: &MbConfig) -> bool {
        if self.queued == 0 {
            self.progress = 0;
            return false;
        }
        if self.energy < config.bee_extractor_power_usage {
            return false;
        }
        self.energy -= config.bee_extractor_power_usage;
        self.progress += 1;
        if self.progress >= config.bee_extractor_time {
            self.progress = 0;
            self.queued -= 1;
            self.extracted += 1;
            true
        } else {
            false
        }
    }
}

/// World-level deterministic registry of ModularBees machines, keyed by `(dimension, pos)`.
#[derive(Debug, Default)]
pub struct WorldMachines {
    pub config: MbConfig,
    pub hives: BTreeMap<(String, [i32; 3]), HiveState>,
    pub centrifuges: BTreeMap<(String, [i32; 3]), CentrifugeState>,
    pub overclockers: BTreeMap<(String, [i32; 3]), OverclockerState>,
    pub treaters: BTreeMap<(String, [i32; 3]), TreaterState>,
    pub gearboxes: BTreeMap<(String, [i32; 3]), GearboxState>,
    pub heaters: BTreeMap<(String, [i32; 3]), HeaterState>,
    pub extractors: BTreeMap<(String, [i32; 3]), BeeExtractorState>,
}

impl WorldMachines {
    /// Advance all formed hives, centrifuges, and extractors by one server tick.
    pub fn tick_all(&mut self) -> (u32, u32, u32) {
        let mut hive_done = 0;
        let mut cent_done = 0;
        let mut ext_done = 0;

        for ((dim, core), hive) in self.hives.iter_mut() {
            let mut oc_bonuses = Vec::new();
            let mut treat_bonus = 0.0_f32;
            let active = hive.bee_count.max(1);
            for pos in cube_positions(*core, hive.facing) {
                if let Some(oc) = self.overclockers.get_mut(&(dim.clone(), pos)) {
                    let b = oc.get_boost_and_consume(active, &self.config);
                    if b > 0.0 {
                        oc_bonuses.push(b);
                    }
                }
                if let Some(tr) = self.treaters.get(&(dim.clone(), pos)) {
                    treat_bonus += tr.peek_boost();
                }
            }
            let speed = hive.compute_speed(&oc_bonuses);
            if hive.tick(speed, treat_bonus, &self.config) {
                hive_done += 1;
                if treat_bonus > 0.0 {
                    for pos in cube_positions(*core, hive.facing) {
                        if let Some(tr) = self.treaters.get_mut(&(dim.clone(), pos)) {
                            let _ = tr.consume_boost_for_bees(active);
                        }
                    }
                }
            }
        }

        for ((dim, core), cent) in self.centrifuges.iter_mut() {
            if cent.combs_queued == 0 {
                continue;
            }
            let positions = cube_positions(*core, cent.facing);
            let mut heated = false;
            if cent.components.heaters > 0 {
                for pos in &positions {
                    if let Some(h) = self.heaters.get_mut(&(dim.clone(), *pos)) {
                        if h.try_heat(1, &self.config) {
                            heated = true;
                        }
                        break;
                    }
                }
                if !heated {
                    continue;
                }
            }
            let mut oc_bonus = 0.0_f32;
            for pos in &positions {
                if let Some(oc) = self.overclockers.get_mut(&(dim.clone(), *pos)) {
                    oc_bonus += oc.get_boost_and_consume(1, &self.config);
                }
            }
            let cfg = self.config;
            let gearboxes = &mut self.gearboxes;
            if cent.tick_with_gearbox(heated, oc_bonus, &cfg, || {
                let mut total_bonus = 0.0_f32;
                for pos in &positions {
                    if let Some(gb) = gearboxes.get_mut(&(dim.clone(), *pos)) {
                        total_bonus += gb.get_boost_and_consume(&cfg);
                    }
                }
                total_bonus
            }) {
                cent_done += 1;
            }
        }

        for ext in self.extractors.values_mut() {
            if ext.tick(&self.config) {
                ext_done += 1;
            }
        }

        (hive_done, cent_done, ext_done)
    }
}
