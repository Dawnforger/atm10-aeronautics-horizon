//! Pure domain rules for XyCraft Machines (`xycraft_machines`).
//!
//! Zero Horizon types or external dependencies; unit-tested directly by `tests/logic`.
//! Constants match ATM10 Aeronautics `xycraft_machines-0.7.53.jar` (`MachinesServerConfig`).

use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "xycraft_machines";

/// Exact server configuration defaults from `MachinesServerConfig`.
pub mod config {
    pub const WATER_BLOCK_FILLS_CONTAINER: bool = true;
    pub const FLUID_VOID_EMPTIES_CONTAINER: bool = true;
    pub const PLANTER_LIMIT: i32 = 16;
    pub const PLANTER_LIMIT_MIN: i32 = 1;
    pub const PLANTER_LIMIT_MAX: i32 = 128;

    pub const LIGHT_FIELD_RANGE: i32 = 24;
    pub const LIGHT_FIELD_RANGE_MIN: i32 = 4;
    pub const LIGHT_FIELD_RANGE_MAX: i32 = 512;
    pub const LIGHT_FIELD_PREVENTS_SIEGES: bool = true;
    pub const LIGHT_FIELD_PREVENTS_ENDER_WARP: bool = true;

    /// Non-spherical Chebyshev cube radius around a Balloon on a Stick.
    pub const BALLOON_STAKE_RANGE: i32 = 9;
    pub const BALLOON_STAKE_RANGE_MIN: i32 = 3;
    pub const BALLOON_STAKE_RANGE_MAX: i32 = 32;

    pub const HOVER_PYLON_RANGE: i32 = 16;
    pub const HOVER_PYLON_RANGE_MIN: i32 = 8;
    pub const HOVER_PYLON_RANGE_MAX: i32 = 64;

    pub const COLLECTOR_RANGE: i32 = 3;
    pub const COLLECTOR_RANGE_MIN: i32 = 1;
    pub const COLLECTOR_RANGE_MAX: i32 = 64;

    pub const HYDRO_PUMP_FLUID_AMOUNT: u64 = 100;
    pub const HYDRO_PUMP_FLUID_AMOUNT_WATERLOGGED: u64 = 1000;
    pub const HYDRO_PUMP_EXTERNAL_PULL_AMOUNT: u64 = 1_000_000_000;

    pub const VOID_CONTAINMENT_ITEM_AMOUNT: u32 = 8;
    pub const VOID_CONTAINMENT_FLUID_AMOUNT: u64 = 1000;
    pub const VOID_CONTAINMENT_POWER_AMOUNT: u64 = 100;

    pub const SELECTOR_ITEM_AMOUNT: u32 = 64;
    pub const SELECTOR_FLUID_AMOUNT: u64 = 1_000_000_000;

    pub const TANK_MIN_SIZE: i32 = 3;
    pub const TANK_SIZE_LIMIT: i32 = 13;
    pub const TANK_BUILD_MAX_SIZE: i32 = 33;
    pub const TANK_MAX_BUILD_VOLUME: i64 = 35_937; // 33^3
    pub const TANK_STORAGE_PER_BLOCK: u64 = 8000;

    pub const EXTRACTOR_BUFFER_SIZE: u64 = 1000;
    pub const EXTRACTOR_BUFFER_MIN: u64 = 1000;
    pub const EXTRACTOR_BUFFER_MAX: u64 = 10_000;

    pub const DURABLE_CELL_CAPACITY: u64 = 500;
    pub const FLARE_ROD_ENERGY_COST: u64 = 5;
    pub const GAUNTLET_ENERGY_COST: u64 = 5;

    pub const MAX_CONDENSER_RATE: u64 = 250;
    pub const MAX_EVAPORATOR_RATE: u64 = 250;
}

/// Validates a Horizon/Minecraft lowercase resource identifier or namespace.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Returns true if a block ID belongs to this mod.
pub fn is_xycraft_machine_id(id: &str) -> bool {
    id.starts_with("xycraft_machines:")
}

