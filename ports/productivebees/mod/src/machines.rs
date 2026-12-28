//! Pure-Rust state machines for Productive Bees machines, hives, upgrades, and items.
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.

use super::genetics::{config, BeeGenome, GeneSample};

/// All supported Productive Bees / ProductiveLib upgrade items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UpgradeKind {
    ProductivityAlpha,
    ProductivityBeta,
    ProductivityGamma,
    ProductivityOmega,
    Time,
    Time2,
    Simulator,
    Block,
    Range,
    Child,
    Adult,
    Stability,
    GeneSampler,
    AntiTeleport,
    EntityFilter,
    PollenSieve,
    Biome,
}

impl UpgradeKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::ProductivityAlpha => "productivebees:upgrade_productivity",
            Self::ProductivityBeta => "productivebees:upgrade_productivity_2",
            Self::ProductivityGamma => "productivebees:upgrade_productivity_3",
            Self::ProductivityOmega => "productivebees:upgrade_productivity_4",
            Self::Time => "productivebees:upgrade_time",
            Self::Time2 => "productivebees:upgrade_time_2",
            Self::Simulator => "productivebees:upgrade_simulator",
            Self::Block => "productivebees:upgrade_block",
            Self::Range => "productivebees:upgrade_range",
            Self::Child => "productivebees:upgrade_child",
            Self::Adult => "productivebees:upgrade_adult",
            Self::Stability => "productivebees:upgrade_stability",
            Self::GeneSampler => "productivebees:upgrade_gene_sampler",
            Self::AntiTeleport => "productivebees:upgrade_anti_teleport",
            Self::EntityFilter => "productivebees:upgrade_entity_filter",
            Self::PollenSieve => "productivebees:upgrade_pollen_sieve",
            Self::Biome => "productivebees:upgrade_biome",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        let short = id.strip_prefix("productivebees:").unwrap_or(id);
        match short {
            "upgrade_productivity" => Some(Self::ProductivityAlpha),
            "upgrade_productivity_2" => Some(Self::ProductivityBeta),
            "upgrade_productivity_3" => Some(Self::ProductivityGamma),
            "upgrade_productivity_4" => Some(Self::ProductivityOmega),
            "upgrade_time" => Some(Self::Time),
            "upgrade_time_2" => Some(Self::Time2),
            "upgrade_simulator" => Some(Self::Simulator),
            "upgrade_block" => Some(Self::Block),
            "upgrade_range" => Some(Self::Range),
            "upgrade_child" => Some(Self::Child),
            "upgrade_adult" => Some(Self::Adult),
            "upgrade_stability" => Some(Self::Stability),
            "upgrade_gene_sampler" => Some(Self::GeneSampler),
            "upgrade_anti_teleport" => Some(Self::AntiTeleport),
            "upgrade_entity_filter" => Some(Self::EntityFilter),
            "upgrade_pollen_sieve" => Some(Self::PollenSieve),
            "upgrade_biome" => Some(Self::Biome),
            _ => None,
        }
    }

    /// Human-readable tooltip summary for this upgrade.
    pub fn description(self) -> &'static str {
        match self {
            Self::ProductivityAlpha => "+20% hive output | Centrifuge batch +4",
            Self::ProductivityBeta => "+50% hive output | Centrifuge batch +8",
            Self::ProductivityGamma => "+100% hive output + Simulator | Centrifuge batch +16",
            Self::ProductivityOmega => "+160% hive output + Simulator + Block | Centrifuge batch +32",
            Self::Time => "-15% hive/machine processing time",
            Self::Time2 => "-30% hive/machine processing time (2x Speed)",
            Self::Simulator => "Simulates bee trips inside the hive",
            Self::Block => "Outputs comb blocks instead of combs",
            Self::Range => "Expands hive / catcher work radius",
            Self::Child => "5% chance to spawn a baby bee per hive visit",
            Self::Adult => "Accelerates baby bee growth in hive",
            Self::Stability => "+15% non-guaranteed centrifuge output chance",
            Self::GeneSampler => "5% chance to sample a gene from visiting bees",
            Self::AntiTeleport => "Prevents teleporting bees from leaving",
            Self::EntityFilter => "Filters centrifuge combs by bee species",
            Self::PollenSieve => "Increases pollen collection yield",
            Self::Biome => "Emulates biome conditions for bees",
        }
    }
}

