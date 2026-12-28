//! Pure domain rules, config constants, catalogs, and Throughput Monitor cache
//! for Advanced AE (`advanced_ae`). Zero Horizon types; unit-tested in `tests/logic`.

use std::collections::VecDeque;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "advanced_ae";

/// Port version string.
pub const VERSION: &str = "0.1.0-alpha.1";

/// Exact blocks defined by Advanced AE 1.6.12 (16 solid/functional blocks + 1 fluid block).
pub const BLOCK_IDS: &[&str] = &[
    "advanced_ae:adv_pattern_provider",
    "advanced_ae:data_entangler",
    "advanced_ae:quantum_accelerator",
    "advanced_ae:quantum_alloy_block",
    "advanced_ae:quantum_alloy_slab",
    "advanced_ae:quantum_alloy_stairs",
    "advanced_ae:quantum_alloy_wall",
    "advanced_ae:quantum_core",
    "advanced_ae:quantum_crafter",
    "advanced_ae:quantum_infusion_block",
    "advanced_ae:quantum_multi_threader",
    "advanced_ae:quantum_storage_128",
    "advanced_ae:quantum_storage_256",
    "advanced_ae:quantum_structure",
    "advanced_ae:quantum_unit",
    "advanced_ae:reaction_chamber",
    "advanced_ae:small_adv_pattern_provider",
];

/// Exact standalone items defined by Advanced AE 1.6.12 (51 items; 67 total with block items).
pub const STANDALONE_ITEM_IDS: &[&str] = &[
    "advanced_ae:adv_pattern_encoder",
    "advanced_ae:adv_pattern_provider_capacity_upgrade",
    "advanced_ae:adv_pattern_provider_part",
    "advanced_ae:adv_pattern_provider_upgrade",
    "advanced_ae:adv_processing_pattern",
    "advanced_ae:advanced_io_bus_part",
    "advanced_ae:attack_speed_card",
    "advanced_ae:auto_feeding_card",
    "advanced_ae:auto_stock_card",
    "advanced_ae:camo_card",
    "advanced_ae:evasion_card",
    "advanced_ae:flight_card",
    "advanced_ae:flight_drift_card",
    "advanced_ae:hp_buffer_card",
    "advanced_ae:import_export_bus_part",
    "advanced_ae:jump_height_card",
    "advanced_ae:lava_immunity_card",
    "advanced_ae:luck_card",
    "advanced_ae:magnet_card",
    "advanced_ae:night_vision_card",
    "advanced_ae:pick_craft_card",
    "advanced_ae:portable_workbench_card",
    "advanced_ae:printed_quantum_processor",
    "advanced_ae:quantum_alloy",
    "advanced_ae:quantum_alloy_plate",
    "advanced_ae:quantum_boots",
    "advanced_ae:quantum_chestplate",
    "advanced_ae:quantum_crafter_terminal",
    "advanced_ae:quantum_helmet",
    "advanced_ae:quantum_infused_dust",
    "advanced_ae:quantum_infusion_bucket",
    "advanced_ae:quantum_leggings",
    "advanced_ae:quantum_processor",
    "advanced_ae:quantum_processor_press",
    "advanced_ae:quantum_storage_component",
    "advanced_ae:quantum_upgrade_base",
    "advanced_ae:reach_card",
    "advanced_ae:recharging_card",
    "advanced_ae:regeneration_card",
    "advanced_ae:shattered_singularity",
    "advanced_ae:small_adv_pattern_provider_part",
    "advanced_ae:sprint_speed_card",
    "advanced_ae:step_assist_card",
    "advanced_ae:stock_export_bus_part",
    "advanced_ae:strength_card",
    "advanced_ae:swim_speed_card",
    "advanced_ae:throughput_monitor",
    "advanced_ae:throughput_monitor_configurator",
    "advanced_ae:walk_speed_card",
    "advanced_ae:water_breathing_card",
    "advanced_ae:wireless_quantum_crafter_terminal",
];

/// Complete common/client config defaults matching `AAEConfig.java` exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AaeConfig {
    // Client
    pub enable_effects: bool,
    // Quantum Computer
    pub quantum_computer_max_size: i32,
    pub quantum_computer_accelerator_threads: u32,
    pub quantum_computer_max_multi_threaders: u32,
    pub quantum_computer_max_data_entanglers: u32,
    pub quantum_computer_multi_threader_multiplication: u32,
    pub quantum_computer_data_entangler_multiplication: u32,
    // Quantum Armor
    pub max_walk_speed: u32,
    pub max_sprint_speed: u32,
    pub max_step_height: u32,
    pub max_jump_height: u32,
    pub swim_speed_boost: u32,
    pub hp_buffer_hearts: u32,
    pub max_flight_speed: u32,
    pub evasion_chance: u32,
    pub max_magnet_range: u32,
    pub strength_boost: u32,
    pub attack_speed_boost: u32,
    pub luck_boost: u32,
    pub max_reach_boost: u32,
    pub regeneration_per_tick: u32,
    pub percentage_damage_absorption: u32,
    // Misc
    pub throughput_monitor_cache_size: usize,
}

impl Default for AaeConfig {
    fn default() -> Self {
        Self {
            enable_effects: true,
            quantum_computer_max_size: 7,
            quantum_computer_accelerator_threads: 8,
            quantum_computer_max_multi_threaders: 1,
            quantum_computer_max_data_entanglers: 1,
            quantum_computer_multi_threader_multiplication: 4,
            quantum_computer_data_entangler_multiplication: 4,
            max_walk_speed: 60,
            max_sprint_speed: 80,
            max_step_height: 3,
            max_jump_height: 3,
            swim_speed_boost: 80,
            hp_buffer_hearts: 20,
            max_flight_speed: 10,
            evasion_chance: 30,
            max_magnet_range: 12,
            strength_boost: 10,
            attack_speed_boost: 5,
            luck_boost: 2,
            max_reach_boost: 5,
            regeneration_per_tick: 10,
            percentage_damage_absorption: 30,
            throughput_monitor_cache_size: 80,
        }
    }
}

/// Rolling rate cache matching `throughputMonitorCacheSize` (default 80, range 40..=400).
#[derive(Debug, Clone)]
pub struct ThroughputCache {
    max_samples: usize,
    samples: VecDeque<i64>,
}

impl ThroughputCache {
    pub fn new(cache_size: usize) -> Self {
        let max_samples = cache_size.clamp(40, 400);
        Self {
            max_samples,
            samples: VecDeque::with_capacity(max_samples),
        }
    }

    pub fn push_delta(&mut self, delta: i64) {
        if self.samples.len() == self.max_samples {
            self.samples.pop_front();
        }
        self.samples.push_back(delta);
    }

    /// Average delta per sample tick.
    pub fn avg_per_tick(&self) -> f64 {
        if self.samples.is_empty() {
            return 0.0;
        }
        let sum: i64 = self.samples.iter().sum();
        sum as f64 / self.samples.len() as f64
    }

    /// Extrapolated rate per second (assuming 20 TPS).
    pub fn per_second(&self) -> f64 {
        self.avg_per_tick() * 20.0
    }

    /// Extrapolated rate per minute (1200 ticks).
    pub fn per_minute(&self) -> f64 {
        self.avg_per_tick() * 1200.0
    }

    /// Extrapolated rate per 10 minutes (12000 ticks).
    pub fn per_ten_minutes(&self) -> f64 {
        self.avg_per_tick() * 12_000.0
    }

    pub fn len(&self) -> usize {
        self.samples.len()
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }
}

/// Check that a namespaced or short identifier uses allowed Horizon characters.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}