/// Integer block coordinate.
pub type Pos3 = [i32; 3];

/// Chebyshev (cube) distance between two positions.
pub fn chebyshev_distance(a: Pos3, b: Pos3) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs()).max((a[2] - b[2]).abs())
}

/// Squared Euclidean distance between two positions.
pub fn euclidean_dist_sq(a: Pos3, b: Pos3) -> i64 {
    let dx = i64::from(a[0]) - i64::from(b[0]);
    let dy = i64::from(a[1]) - i64::from(b[1]);
    let dz = i64::from(a[2]) - i64::from(b[2]);
    dx * dx + dy * dy + dz * dz
}

/// Checks if a floating-point entity position lies inside a cube centered on `center` with half-size `range`.
pub fn within_cube_f64(center: Pos3, pos: [f64; 3], range: i32) -> bool {
    let r = f64::from(range);
    let cx = f64::from(center[0]) + 0.5;
    let cy = f64::from(center[1]) + 0.5;
    let cz = f64::from(center[2]) + 0.5;
    (pos[0] - cx).abs() <= r && (pos[1] - cy).abs() <= r && (pos[2] - cz).abs() <= r
}

/// Checks if a floating-point position lies within Euclidean radius `range` of a block center.
pub fn within_sphere_f64(center: Pos3, pos: [f64; 3], range: i32) -> bool {
    let r = f64::from(range);
    let dx = pos[0] - (f64::from(center[0]) + 0.5);
    let dy = pos[1] - (f64::from(center[1]) + 0.5);
    let dz = pos[2] - (f64::from(center[2]) + 0.5);
    dx * dx + dy * dy + dz * dz <= r * r
}

/// Light Field cube volume: blocks monster spawns, sieges, phantoms, and Enderman warps.
pub fn light_field_covers(field_pos: Pos3, target: [f64; 3], range: i32) -> bool {
    within_cube_f64(field_pos, target, range)
}

/// Balloon on a Stick tether volume: strictly non-spherical cube radius (default 9).
pub fn balloon_stake_covers(stake_pos: Pos3, player: [f64; 3], range: i32) -> bool {
    within_cube_f64(stake_pos, player, range)
}

/// Hover Pylon flight volume (default radius 16).
pub fn hover_pylon_covers(pylon_pos: Pos3, player: [f64; 3], range: i32) -> bool {
    within_sphere_f64(pylon_pos, player, range)
}

/// Collector drop interception volume (default cube radius 3).
pub fn collector_covers(collector_pos: Pos3, drop: [f64; 3], range: i32) -> bool {
    within_cube_f64(collector_pos, drop, range)
}

/// Returns whether a spawn entity kind is considered hostile and blocked by a Light Field.
pub fn is_blocked_by_light_field(kind: &str) -> bool {
    matches!(
        kind,
        "minecraft:zombie"
            | "minecraft:zombie_villager"
            | "minecraft:husk"
            | "minecraft:drowned"
            | "minecraft:skeleton"
            | "minecraft:stray"
            | "minecraft:bogged"
            | "minecraft:wither_skeleton"
            | "minecraft:creeper"
            | "minecraft:spider"
            | "minecraft:cave_spider"
            | "minecraft:enderman"
            | "minecraft:witch"
            | "minecraft:phantom"
            | "minecraft:pillager"
            | "minecraft:vindicator"
            | "minecraft:evoker"
            | "minecraft:ravager"
            | "minecraft:slime"
            | "minecraft:magma_cube"
            | "minecraft:blaze"
            | "minecraft:ghast"
            | "minecraft:hoglin"
            | "minecraft:zoglin"
            | "minecraft:piglin_brute"
            | "minecraft:silverfish"
            | "minecraft:endermite"
            | "minecraft:warden"
            | "minecraft:breeze"
    )
}