/// Count occurrences of an upgrade kind inside a slice.
pub fn count_upgrade(upgrades: &[UpgradeKind], kind: UpgradeKind) -> u32 {
    upgrades.iter().filter(|&&u| u == kind).count() as u32
}

/// Exact hive time modifier matching `AdvancedBeehiveBlockEntity::getTimeInHive`.
/// Returns ticks a bee spends in the hive (clamped to >= 20 ticks).
pub fn hive_time_in_hive(base_ticks: u32, upgrades: &[UpgradeKind]) -> u32 {
    let time_count = count_upgrade(upgrades, UpgradeKind::Time)
        + count_upgrade(upgrades, UpgradeKind::Time2) * 2;
    let factor = (1.0_f64 - config::UPGRADE_TIME_BONUS * f64::from(time_count)).max(0.0);
    let ticks = (f64::from(base_ticks) * factor).round() as u32;
    ticks.max(20)
}

/// Exact hive productivity multiplier from installed Alpha/Beta/Gamma/Omega upgrades.
/// Stacking follows Productive Bees: multiplicative bonus across upgrade counts.
pub fn hive_productivity_multiplier(upgrades: &[UpgradeKind]) -> f64 {
    let a = count_upgrade(upgrades, UpgradeKind::ProductivityAlpha);
    let b = count_upgrade(upgrades, UpgradeKind::ProductivityBeta);
    let g = count_upgrade(upgrades, UpgradeKind::ProductivityGamma);
    let o = count_upgrade(upgrades, UpgradeKind::ProductivityOmega);
    let mut mult = 1.0_f64;
    if a > 0 {
        mult *= 1.0 + (config::UPGRADE_PRODUCTIVITY_MULT[0] - 1.0) * f64::from(a);
    }
    if b > 0 {
        mult *= 1.0 + (config::UPGRADE_PRODUCTIVITY_MULT[1] - 1.0) * f64::from(b);
    }
    if g > 0 {
        mult *= 1.0 + (config::UPGRADE_PRODUCTIVITY_MULT[2] - 1.0) * f64::from(g);
    }
    if o > 0 {
        mult *= 1.0 + (config::UPGRADE_PRODUCTIVITY_MULT[3] - 1.0) * f64::from(o);
    }
    mult
}

/// Total comb yield for a single delivery given upgrades and the bee's productivity trait.
pub fn hive_comb_output(base_count: u32, upgrades: &[UpgradeKind], gene_bonus: u32) -> u32 {
    let raw = f64::from(base_count + gene_bonus) * hive_productivity_multiplier(upgrades);
    raw.floor().max(1.0) as u32
}

/// Whether the hive simulates trips without bees physically leaving.
pub fn hive_has_simulator(upgrades: &[UpgradeKind]) -> bool {
    count_upgrade(upgrades, UpgradeKind::Simulator) > 0
        || count_upgrade(upgrades, UpgradeKind::ProductivityGamma) > 0
        || count_upgrade(upgrades, UpgradeKind::ProductivityOmega) > 0
}

/// Whether the hive compresses outputs into comb blocks.
pub fn hive_is_block_mode(upgrades: &[UpgradeKind]) -> bool {
    count_upgrade(upgrades, UpgradeKind::Block) > 0
        || count_upgrade(upgrades, UpgradeKind::ProductivityOmega) > 0
}

/// Maximum number of bee occupants in an Advanced Beehive.
pub const fn hive_capacity(expanded: bool) -> usize {
    if expanded { 5 } else { 3 }
}

/// Maximum upgrade slots in an Advanced Beehive or machine.
pub const MAX_UPGRADE_SLOTS: usize = 4;

/// A bee stored inside a hive or bee cage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeeOccupant {
    pub species: String,
    pub genome: BeeGenome,
    pub is_baby: bool,
    pub ticks_in_hive: u32,
}

impl BeeOccupant {
    pub fn new(species: impl Into<String>, genome: BeeGenome) -> Self {
        Self {
            species: species.into(),
            genome,
            is_baby: false,
            ticks_in_hive: 0,
        }
    }
}

/// Result produced when an occupant completes a hive cycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HiveCycleOutput {
    pub species: String,
    pub comb_count: u32,
    pub as_block: bool,
    pub produced_dragon_breath: bool,
    pub sampled_gene: Option<GeneSample>,
    pub spawned_baby: bool,
}

/// Server-side state of an Advanced Beehive (or Dragon Egg Hive / Bamboo Hive).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HiveState {
    pub expanded: bool,
    pub is_dragon_egg_hive: bool,
    pub honey_level: u8,
    pub occupants: Vec<BeeOccupant>,
    pub upgrades: Vec<UpgradeKind>,
    pub stored_combs: u32,
    pub special_tick_counter: u32,
}

impl Default for HiveState {
    fn default() -> Self {
        Self {
            expanded: false,
            is_dragon_egg_hive: false,
            honey_level: 0,
            occupants: Vec::new(),
            upgrades: Vec::new(),
            stored_combs: 0,
            special_tick_counter: 0,
        }
    }
}

impl HiveState {
    pub fn new(expanded: bool, is_dragon_egg_hive: bool) -> Self {
        Self {
            expanded,
            is_dragon_egg_hive,
            ..Self::default()
        }
    }

    pub fn capacity(&self) -> usize {
        hive_capacity(self.expanded)
    }

    pub fn add_bee(&mut self, bee: BeeOccupant) -> bool {
        if self.occupants.len() >= self.capacity() {
            return false;
        }
        self.occupants.push(bee);
        true
    }

    pub fn pop_bee(&mut self) -> Option<BeeOccupant> {
        self.occupants.pop()
    }

    pub fn install_upgrade(&mut self, upg: UpgradeKind) -> bool {
        if self.upgrades.len() >= MAX_UPGRADE_SLOTS {
            return false;
        }
        self.upgrades.push(upg);
        true
    }

    pub fn remove_upgrade(&mut self) -> Option<UpgradeKind> {
        self.upgrades.pop()
    }

    /// Advance the hive by `ticks` ticks. Returns completed cycle outputs.
    pub fn tick(&mut self, ticks: u32, is_night: bool, raining: bool, thundering: bool, seed: u64) -> Vec<HiveCycleOutput> {
        let mut outputs = Vec::new();
        let required = hive_time_in_hive(config::TIME_IN_HIVE, &self.upgrades);
        let as_block = hive_is_block_mode(&self.upgrades);
        let sampler_count = count_upgrade(&self.upgrades, UpgradeKind::GeneSampler);
        let baby_count = count_upgrade(&self.upgrades, UpgradeKind::Child);

        self.special_tick_counter = self.special_tick_counter.saturating_add(ticks);

        for (idx, bee) in self.occupants.iter_mut().enumerate() {
            if !bee.genome.can_work(is_night, raining, thundering) {
                continue;
            }
            bee.ticks_in_hive = bee.ticks_in_hive.saturating_add(ticks);
            if bee.ticks_in_hive >= required {
                bee.ticks_in_hive -= required;
                let base = if bee.is_baby { 0 } else { 1 };
                let yield_count = if base == 0 {
                    0
                } else {
                    hive_comb_output(base, &self.upgrades, bee.genome.productivity.comb_bonus())
                };
                if yield_count > 0 {
                    self.stored_combs = self.stored_combs.saturating_add(yield_count);
                    self.honey_level = (self.honey_level + 1).min(5);
                }
                let h = seed.wrapping_add(idx as u64).wrapping_mul(6364136223846793005).wrapping_add(1);
                let sampled_gene = if sampler_count > 0
                    && ((h >> 16) % 100) < (f64::from(sampler_count) * config::UPGRADE_SAMPLER_CHANCE * 100.0) as u64
                {
                    Some(GeneSample::new(
                        "productivity",
                        bee.genome.productivity.name(),
                        config::TYPE_GENE_PURITY_AVG,
                    ))
                } else {
                    None
                };
                let spawned_baby = baby_count > 0
                    && ((h >> 24) % 100) < (f64::from(baby_count) * config::UPGRADE_BREEDING_CHANCE * 100.0) as u64;
                let produced_dragon_breath = self.is_dragon_egg_hive && bee.species == "draconic";
                outputs.push(HiveCycleOutput {
                    species: bee.species.clone(),
                    comb_count: yield_count,
                    as_block,
                    produced_dragon_breath,
                    sampled_gene,
                    spawned_baby,
                });
            }
        }
        outputs
    }
}