/// Counts effective stacked Planters beneath a crop, clamped to `PLANTER_LIMIT` (16).
pub fn effective_planter_boost(consecutive_planters: i32, limit: i32) -> i32 {
    consecutive_planters.clamp(0, limit.clamp(config::PLANTER_LIMIT_MIN, config::PLANTER_LIMIT_MAX))
}

/// Light emission level for XyCraft Machines blocks (matches upstream behavior).
pub fn block_light_emission(block_id: &str, active: bool) -> Option<u8> {
    match block_id {
        "xycraft_machines:flare" => Some(15),
        "xycraft_machines:illumination_field" => Some(15),
        "xycraft_machines:light_field" => Some(7),
        "xycraft_machines:power_core" => Some(11),
        "xycraft_machines:coagulated_lava" => Some(12),
        "xycraft_machines:ignition_plate" => Some(if active { 12 } else { 0 }),
        _ => None,
    }
}

/// IO mode for `ItemIO` and `Valve` faces, toggled with an Aluminum Wrench.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IoMode {
    #[default]
    Fill,
    Drain,
}

impl IoMode {
    pub fn toggle(self) -> Self {
        match self {
            IoMode::Fill => IoMode::Drain,
            IoMode::Drain => IoMode::Fill,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            IoMode::Fill => "fill",
            IoMode::Drain => "drain",
        }
    }
}

/// Multiblock classification for a position inside a cuboid tank bounding box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockUsage {
    Edge,
    Wall,
    Inner,
}

/// Axis-aligned bounding box for a cuboid multiblock tank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TankBounds {
    pub min: Pos3,
    pub max: Pos3,
}

impl TankBounds {
    /// Creates a tank bounding box from origin and `[sx, sy, sz]` outer dimensions.
    pub fn from_origin_size(origin: Pos3, size: [i32; 3]) -> Self {
        Self {
            min: origin,
            max: [
                origin[0] + size[0] - 1,
                origin[1] + size[1] - 1,
                origin[2] + size[2] - 1,
            ],
        }
    }

    /// Outer dimensions `[sx, sy, sz]` (wall-to-wall inclusive).
    pub fn size(self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    /// Total outer volume in blocks.
    pub fn outer_volume(self) -> i64 {
        let [sx, sy, sz] = self.size();
        i64::from(sx) * i64::from(sy) * i64::from(sz)
    }

    /// Number of interior empty air blocks.
    pub fn interior_blocks(self) -> i64 {
        let [sx, sy, sz] = self.size();
        if sx < 3 || sy < 3 || sz < 3 {
            return 0;
        }
        i64::from(sx - 2) * i64::from(sy - 2) * i64::from(sz - 2)
    }

    /// Fluid capacity in mB (`interior_blocks * storage_per_block`).
    pub fn capacity_mb(self, storage_per_block: u64) -> u64 {
        let inner = self.interior_blocks();
        if inner <= 0 {
            return 0;
        }
        (inner as u64).saturating_mul(storage_per_block)
    }

    /// Validates tank outer dimensions against `[3..=max_size]`.
    pub fn validate(self, max_size: i32) -> Result<(), &'static str> {
        let [sx, sy, sz] = self.size();
        for dim in [sx, sy, sz] {
            if dim < config::TANK_MIN_SIZE {
                return Err("tank dimension must be at least 3");
            }
            if dim > max_size {
                return Err("tank dimension exceeds limit");
            }
        }
        Ok(())
    }

    /// Classifies a block position inside the tank bounds.
    pub fn classify(self, pos: Pos3) -> Option<BlockUsage> {
        if pos[0] < self.min[0]
            || pos[0] > self.max[0]
            || pos[1] < self.min[1]
            || pos[1] > self.max[1]
            || pos[2] < self.min[2]
            || pos[2] > self.max[2]
        {
            return None;
        }
        let on_x = pos[0] == self.min[0] || pos[0] == self.max[0];
        let on_y = pos[1] == self.min[1] || pos[1] == self.max[1];
        let on_z = pos[2] == self.min[2] || pos[2] == self.max[2];
        let faces = (on_x as u8) + (on_y as u8) + (on_z as u8);
        Some(match faces {
            0 => BlockUsage::Inner,
            1 => BlockUsage::Wall,
            _ => BlockUsage::Edge,
        })
    }