/// Centrifuge machine tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CentrifugeTier {
    /// Manual / unpowered centrifuge (300 ticks base, 0 FE/t).
    Standard,
    /// Powered centrifuge (100 ticks base, 10 FE/t).
    Powered,
    /// Heated centrifuge (100 ticks base, processes comb blocks directly, higher FE).
    Heated,
}

impl CentrifugeTier {
    pub const fn base_ticks(self) -> u32 {
        match self {
            Self::Standard => config::CENTRIFUGE_PROCESSING_TIME,
            Self::Powered | Self::Heated => config::CENTRIFUGE_POWERED_PROCESSING_TIME,
        }
    }

    pub const fn fe_per_tick(self) -> u32 {
        match self {
            Self::Standard => 0,
            Self::Powered => config::CENTRIFUGE_POWER_USE,
            Self::Heated => config::CENTRIFUGE_POWER_USE * 2,
        }
    }
}

/// Exact centrifuge processing time modifier matching `CentrifugeBlockEntity::getProcessingTimeModifier`.
pub fn centrifuge_processing_time(tier: CentrifugeTier, upgrades: &[UpgradeKind]) -> u32 {
    let time_count = count_upgrade(upgrades, UpgradeKind::Time)
        + count_upgrade(upgrades, UpgradeKind::Time2) * 2;
    let mod_factor = (1.0_f64 - config::UPGRADE_TIME_BONUS * f64::from(time_count)).max(0.05);
    let ticks = (f64::from(tier.base_ticks()) * mod_factor).floor() as u32;
    ticks.max(5)
}

/// Exact centrifuge stack batch size per cycle (`1 + 4*alpha + 8*beta + 16*gamma + 32*omega`).
pub fn centrifuge_batch_size(upgrades: &[UpgradeKind]) -> u32 {
    1 + count_upgrade(upgrades, UpgradeKind::ProductivityAlpha) * 4
        + count_upgrade(upgrades, UpgradeKind::ProductivityBeta) * 8
        + count_upgrade(upgrades, UpgradeKind::ProductivityGamma) * 16
        + count_upgrade(upgrades, UpgradeKind::ProductivityOmega) * 32
}

/// Adjusted centrifuge drop probability after stability upgrades (clamped `0.0..=1.0`).
pub fn centrifuge_output_chance(base_chance: f64, upgrades: &[UpgradeKind]) -> f64 {
    let stab = count_upgrade(upgrades, UpgradeKind::Stability);
    (base_chance + f64::from(stab) * config::UPGRADE_STABILITY_BONUS).clamp(0.0, 1.0)
}

/// Server-side state of a Centrifuge / Powered Centrifuge / Heated Centrifuge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CentrifugeState {
    pub tier: CentrifugeTier,
    pub progress: u32,
    pub energy_fe: u32,
    pub energy_capacity: u32,
    pub honey_mb: u32,
    pub honey_capacity: u32,
    pub input_count: u32,
    pub upgrades: Vec<UpgradeKind>,
}

impl CentrifugeState {
    pub fn new(tier: CentrifugeTier) -> Self {
        Self {
            tier,
            progress: 0,
            energy_fe: 0,
            energy_capacity: match tier {
                CentrifugeTier::Standard => 0,
                CentrifugeTier::Powered => 10_000,
                CentrifugeTier::Heated => 20_000,
            },
            honey_mb: 0,
            honey_capacity: 10_000,
            input_count: 0,
            upgrades: Vec::new(),
        }
    }

    /// Advance processing by `ticks`. Returns number of combs processed on completion.
    pub fn tick(&mut self, ticks: u32) -> u32 {
        if self.input_count == 0 {
            self.progress = 0;
            return 0;
        }
        let fe_needed = self.tier.fe_per_tick().saturating_mul(ticks);
        if self.tier != CentrifugeTier::Standard {
            if self.energy_fe < fe_needed {
                return 0;
            }
            self.energy_fe -= fe_needed;
        }
        let target = centrifuge_processing_time(self.tier, &self.upgrades);
        self.progress = self.progress.saturating_add(ticks);
        if self.progress >= target {
            self.progress -= target;
            let batch = centrifuge_batch_size(&self.upgrades).min(self.input_count);
            self.input_count -= batch;
            let honey_per = if self.tier == CentrifugeTier::Heated { 200 } else { 50 };
            self.honey_mb = (self.honey_mb + batch * honey_per).min(self.honey_capacity);
            batch
        } else {
            0
        }
    }
}

/// Server-side state of a Breeding Chamber.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreedingChamberState {
    pub parent1: Option<String>,
    pub parent2: Option<String>,
    pub treats: u32,
    pub empty_cages: u32,
    pub progress: u32,
    pub energy_fe: u32,
    pub energy_capacity: u32,
    pub upgrades: Vec<UpgradeKind>,
}

impl Default for BreedingChamberState {
    fn default() -> Self {
        Self {
            parent1: None,
            parent2: None,
            treats: 0,
            empty_cages: 0,
            progress: 0,
            energy_fe: 0,
            energy_capacity: 10_000,
            upgrades: Vec::new(),
        }
    }
}

impl BreedingChamberState {
    pub fn processing_time(&self) -> u32 {
        hive_time_in_hive(config::BREEDING_CHAMBER_PROCESSING_TIME, &self.upgrades)
    }

    /// Returns true when a breeding cycle completes.
    pub fn tick(&mut self, ticks: u32) -> bool {
        if self.parent1.is_none() || self.parent2.is_none() || self.treats == 0 || self.empty_cages == 0 {
            self.progress = 0;
            return false;
        }
        let fe_need = config::BREEDING_CHAMBER_POWER_USE.saturating_mul(ticks);
        if self.energy_fe < fe_need {
            return false;
        }
        self.energy_fe -= fe_need;
        let target = self.processing_time();
        self.progress = self.progress.saturating_add(ticks);
        if self.progress >= target {
            self.progress -= target;
            self.treats -= 1;
            self.empty_cages -= 1;
            true
        } else {
            false
        }
    }
}

/// Server-side state of a BaBee Incubator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncubatorState {
    pub has_baby_bee: bool,
    pub treats: u32,
    pub progress: u32,
    pub energy_fe: u32,
    pub energy_capacity: u32,
    pub upgrades: Vec<UpgradeKind>,
}

impl Default for IncubatorState {
    fn default() -> Self {
        Self {
            has_baby_bee: false,
            treats: 0,
            progress: 0,
            energy_fe: 0,
            energy_capacity: 10_000,
            upgrades: Vec::new(),
        }
    }
}