    /// Returns whether `pos` lies on the outer shell (wall or edge) of the tank.
    pub fn is_shell(self, pos: Pos3) -> bool {
        matches!(self.classify(pos), Some(BlockUsage::Wall | BlockUsage::Edge))
    }

    /// Generates all `(pos, usage)` positions for building a hollow tank shell (matching `BuildCommand`).
    pub fn shell_positions(self) -> Result<Vec<(Pos3, BlockUsage)>, &'static str> {
        if self.outer_volume() > config::TANK_MAX_BUILD_VOLUME {
            return Err("tank area too large (max 35937 blocks)");
        }
        let mut out = Vec::new();
        for x in self.min[0]..=self.max[0] {
            for y in self.min[1]..=self.max[1] {
                for z in self.min[2]..=self.max[2] {
                    let pos = [x, y, z];
                    if let Some(usage) = self.classify(pos) {
                        out.push((pos, usage));
                    }
                }
            }
        }
        Ok(out)
    }
}

/// Active multiblock tank state with single-fluid invariant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TankState {
    pub bounds: TankBounds,
    pub capacity_mb: u64,
    pub fluid_id: Option<String>,
    pub amount_mb: u64,
    pub valve_pos: Pos3,
}

impl TankState {
    pub fn new(bounds: TankBounds, valve_pos: Pos3) -> Result<Self, &'static str> {
        bounds.validate(config::TANK_SIZE_LIMIT)?;
        let capacity_mb = bounds.capacity_mb(config::TANK_STORAGE_PER_BLOCK);
        Ok(Self {
            bounds,
            capacity_mb,
            fluid_id: None,
            amount_mb: 0,
            valve_pos,
        })
    }

    /// Inserts up to `amount` mB of `fluid`, returning the amount actually accepted.
    pub fn fill(&mut self, fluid: &str, amount: u64) -> u64 {
        if amount == 0 {
            return 0;
        }
        if let Some(existing) = &self.fluid_id
            && existing != fluid
        {
            return 0;
        }
        let space = self.capacity_mb.saturating_sub(self.amount_mb);
        let accepted = amount.min(space);
        if accepted > 0 {
            if self.fluid_id.is_none() {
                self.fluid_id = Some(fluid.to_string());
            }
            self.amount_mb += accepted;
        }
        accepted
    }

    /// Extracts up to `max_amount` mB, clearing `fluid_id` when empty.
    pub fn drain(&mut self, max_amount: u64) -> Option<(String, u64)> {
        if self.amount_mb == 0 || max_amount == 0 {
            return None;
        }
        let fluid = self.fluid_id.clone()?;
        let taken = max_amount.min(self.amount_mb);
        self.amount_mb -= taken;
        if self.amount_mb == 0 {
            self.fluid_id = None;
        }
        Some((fluid, taken))
    }

    /// Fill fraction in `[0.0, 1.0]`.
    pub fn fill_ratio(&self) -> f64 {
        if self.capacity_mb == 0 {
            0.0
        } else {
            self.amount_mb as f64 / self.capacity_mb as f64
        }
    }
}

/// Hydro Pump output per cycle in mB.
pub fn hydro_pump_output_mb(waterlogged: bool) -> u64 {
    if waterlogged {
        config::HYDRO_PUMP_FLUID_AMOUNT_WATERLOGGED
    } else {
        config::HYDRO_PUMP_FLUID_AMOUNT
    }
}

/// Clamps Mekanical Condenser conversion rate to valid range.
pub fn clamp_condenser_rate(rate: u64) -> u64 {
    rate.clamp(1, config::MAX_CONDENSER_RATE)
}