impl IncubatorState {
    pub fn processing_time(&self) -> u32 {
        hive_time_in_hive(config::INCUBATOR_PROCESSING_TIME, &self.upgrades)
    }

    /// Returns true when incubation finishes and consumes `INCUBATOR_TREAT_USE` (20) treats.
    pub fn tick(&mut self, ticks: u32) -> bool {
        if !self.has_baby_bee || self.treats < config::INCUBATOR_TREAT_USE {
            self.progress = 0;
            return false;
        }
        let fe_need = config::INCUBATOR_POWER_USE.saturating_mul(ticks);
        if self.energy_fe < fe_need {
            return false;
        }
        self.energy_fe -= fe_need;
        let target = self.processing_time();
        self.progress = self.progress.saturating_add(ticks);
        if self.progress >= target {
            self.progress -= target;
            self.treats -= config::INCUBATOR_TREAT_USE;
            self.has_baby_bee = false;
            true
        } else {
            false
        }
    }
}

/// Server-side state of a Honey Generator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoneyGeneratorState {
    pub honey_mb: u32,
    pub honey_capacity: u32,
    pub energy_fe: u32,
    pub energy_capacity: u32,
    pub upgrades: Vec<UpgradeKind>,
}

impl Default for HoneyGeneratorState {
    fn default() -> Self {
        Self {
            honey_mb: 0,
            honey_capacity: 10_000,
            energy_fe: 0,
            energy_capacity: 100_000,
            upgrades: Vec::new(),
        }
    }
}

impl HoneyGeneratorState {
    /// FE produced per tick (scaled up by speed upgrades).
    pub fn fe_per_tick(&self) -> u32 {
        let speed = count_upgrade(&self.upgrades, UpgradeKind::Time)
            + count_upgrade(&self.upgrades, UpgradeKind::Time2) * 2;
        let mult = 1.0 + f64::from(speed) * config::UPGRADE_TIME_BONUS;
        (f64::from(config::GENERATOR_POWER_GEN) * mult).round() as u32
    }

    /// Honey (mB) consumed per tick (reduced by productivity upgrades).
    pub fn honey_per_tick(&self) -> u32 {
        let prod = count_upgrade(&self.upgrades, UpgradeKind::ProductivityAlpha)
            + count_upgrade(&self.upgrades, UpgradeKind::ProductivityBeta) * 2;
        let mult = (1.0 - f64::from(prod) * 0.1).max(0.25);
        (f64::from(config::GENERATOR_HONEY_USE) * mult).round().max(1.0) as u32
    }

    /// Run generator for `ticks`. Returns actual FE generated.
    pub fn tick(&mut self, ticks: u32) -> u32 {
        if self.energy_fe >= self.energy_capacity {
            return 0;
        }
        let consume = self.honey_per_tick().saturating_mul(ticks);
        if self.honey_mb < consume {
            return 0;
        }
        let produce = self.fe_per_tick().saturating_mul(ticks);
        let room = self.energy_capacity - self.energy_fe;
        let added = produce.min(room);
        self.energy_fe += added;
        self.honey_mb -= consume;
        added
    }
}

/// Bee bomb container state (holds up to 10 bees).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BeeBombState {
    pub bees: Vec<String>,
    pub angry: bool,
}

impl BeeBombState {
    pub fn add_bee(&mut self, species: impl Into<String>) -> bool {
        if self.bees.len() >= config::BEES_PER_BOMB {
            return false;
        }
        self.bees.push(species.into());
        true
    }

    pub fn detonate(&mut self) -> Vec<String> {
        std::mem::take(&mut self.bees)
    }
}

/// Catcher range radius in blocks (`base 2 + range upgrades`).
pub fn catcher_radius(upgrades: &[UpgradeKind]) -> i32 {
    2 + count_upgrade(upgrades, UpgradeKind::Range) as i32 * 2
}