/// Clamps Mekanical Evaporator conversion rate to valid range.
pub fn clamp_evaporator_rate(rate: u64) -> u64 {
    rate.clamp(1, config::MAX_EVAPORATOR_RATE)
}

/// Void Container per-cycle limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoidStats {
    pub items_voided: u64,
    pub fluid_voided_mb: u64,
    pub energy_voided: u64,
}

impl VoidStats {
    pub const fn new() -> Self {
        Self {
            items_voided: 0,
            fluid_voided_mb: 0,
            energy_voided: 0,
        }
    }

    pub fn void_items(&mut self, available: u32) -> u32 {
        let take = available.min(config::VOID_CONTAINMENT_ITEM_AMOUNT);
        self.items_voided += u64::from(take);
        take
    }

    pub fn void_fluid(&mut self, available_mb: u64) -> u64 {
        let take = available_mb.min(config::VOID_CONTAINMENT_FLUID_AMOUNT);
        self.fluid_voided_mb += take;
        take
    }

    pub fn void_energy(&mut self, available: u64) -> u64 {
        let take = available.min(config::VOID_CONTAINMENT_POWER_AMOUNT);
        self.energy_voided += take;
        take
    }
}

impl Default for VoidStats {
    fn default() -> Self {
        Self::new()
    }
}

/// Xynergy power-net node role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeRole {
    Producer,
    Consumer,
    Buffer,
}

/// Single node inside a Xynergy power-net.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XynergyNode {
    pub pos: Pos3,
    pub role: NodeRole,
    pub stored: u64,
    pub capacity: u64,
    /// Per-tick production (for Producer) or demand (for Consumer).
    pub rate: u64,
    pub powered: bool,
}

/// Deterministic Xynergy power-net simulator with strict energy conservation.
#[derive(Debug, Default, Clone)]
pub struct XynergyNetwork {
    pub nodes: BTreeMap<Pos3, XynergyNode>,
}

impl XynergyNetwork {
    pub fn add_node(&mut self, node: XynergyNode) {
        self.nodes.insert(node.pos, node);
    }

    pub fn remove_node(&mut self, pos: Pos3) -> Option<XynergyNode> {
        self.nodes.remove(&pos)
    }

    /// Runs one tick of power distribution:
    /// 1. Producers generate energy up to their capacity.
    /// 2. Consumers pull their demand from producers first, then buffers.
    /// 3. Surplus producer energy charges buffers.
    pub fn step(&mut self) -> u64 {
        let mut pool = 0u64;
        for node in self.nodes.values_mut() {
            if node.role == NodeRole::Producer {
                let space = node.capacity.saturating_sub(node.stored);
                node.stored += node.rate.min(space);
                pool += node.stored;
                node.powered = true;
            }
        }
        let mut available_from_buffers = 0u64;
        for node in self.nodes.values() {
            if node.role == NodeRole::Buffer {
                available_from_buffers += node.stored;
            }
        }

        let mut delivered = 0u64;
        let mut total_demand = 0u64;
        for node in self.nodes.values_mut() {
            if node.role == NodeRole::Consumer {
                total_demand += node.rate;
                let can_supply = pool + available_from_buffers;
                if can_supply >= node.rate {
                    let from_pool = pool.min(node.rate);
                    pool -= from_pool;
                    let from_buf = node.rate - from_pool;
                    available_from_buffers -= from_buf;
                    node.powered = true;
                    delivered += node.rate;
                } else {
                    node.powered = false;
                }
            }
        }

        // Deposit producer surplus into buffers first, tracking exact leftover.
        let mut prod_surplus = pool;
        let mut buf_pool = available_from_buffers;
        for node in self.nodes.values_mut() {
            if node.role == NodeRole::Buffer {
                let keep = node.stored.min(buf_pool);
                node.stored = keep;
                buf_pool -= keep;
                let space = node.capacity.saturating_sub(node.stored);
                let deposit = prod_surplus.min(space);
                node.stored += deposit;
                prod_surplus -= deposit;
            }
        }

        // Write back only the unconsumed & undeposited producer energy (strict conservation).
        let mut remaining_prod_pool = prod_surplus;
        for node in self.nodes.values_mut() {
            if node.role == NodeRole::Producer {
                let keep = node.stored.min(remaining_prod_pool);
                node.stored = keep;
                remaining_prod_pool -= keep;
            }
        }

        let _ = total_demand;
        delivered
    }
}

/// Chargeable power cell state (Durable Cell = 500, Creative Cell = infinite).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellState {
    pub stored: u64,
    pub capacity: u64,
    pub creative: bool,
}

impl CellState {
    pub const fn durable_full() -> Self {
        Self {
            stored: config::DURABLE_CELL_CAPACITY,
            capacity: config::DURABLE_CELL_CAPACITY,
            creative: false,
        }
    }

    pub const fn creative() -> Self {
        Self {
            stored: u64::MAX,
            capacity: u64::MAX,
            creative: true,
        }
    }

    pub fn consume(&mut self, amount: u64) -> bool {
        if self.creative {
            return true;
        }
        if self.stored < amount {
            return false;
        }
        self.stored -= amount;
        true
    }

    pub fn charge(&mut self, amount: u64) -> u64 {
        if self.creative {
            return 0;
        }
        let space = self.capacity.saturating_sub(self.stored);
        let added = amount.min(space);
        self.stored += added;
        added
    }
}

/// Base Extractor recipe matching `data/xycraft/recipe/extractor/*.json` in ATM10A.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtractorRecipe {
    pub output_id: &'static str,
    pub output_count: u32,
    pub is_fluid: bool,
    pub ticks: u32,
    pub target_block: &'static str,
    pub requires_adjacent_fluid: Option<&'static str>,
    pub required_adjacent_count: u8,
}

/// All 27 base Extractor recipes from `xycraft_machines-0.7.53.jar`.
pub const EXTRACTOR_RECIPES: &[ExtractorRecipe] = &[
    ExtractorRecipe { output_id: "minecraft:amethyst_shard", output_count: 1, is_fluid: false, ticks: 1200, target_block: "minecraft:budding_amethyst", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 1 },
    ExtractorRecipe { output_id: "minecraft:andesite", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:andesite", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:basalt", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:basalt", requires_adjacent_fluid: Some("minecraft:lava"), required_adjacent_count: 3 },
    ExtractorRecipe { output_id: "minecraft:blackstone", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:blackstone", requires_adjacent_fluid: Some("minecraft:lava"), required_adjacent_count: 3 },
    ExtractorRecipe { output_id: "minecraft:calcite", output_count: 1, is_fluid: false, ticks: 60, target_block: "minecraft:bone_block", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 1 },
    ExtractorRecipe { output_id: "minecraft:chorus_fruit", output_count: 1, is_fluid: false, ticks: 200, target_block: "minecraft:end_stone", requires_adjacent_fluid: None, required_adjacent_count: 0 },
    ExtractorRecipe { output_id: "minecraft:cobbled_deepslate", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:cobbled_deepslate", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:cobblestone", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:cobblestone", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:deepslate", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:cobbled_deepslate", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:diorite", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:diorite", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:dragon_breath", output_count: 1, is_fluid: false, ticks: 200, target_block: "minecraft:dragon_head", requires_adjacent_fluid: None, required_adjacent_count: 0 },
    ExtractorRecipe { output_id: "minecraft:dragon_egg", output_count: 1, is_fluid: false, ticks: 300, target_block: "minecraft:dragon_egg", requires_adjacent_fluid: None, required_adjacent_count: 0 },
    ExtractorRecipe { output_id: "minecraft:end_stone", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:end_stone", requires_adjacent_fluid: None, required_adjacent_count: 0 },
    ExtractorRecipe { output_id: "minecraft:granite", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:granite", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:ice", output_count: 1, is_fluid: false, ticks: 80, target_block: "minecraft:blue_ice", requires_adjacent_fluid: None, required_adjacent_count: 0 },
    ExtractorRecipe { output_id: "xycraft_world:kivi", output_count: 1, is_fluid: false, ticks: 30, target_block: "xycraft_world:kivi", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:lava", output_count: 250, is_fluid: true, ticks: 10, target_block: "minecraft:dripstone_block", requires_adjacent_fluid: None, required_adjacent_count: 0 },
    ExtractorRecipe { output_id: "minecraft:moss_block", output_count: 1, is_fluid: false, ticks: 40, target_block: "minecraft:stone", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 4 },
    ExtractorRecipe { output_id: "minecraft:mud", output_count: 1, is_fluid: false, ticks: 10, target_block: "minecraft:dirt", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 1 },
    ExtractorRecipe { output_id: "minecraft:mycelium", output_count: 1, is_fluid: false, ticks: 400, target_block: "minecraft:dirt", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 4 },
    ExtractorRecipe { output_id: "minecraft:netherrack", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:gravel", requires_adjacent_fluid: Some("minecraft:lava"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:pointed_dripstone", output_count: 1, is_fluid: false, ticks: 1200, target_block: "minecraft:dripstone_block", requires_adjacent_fluid: None, required_adjacent_count: 0 },
    ExtractorRecipe { output_id: "xycraft_machines:resin", output_count: 50, is_fluid: true, ticks: 10, target_block: "#minecraft:logs", requires_adjacent_fluid: None, required_adjacent_count: 0 },
    ExtractorRecipe { output_id: "minecraft:smooth_basalt", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:basalt", requires_adjacent_fluid: Some("minecraft:lava"), required_adjacent_count: 3 },
    ExtractorRecipe { output_id: "minecraft:stone", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:cobblestone", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:stone", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:stone", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
    ExtractorRecipe { output_id: "minecraft:tuff", output_count: 1, is_fluid: false, ticks: 30, target_block: "minecraft:tuff", requires_adjacent_fluid: Some("minecraft:water"), required_adjacent_count: 2 },
];

/// Matches the first Extractor recipe whose target block matches `target_block`.
pub fn match_extractor_recipe(target_block: &str) -> Option<&'static ExtractorRecipe> {
    EXTRACTOR_RECIPES.iter().find(|r| {
        if r.target_block == "#minecraft:logs" {
            target_block.ends_with("_log") || target_block.ends_with("_stem")
        } else {
            r.target_block == target_block
        }
    })
}

/// Extractor per-block tick & output buffer state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractorState {
    pub progress_ticks: u32,
    pub fluid_buffer_mb: u64,
    pub last_output: Option<&'static str>,
    pub total_cycles: u64,
}

impl ExtractorState {
    /// Advances the extractor by `delta_ticks` for `target_block`. Returns produced `(output_id, count, is_fluid)` if a cycle completed.
    pub fn tick(&mut self, target_block: &str, delta_ticks: u32) -> Option<(&'static str, u32, bool)> {
        let recipe = match_extractor_recipe(target_block)?;
        if recipe.is_fluid && self.fluid_buffer_mb >= config::EXTRACTOR_BUFFER_SIZE {
            return None;
        }
        self.progress_ticks = self.progress_ticks.saturating_add(delta_ticks);
        if self.progress_ticks >= recipe.ticks {
            self.progress_ticks %= recipe.ticks;
            self.total_cycles += 1;
            self.last_output = Some(recipe.output_id);
            if recipe.is_fluid {
                let space = config::EXTRACTOR_BUFFER_SIZE.saturating_sub(self.fluid_buffer_mb);
                let produced = u64::from(recipe.output_count).min(space);
                self.fluid_buffer_mb += produced;
                return Some((recipe.output_id, produced as u32, true));
            }
            return Some((recipe.output_id, recipe.output_count, false));
        }
        None
    }
}

/// Modular Gauntlet tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GauntletTier {
    Basic,
    Improved,
    Perfected,
}

impl GauntletTier {
    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            "xycraft_machines:gauntlet" => Some(Self::Basic),
            "xycraft_machines:gauntlet_improved" => Some(Self::Improved),
            "xycraft_machines:gauntlet_perfected" => Some(Self::Perfected),
            _ => None,
        }
    }

    pub fn module_slots(self) -> usize {
        match self {
            Self::Basic => 3,
            Self::Improved => 5,
            Self::Perfected => 8,
        }
    }
}

/// All 22 modular tool/armor modules in XyCraft Machines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ModuleKind {
    SilkTouch,
    Fortune,
    Efficiency,
    AreaSurvey,
    VeinLogic,
    TreeFocus,
    MiningMk1,
    MiningMk2,
    MiningMk3,
    Environmental,
    AutoSmelt,
    Tunneler,
    Prospector,
    ArchonAffinity,
    Bastille,
    Protection,
    MovementSpeed,
    TotemConsumer,
    StepAssist,
    Looting,
    Hunter,
    Snipe,
}

/// Computes effective Fortune level from installed modules (Prospector specializes to Fortune VII).
pub fn effective_fortune(modules: &BTreeSet<ModuleKind>) -> u8 {
    if modules.contains(&ModuleKind::Prospector) {
        7
    } else if modules.contains(&ModuleKind::Fortune) {
        1
    } else {
        0
    }
}

/// Computes effective Looting level from installed modules (Hunter specializes to Looting VII).
pub fn effective_looting(modules: &BTreeSet<ModuleKind>) -> u8 {
    if modules.contains(&ModuleKind::Hunter) {
        7
    } else if modules.contains(&ModuleKind::Looting) {
        1
    } else {
        0
    }
}

/// Computes mining speed multiplier from installed mining modules.
pub fn mining_speed_multiplier(modules: &BTreeSet<ModuleKind>) -> f32 {
    let mut mult = 1.0f32;
    if modules.contains(&ModuleKind::MiningMk1) {
        mult *= 1.5;
    }
    if modules.contains(&ModuleKind::MiningMk2) {
        mult *= 2.5;
    }
    if modules.contains(&ModuleKind::MiningMk3) {
        mult *= 4.0;
    }
    mult
}

/// Computes the 8 surrounding offsets for 3x3 Area Survey mining perpendicular to `axis` (`0=X, 1=Y, 2=Z`).
pub fn area_survey_offsets(axis: u8) -> [[i32; 3]; 8] {
    let mut out = [[0; 3]; 8];
    let mut idx = 0;
    for a in -1..=1 {
        for b in -1..=1 {
            if a == 0 && b == 0 {
                continue;
            }
            out[idx] = match axis {
                0 => [0, a, b], // mining east/west face -> Y/Z plane
                1 => [a, 0, b], // mining up/down face -> X/Z plane
                _ => [a, b, 0], // mining north/south face -> X/Y plane
            };
            idx += 1;
        }
    }
    out
}

/// Clean-room auto-smelt transformation for the Vulcanization (`module_auto_smelt`) module.
pub fn auto_smelt_drop(item_id: &str) -> Option<&'static str> {
    Some(match item_id {
        "minecraft:raw_iron" | "minecraft:iron_ore" | "minecraft:deepslate_iron_ore" => "minecraft:iron_ingot",
        "minecraft:raw_gold" | "minecraft:gold_ore" | "minecraft:deepslate_gold_ore" => "minecraft:gold_ingot",
        "minecraft:raw_copper" | "minecraft:copper_ore" | "minecraft:deepslate_copper_ore" => "minecraft:copper_ingot",
        "minecraft:cobblestone" => "minecraft:stone",
        "minecraft:cobbled_deepslate" => "minecraft:deepslate",
        "minecraft:sand" | "minecraft:red_sand" => "minecraft:glass",
        "minecraft:clay_ball" => "minecraft:brick",
        "minecraft:netherrack" => "minecraft:nether_brick",
        "minecraft:ancient_debris" => "minecraft:netherite_scrap",
        _ => return None,
    })
}
