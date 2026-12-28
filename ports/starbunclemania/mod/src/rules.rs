//! Pure domain rules for Starbunclemania (zero Horizon types; unit-tested in `tests/logic`).
//!
//! All capacities, ratios, thresholds, and tick intervals match the upstream
//! Starbunclemania 1.21.1-1.5.9 bytecode exactly.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "starbunclemania";

/// Block IDs owned by `starbunclemania`.
pub const BLOCK_FLUID_JAR: &str = "starbunclemania:fluid_jar";
pub const BLOCK_FLUID_SOURCELINK: &str = "starbunclemania:fluid_sourcelink";
pub const BLOCK_SOURCE_CONDENSER: &str = "starbunclemania:source_condenser";
pub const BLOCK_MIXER_WIXIE: &str = "starbunclemania:mixer_wixie_cauldron";
pub const BLOCK_SMELTING_WIXIE: &str = "starbunclemania:smelting_wixie_cauldron";
pub const BLOCK_STONECUTTING_WIXIE: &str = "starbunclemania:stonecutting_wixie_cauldron";
pub const BLOCK_COOKING_POT_WIXIE: &str = "starbunclemania:cooking_pot_wixie_cauldron";
pub const BLOCK_CUTTING_WIXIE: &str = "starbunclemania:cutting_wixie_cauldron";
pub const BLOCK_CRUCIBLE_WIXIE: &str = "starbunclemania:crucible_wixie_cauldron";

/// Canonical fluid ID for condensed Source.
pub const SOURCE_FLUID_ID: &str = "sauce:source_fluid";
pub const WATER_FLUID_ID: &str = "minecraft:water";
pub const MILK_FLUID_ID: &str = "minecraft:milk";
pub const LAVA_FLUID_ID: &str = "minecraft:lava";

/// All 9 block IDs declared by Starbunclemania.
pub const ALL_BLOCKS: &[&str] = &[
    BLOCK_FLUID_JAR,
    BLOCK_FLUID_SOURCELINK,
    BLOCK_SOURCE_CONDENSER,
    BLOCK_MIXER_WIXIE,
    BLOCK_SMELTING_WIXIE,
    BLOCK_STONECUTTING_WIXIE,
    BLOCK_COOKING_POT_WIXIE,
    BLOCK_CUTTING_WIXIE,
    BLOCK_CRUCIBLE_WIXIE,
];

/// Exact bytecode constants (`LiquidJarTile`, `FluidSourcelinkTile`, `SourceCondenserTile`,
/// `MixerWixieCauldronTile`, `Configs$Server`).
pub const FLUID_JAR_CAPACITY: u32 = 16_000;
pub const POTION_JAR_MIN_MB: u32 = 250;
pub const FLUID_JAR_TICK_INTERVAL: u64 = 20;

pub const FLUID_SOURCELINK_CAPACITY: u32 = 6_000;
pub const FLUID_SOURCELINK_MAX_SOURCE: u32 = 5_000;
pub const FLUID_SOURCELINK_TRANSFER_RATE: u32 = 2_000;
pub const FLUID_SOURCELINK_TICK_INTERVAL: u64 = 20;
pub const FLUID_SOURCELINK_BATCH_HEADROOM: f64 = 500.0;

pub const SOURCE_CONDENSER_CAPACITY: u32 = 16_000;
pub const SOURCE_CONDENSER_COST: u32 = 1_000;
pub const SOURCE_CONDENSER_BATCH_MB: u32 = 1_000;
pub const SOURCE_CONDENSER_TICK_INTERVAL: u64 = 40;

pub const MIXER_TANK_CAPACITY: u32 = 10_000;
pub const MIXER_FLUID_COST_MB: u32 = 1_000;

/// Default Starbuncle transport rates & thresholds (`Configs$Server`).
pub const STARBUCKET_RATIO: u32 = 1_000;
pub const STARBUCKET_THRESHOLD: u32 = 250;
pub const STARBATTERY_RATIO: u32 = 100_000;
pub const STARBATTERY_THRESHOLD: u32 = 1_000;
pub const STARBALLOON_RATIO: u32 = 1_000;
pub const STARBALLOON_THRESHOLD: u32 = 250;

/// Maximum number of fluid filters on a single Fluid Scroll.
pub const MAX_FLUID_FILTERS: usize = 32;

/// Validate a namespaced or path identifier (lowercase ASCII, digits, `_`, `-`, `.`, `:`).
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Normalize a fluid id (prefix `minecraft:` when no namespace colon is present).
pub fn normalize_id(raw: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.contains(':') {
        trimmed
    } else {
        format!("minecraft:{trimmed}")
    }
}

/// The six block faces used by `DirectionScroll` and sided item transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Direction {
    /// All six faces in Minecraft index order (0..=5).
    pub const ALL: [Direction; 6] = [
        Direction::Down,
        Direction::Up,
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ];

    /// Numeric index matching `DirectionScroll` model overrides (`direction_scroll_0..5`).
    pub fn index(self) -> u8 {
        match self {
            Direction::Down => 0,
            Direction::Up => 1,
            Direction::North => 2,
            Direction::South => 3,
            Direction::West => 4,
            Direction::East => 5,
        }
    }

    /// Construct from Minecraft face index `0..=5`.
    pub fn from_index(idx: u8) -> Option<Self> {
        match idx {
            0 => Some(Direction::Down),
            1 => Some(Direction::Up),
            2 => Some(Direction::North),
            3 => Some(Direction::South),
            4 => Some(Direction::West),
            5 => Some(Direction::East),
            _ => None,
        }
    }

    /// Parse a face name (case-insensitive).
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "down" | "d" | "bottom" => Some(Direction::Down),
            "up" | "u" | "top" => Some(Direction::Up),
            "north" | "n" => Some(Direction::North),
            "south" | "s" => Some(Direction::South),
            "west" | "w" => Some(Direction::West),
            "east" | "e" => Some(Direction::East),
            _ => None,
        }
    }

    /// Uppercase enum name (matching upstream `Direction.name()` chat output).
    pub fn name(self) -> &'static str {
        match self {
            Direction::Down => "DOWN",
            Direction::Up => "UP",
            Direction::North => "NORTH",
            Direction::South => "SOUTH",
            Direction::West => "WEST",
            Direction::East => "EAST",
        }
    }

    /// Opposite face.
    pub fn opposite(self) -> Self {
        match self {
            Direction::Down => Direction::Up,
            Direction::Up => Direction::Down,
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
            Direction::East => Direction::West,
        }
    }

    /// Next face in cyclic order.
    pub fn next(self) -> Self {
        Self::ALL[(self.index() as usize + 1) % Self::ALL.len()]
    }

    /// Unit block offset vector.
    pub fn step(self) -> [i32; 3] {
        match self {
            Direction::Down => [0, -1, 0],
            Direction::Up => [0, 1, 0],
            Direction::North => [0, 0, -1],
            Direction::South => [0, 0, 1],
            Direction::West => [-1, 0, 0],
            Direction::East => [1, 0, 0],
        }
    }

    /// Compute the scroll direction from player look angles matching `DirectionScroll.use`:
    /// - `pitch > 60.0` => `Down`
    /// - `pitch < -60.0` => `Up`
    /// - otherwise cardinal from `yaw` (`Direction.fromYRot`).
    pub fn from_look(yaw_deg: f32, pitch_deg: f32) -> Self {
        if pitch_deg > 60.0 {
            return Direction::Down;
        }
        if pitch_deg < -60.0 {
            return Direction::Up;
        }
        // Minecraft yaw: 0=South, 90=West, 180=North, 270/-90=East
        let y = yaw_deg.rem_euclid(360.0);
        if !(45.0..315.0).contains(&y) {
            Direction::South
        } else if y < 135.0 {
            Direction::West
        } else if y < 225.0 {
            Direction::North
        } else {
            Direction::East
        }
    }
}

/// Filter polarity for `fluid_scroll_allow` vs `fluid_scroll_deny`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FluidFilterMode {
    Allow,
    Deny,
}

/// Scroll filter list matching `FluidScroll` / `FluidScrollData`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidScrollFilter {
    pub mode: FluidFilterMode,
    fluids: Vec<String>,
}

impl FluidScrollFilter {
    pub fn new(mode: FluidFilterMode) -> Self {
        Self {
            mode,
            fluids: Vec::new(),
        }
    }

    pub fn fluids(&self) -> &[String] {
        &self.fluids
    }

    /// Add a fluid id if valid, not duplicate, and below [`MAX_FLUID_FILTERS`].
    pub fn add(&mut self, fluid: &str) -> bool {
        let id = normalize_id(fluid);
        if !is_valid_id(&id) || self.fluids.len() >= MAX_FLUID_FILTERS {
            return false;
        }
        if self.fluids.iter().any(|f| f == &id) {
            return false;
        }
        self.fluids.push(id);
        true
    }

    /// Remove a fluid id. Returns true if it was present.
    pub fn remove(&mut self, fluid: &str) -> bool {
        let id = normalize_id(fluid);
        if let Some(idx) = self.fluids.iter().position(|f| f == &id) {
            self.fluids.remove(idx);
            true
        } else {
            false
        }
    }

    /// Clear all fluid entries (matching `clear_fluid_allow` / `clear_fluid_deny` recipes).
    pub fn clear(&mut self) {
        self.fluids.clear();
    }

    /// Returns true if `fluid` is DENIED by this scroll filter.
    ///
    /// - In `Allow` mode: empty list allows nothing if scribed? In Starbunclemania an empty
    ///   filter list allows everything; once non-empty, only listed fluids pass.
    /// - In `Deny` mode: listed fluids are denied, all others pass.
    pub fn is_denied(&self, fluid: &str) -> bool {
        if self.fluids.is_empty() {
            return false;
        }
        let id = normalize_id(fluid);
        let listed = self.fluids.iter().any(|f| f == &id);
        match self.mode {
            FluidFilterMode::Allow => !listed,
            FluidFilterMode::Deny => listed,
        }
    }

    /// Returns true if `fluid` is permitted by this scroll filter.
    pub fn allows(&self, fluid: &str) -> bool {
        !self.is_denied(fluid)
    }
}

/// Simple deterministic fluid stack stored in tanks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidStack {
    pub fluid: String,
    pub amount: u32,
}

impl FluidStack {
    pub fn new(fluid: impl Into<String>, amount: u32) -> Self {
        Self {
            fluid: normalize_id(&fluid.into()),
            amount,
        }
    }
}

/// Single-fluid tank with capacity clamping and optional fluid restriction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidTank {
    capacity: u32,
    allowed_fluid: Option<String>,
    contents: Option<FluidStack>,
}

impl FluidTank {
    pub fn new(capacity: u32) -> Self {
        Self {
            capacity,
            allowed_fluid: None,
            contents: None,
        }
    }

    pub fn restricted(capacity: u32, allowed_fluid: &str) -> Self {
        Self {
            capacity,
            allowed_fluid: Some(normalize_id(allowed_fluid)),
            contents: None,
        }
    }

    pub fn capacity(&self) -> u32 {
        self.capacity
    }

    pub fn amount(&self) -> u32 {
        self.contents.as_ref().map_or(0, |s| s.amount)
    }

    pub fn space(&self) -> u32 {
        self.capacity.saturating_sub(self.amount())
    }

    pub fn is_empty(&self) -> bool {
        self.amount() == 0
    }

    pub fn fluid(&self) -> Option<&str> {
        self.contents.as_ref().map(|s| s.fluid.as_str())
    }

    pub fn fill_fraction(&self) -> f32 {
        if self.capacity == 0 {
            0.0
        } else {
            self.amount() as f32 / self.capacity as f32
        }
    }

    pub fn accepts(&self, fluid: &str) -> bool {
        let id = normalize_id(fluid);
        if let Some(allowed) = &self.allowed_fluid
            && allowed != &id
        {
            return false;
        }
        match &self.contents {
            None => true,
            Some(c) => c.fluid == id,
        }
    }

    /// Fill up to `amount` mB of `fluid`. Returns amount actually accepted.
    pub fn fill(&mut self, fluid: &str, amount: u32, simulate: bool) -> u32 {
        if amount == 0 || !self.accepts(fluid) {
            return 0;
        }
        let id = normalize_id(fluid);
        let accepted = amount.min(self.space());
        if accepted == 0 || simulate {
            return accepted;
        }
        match &mut self.contents {
            Some(c) => c.amount += accepted,
            None => self.contents = Some(FluidStack::new(id, accepted)),
        }
        accepted
    }

    /// Drain up to `amount` mB from the tank. Returns the drained stack if non-empty.
    pub fn drain(&mut self, amount: u32, simulate: bool) -> Option<FluidStack> {
        if amount == 0 {
            return None;
        }
        let c = self.contents.as_ref()?;
        let drained = amount.min(c.amount);
        if drained == 0 {
            return None;
        }
        let out = FluidStack::new(c.fluid.clone(), drained);
        if !simulate {
            if let Some(c_mut) = &mut self.contents {
                c_mut.amount -= drained;
                if c_mut.amount == 0 {
                    self.contents = None;
                }
            }
        }
        Some(out)
    }

    /// Transfer up to `max_amount` mB from `self` into `dest`. Returns moved amount.
    pub fn transfer_to(&mut self, dest: &mut FluidTank, max_amount: u32) -> u32 {
        let Some(fluid) = self.fluid().map(str::to_string) else {
            return 0;
        };
        let available = self.amount().min(max_amount);
        let can_fit = dest.fill(&fluid, available, true);
        if can_fit == 0 {
            return 0;
        }
        let drained = self.drain(can_fit, false).map_or(0, |s| s.amount);
        dest.fill(&fluid, drained, false)
    }

    /// Whether a Fluid Jar qualifies for Ars Nouveau potion-jar interaction (>= 250 mB).
    pub fn qualifies_as_potion_jar(&self) -> bool {
        self.amount() >= POTION_JAR_MIN_MB
    }
}

/// Dual fluid tank matching `MixerWixieCauldronTile` (10,000 mB water + 10,000 mB milk).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DualFluidTank {
    pub water: FluidTank,
    pub milk: FluidTank,
}

impl Default for DualFluidTank {
    fn default() -> Self {
        Self::new()
    }
}

impl DualFluidTank {
    pub fn new() -> Self {
        Self {
            water: FluidTank::restricted(MIXER_TANK_CAPACITY, WATER_FLUID_ID),
            milk: FluidTank::restricted(MIXER_TANK_CAPACITY, MILK_FLUID_ID),
        }
    }

    /// Fill whichever internal tank accepts `fluid`.
    pub fn fill(&mut self, fluid: &str, amount: u32, simulate: bool) -> u32 {
        let id = normalize_id(fluid);
        if id == WATER_FLUID_ID {
            self.water.fill(&id, amount, simulate)
        } else if id == MILK_FLUID_ID {
            self.milk.fill(&id, amount, simulate)
        } else {
            0
        }
    }

    pub fn has_water(&self) -> bool {
        self.water.amount() >= MIXER_FLUID_COST_MB
    }

    pub fn has_milk(&self) -> bool {
        self.milk.amount() >= MIXER_FLUID_COST_MB
    }

    pub fn can_craft(&self, need_water: bool, need_milk: bool) -> bool {
        (!need_water || self.has_water()) && (!need_milk || self.has_milk())
    }

    /// Consume 1,000 mB per required fluid when a Wixie Mixer completes a craft.
    pub fn consume_for_craft(&mut self, need_water: bool, need_milk: bool) -> bool {
        if !self.can_craft(need_water, need_milk) {
            return false;
        }
        if need_water {
            self.water.drain(MIXER_FLUID_COST_MB, false);
        }
        if need_milk {
            self.milk.drain(MIXER_FLUID_COST_MB, false);
        }
        true
    }
}

/// Fluid-to-Source conversion registry matching `data/starbunclemania/recipe/fluid/*.json`
/// plus optional `Configs.FLUID_TO_SOURCE_CONFIG` entries (`"ns:fluid=ratio"`).
#[derive(Debug, Clone)]
pub struct FluidSourceRates {
    rates: BTreeMap<String, f64>,
}

impl Default for FluidSourceRates {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl FluidSourceRates {
    /// Load all exact upstream default fluid sourcelink ratios.
    pub fn with_defaults() -> Self {
        let mut rates = BTreeMap::new();
        rates.insert("minecraft:lava".to_string(), 1.6);
        rates.insert("minecraft:milk".to_string(), 0.05);
        rates.insert("sauce:source_fluid".to_string(), 0.9);
        rates.insert("starbunclemania:source_fluid".to_string(), 0.9);
        // Optional compat mod entries preserved from upstream datapack JSONs
        rates.insert("create:chocolate".to_string(), 0.5);
        rates.insert("create:honey".to_string(), 0.3);
        rates.insert("pneumaticcraft:ethanol".to_string(), 1.6);
        Self { rates }
    }

    pub fn ratio(&self, fluid: &str) -> Option<f64> {
        let id = normalize_id(fluid);
        self.rates.get(&id).copied().filter(|r| *r > 0.0)
    }

    pub fn set_ratio(&mut self, fluid: &str, ratio: f64) -> bool {
        let id = normalize_id(fluid);
        if !is_valid_id(&id) || !ratio.is_finite() || ratio <= 0.0 {
            return false;
        }
        self.rates.insert(id, ratio);
        true
    }

    /// Parse a config line of the form `"namespace:fluid=value"` (`Configs.STRING_FLOAT_MAP`).
    pub fn parse_override(&mut self, entry: &str) -> bool {
        let Some((k, v)) = entry.split_once('=') else {
            return false;
        };
        let Ok(ratio) = v.trim().parse::<f64>() else {
            return false;
        };
        self.set_ratio(k.trim(), ratio)
    }

    pub fn all(&self) -> &BTreeMap<String, f64> {
        &self.rates
    }
}

/// Simulation state for `starbunclemania:fluid_sourcelink` matching `FluidSourcelinkTile`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FluidSourcelinkState {
    pub tank: FluidTank,
    pub source: u32,
}

impl Default for FluidSourcelinkState {
    fn default() -> Self {
        Self::new()
    }
}

impl FluidSourcelinkState {
    pub fn new() -> Self {
        Self {
            tank: FluidTank::new(FLUID_SOURCELINK_CAPACITY),
            source: 0,
        }
    }

    pub fn max_source(&self) -> u32 {
        FLUID_SOURCELINK_MAX_SOURCE
    }

    pub fn transfer_rate(&self) -> u32 {
        FLUID_SOURCELINK_TRANSFER_RATE
    }

    pub fn can_accept_source(&self) -> bool {
        self.source < FLUID_SOURCELINK_MAX_SOURCE
    }

    /// Extract up to `amount` source from this sourcelink.
    pub fn extract_source(&mut self, amount: u32, simulate: bool) -> u32 {
        let take = amount.min(self.source);
        if !simulate {
            self.source -= take;
        }
        take
    }

    /// Run one 20-tick sourcelink cycle matching `FluidSourcelinkTile.tick()`.
    ///
    /// 1. Pull up to `min(2000, tank.space())` mB from an optional tank below if it has a valid ratio.
    /// 2. If `can_accept_source()` and `source + floor(ratio * 500.0) <= max_source`, drain up to
    ///    `min(ceil((max_source - source) / ratio), 2000)` mB and add `floor(drained * ratio)` source.
    ///
    /// Returns source generated during this tick.
    pub fn tick_cycle(
        &mut self,
        rates: &FluidSourceRates,
        below: Option<&mut FluidTank>,
    ) -> u32 {
        if self.tank.space() > 0
            && let Some(below_tank) = below
            && let Some(fluid) = below_tank.fluid().map(str::to_string)
            && rates.ratio(&fluid).is_some()
            && self.tank.accepts(&fluid)
        {
            let pull = FLUID_SOURCELINK_TRANSFER_RATE.min(self.tank.space());
            below_tank.transfer_to(&mut self.tank, pull);
        }

        if !self.can_accept_source() {
            return 0;
        }
        let Some(fluid) = self.tank.fluid().map(str::to_string) else {
            return 0;
        };
        let Some(ratio) = rates.ratio(&fluid) else {
            return 0;
        };
        let headroom = (ratio * FLUID_SOURCELINK_BATCH_HEADROOM) as u32;
        if self.source.saturating_add(headroom) > FLUID_SOURCELINK_MAX_SOURCE {
            return 0;
        }
        let remaining_source = (FLUID_SOURCELINK_MAX_SOURCE - self.source) as f64;
        let max_drain = ((remaining_source / ratio).ceil() as u32).min(FLUID_SOURCELINK_TRANSFER_RATE);
        let drained = self.tank.drain(max_drain, false).map_or(0, |s| s.amount);
        let gained = ((drained as f64) * ratio) as u32;
        let new_source = self.source.saturating_add(gained).min(FLUID_SOURCELINK_MAX_SOURCE);
        let actual_gained = new_source - self.source;
        self.source = new_source;
        actual_gained
    }
}

/// Simulation state for `starbunclemania:source_condenser` matching `SourceCondenserTile`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCondenserState {
    pub tank: FluidTank,
    pub disabled: bool,
    pub linked_provider: Option<[i32; 3]>,
}

impl Default for SourceCondenserState {
    fn default() -> Self {
        Self::new()
    }
}

impl SourceCondenserState {
    pub fn new() -> Self {
        Self {
            tank: FluidTank::restricted(SOURCE_CONDENSER_CAPACITY, SOURCE_FLUID_ID),
            disabled: false,
            linked_provider: None,
        }
    }

    /// Run one 40-tick condenser cycle matching `SourceCondenserTile.tick()`.
    ///
    /// 1. Push stored `source_fluid` into an optional tank below.
    /// 2. If not disabled, tank has room for `1000` mB, and available source >= `condense_cost`,
    ///    consume `condense_cost` source and add `1000` mB `sauce:source_fluid`.
    ///
    /// Returns mB condensed during this cycle.
    pub fn tick_cycle(
        &mut self,
        condense_cost: u32,
        below: Option<&mut FluidTank>,
        available_source: u32,
    ) -> (u32, u32) {
        if let Some(below_tank) = below
            && !self.tank.is_empty()
        {
            self.tank.transfer_to(below_tank, SOURCE_CONDENSER_CAPACITY);
        }
        if self.disabled || self.tank.space() < SOURCE_CONDENSER_BATCH_MB {
            return (0, 0);
        }
        if available_source < condense_cost {
            return (0, 0);
        }
        let filled = self
            .tank
            .fill(SOURCE_FLUID_ID, SOURCE_CONDENSER_BATCH_MB, false);
        if filled == SOURCE_CONDENSER_BATCH_MB {
            (filled, condense_cost)
        } else {
            (0, 0)
        }
    }
}

/// Wixie station variant matching the 6 blocks in `common/block/wixie_stations/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WixieStation {
    Mixer,
    Smelting,
    Stonecutting,
    CookingPot,
    CuttingBoard,
    Crucible,
}

impl WixieStation {
    pub fn from_block_id(id: &str) -> Option<Self> {
        match id {
            BLOCK_MIXER_WIXIE => Some(Self::Mixer),
            BLOCK_SMELTING_WIXIE => Some(Self::Smelting),
            BLOCK_STONECUTTING_WIXIE => Some(Self::Stonecutting),
            BLOCK_COOKING_POT_WIXIE => Some(Self::CookingPot),
            BLOCK_CUTTING_WIXIE => Some(Self::CuttingBoard),
            BLOCK_CRUCIBLE_WIXIE => Some(Self::Crucible),
            _ => None,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Mixer => "Wixie's Mixer",
            Self::Smelting => "Wixie's Furnace",
            Self::Stonecutting => "Wixie's Stonecutter",
            Self::CookingPot => "Wixie's Cooking Pot",
            Self::CuttingBoard => "Wixie's Cutting Board",
            Self::Crucible => "Wixie's Crucible",
        }
    }

    pub fn requires_optional_mod(self) -> Option<&'static str> {
        match self {
            Self::CookingPot | Self::CuttingBoard => Some("farmersdelight"),
            Self::Crucible => Some("eidolon_repraised"),
            _ => None,
        }
    }
}

/// Starbuncle job roles conferred by Starbunclemania accessories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarbyJob {
    Fluid,
    Energy,
    Gas,
    Void,
    Miner,
    Placer,
    RoundRobin,
    Sided,
    Saddle,
    Fighter,
    Healer,
}

impl StarbyJob {
    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            "starbunclemania:star_bucket" => Some(Self::Fluid),
            "starbunclemania:star_battery" => Some(Self::Energy),
            "starbunclemania:star_balloon" => Some(Self::Gas),
            "starbunclemania:star_bin" => Some(Self::Void),
            "starbunclemania:star_miner" => Some(Self::Miner),
            "starbunclemania:star_build" => Some(Self::Placer),
            "starbunclemania:robin_mask" => Some(Self::RoundRobin),
            "starbunclemania:wyrm_degree" => Some(Self::Sided),
            "starbunclemania:star_saddle" => Some(Self::Saddle),
            "starbunclemania:star_sword" => Some(Self::Fighter),
            "starbunclemania:star_wand" => Some(Self::Healer),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Fluid => "fluid transport",
            Self::Energy => "energy transport",
            Self::Gas => "gas transport",
            Self::Void => "void/trash items",
            Self::Miner => "block mining",
            Self::Placer => "block placing",
            Self::RoundRobin => "round-robin item transport",
            Self::Sided => "sided item transport",
            Self::Saddle => "player transport (rideable)",
            Self::Fighter => "melee combat",
            Self::Healer => "creature healing",
        }
    }

    /// `(transfer_ratio, threshold)` for transport jobs (`Configs$Server`).
    pub fn transfer_config(self) -> Option<(u32, u32, &'static str)> {
        match self {
            Self::Fluid => Some((STARBUCKET_RATIO, STARBUCKET_THRESHOLD, "mB")),
            Self::Energy => Some((STARBATTERY_RATIO, STARBATTERY_THRESHOLD, "FE")),
            Self::Gas => Some((STARBALLOON_RATIO, STARBALLOON_THRESHOLD, "mB")),
            _ => None,
        }
    }
}

/// Round-robin per-destination item quota matching `robin_mask` documentation:
/// `max_stack / num_dest_inventories` (at least 1 when `max_stack > 0` and `num_dest > 0`).
pub fn round_robin_quota(max_stack: u32, num_dest_inventories: usize) -> u32 {
    if max_stack == 0 || num_dest_inventories == 0 {
        return 0;
    }
    (max_stack / num_dest_inventories as u32).max(1)
}

/// All player-facing cosmetic accessories (head curio items + familiar hat).
pub const COSMETIC_ITEMS: &[&str] = &[
    "starbunclemania:star_hat",
    "starbunclemania:chef_hat",
    "starbunclemania:alak_hat",
    "starbunclemania:drygmy_horns",
    "starbunclemania:sea_bunny",
    "starbunclemania:starby_ears",
    "starbunclemania:whirli_prop",
];

/// All Starbuncle job accessory items.
pub const JOB_ITEMS: &[&str] = &[
    "starbunclemania:star_bucket",
    "starbunclemania:star_battery",
    "starbunclemania:star_balloon",
    "starbunclemania:star_bin",
    "starbunclemania:star_miner",
    "starbunclemania:star_build",
    "starbunclemania:robin_mask",
    "starbunclemania:wyrm_degree",
    "starbunclemania:star_saddle",
    "starbunclemania:star_sword",
    "starbunclemania:star_wand",
];

/// Tracked machine state stored in the mod's server-side world registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Machine {
    FluidJar(FluidTank),
    FluidSourcelink(FluidSourcelinkState),
    SourceCondenser(SourceCondenserState),
    Mixer(DualFluidTank),
    WixieStation(WixieStation),
}

impl Machine {
    pub fn for_block(block_id: &str) -> Option<Self> {
        match block_id {
            BLOCK_FLUID_JAR => Some(Self::FluidJar(FluidTank::new(FLUID_JAR_CAPACITY))),
            BLOCK_FLUID_SOURCELINK => Some(Self::FluidSourcelink(FluidSourcelinkState::new())),
            BLOCK_SOURCE_CONDENSER => Some(Self::SourceCondenser(SourceCondenserState::new())),
            BLOCK_MIXER_WIXIE => Some(Self::Mixer(DualFluidTank::new())),
            other => WixieStation::from_block_id(other).map(Self::WixieStation),
        }
    }

    pub fn summary(&self) -> String {
        match self {
            Self::FluidJar(t) => match t.fluid() {
                Some(f) => format!("Fluid Jar: {}/{} mB of {}", t.amount(), t.capacity(), f),
                None => format!("Fluid Jar: empty (0/{} mB)", t.capacity()),
            },
            Self::FluidSourcelink(s) => {
                let tank = match s.tank.fluid() {
                    Some(f) => format!("{}/{} mB {}", s.tank.amount(), s.tank.capacity(), f),
                    None => format!("empty (0/{} mB)", s.tank.capacity()),
                };
                format!(
                    "Fluid Sourcelink: source {}/{} | tank {}",
                    s.source,
                    s.max_source(),
                    tank
                )
            }
            Self::SourceCondenser(c) => {
                let state = if c.disabled { "disabled" } else { "active" };
                format!(
                    "Source Condenser ({}): {}/{} mB {}",
                    state,
                    c.tank.amount(),
                    c.tank.capacity(),
                    SOURCE_FLUID_ID
                )
            }
            Self::Mixer(d) => format!(
                "Wixie's Mixer: water {}/{} mB | milk {}/{} mB",
                d.water.amount(),
                d.water.capacity(),
                d.milk.amount(),
                d.milk.capacity()
            ),
            Self::WixieStation(ws) => match ws.requires_optional_mod() {
                Some(dep) => format!("{} (compat: {} not loaded)", ws.display_name(), dep),
                None => format!("{} (standalone)", ws.display_name()),
            },
        }
    }
}

/// Deterministic world-level simulation container for all Starbunclemania machines.
#[derive(Debug, Clone, Default)]
pub struct MachineWorld {
    pub rates: FluidSourceRates,
    pub condense_cost: u32,
    pub machines: BTreeMap<[i32; 3], Machine>,
}

impl MachineWorld {
    pub fn new() -> Self {
        Self {
            rates: FluidSourceRates::with_defaults(),
            condense_cost: SOURCE_CONDENSER_COST,
            machines: BTreeMap::new(),
        }
    }

    /// Ensure a machine entry exists at `pos` matching `block_id`.
    pub fn ensure(&mut self, pos: [i32; 3], block_id: &str) -> bool {
        if self.machines.contains_key(&pos) {
            return true;
        }
        if let Some(m) = Machine::for_block(block_id) {
            self.machines.insert(pos, m);
            true
        } else {
            false
        }
    }

    /// Remove a machine at `pos`.
    pub fn remove(&mut self, pos: [i32; 3]) -> Option<Machine> {
        self.machines.remove(&pos)
    }

    /// Fill a tank-bearing machine at `pos`. Returns accepted mB.
    pub fn fill_at(&mut self, pos: [i32; 3], fluid: &str, amount: u32) -> u32 {
        match self.machines.get_mut(&pos) {
            Some(Machine::FluidJar(t)) => t.fill(fluid, amount, false),
            Some(Machine::FluidSourcelink(s)) => s.tank.fill(fluid, amount, false),
            Some(Machine::SourceCondenser(c)) => c.tank.fill(fluid, amount, false),
            Some(Machine::Mixer(d)) => d.fill(fluid, amount, false),
            _ => 0,
        }
    }

    /// Advance the machine at `pos` by one simulation cycle.
    /// Returns a human-readable summary of what happened (if anything).
    pub fn tick_machine(&mut self, pos: [i32; 3], game_time: u64, force: bool) -> Option<String> {
        let below_pos = [pos[0], pos[1] - 1, pos[2]];
        match self.machines.get(&pos)?.clone() {
            Machine::FluidSourcelink(mut sl) => {
                if !force && game_time % FLUID_SOURCELINK_TICK_INTERVAL != 0 {
                    return None;
                }
                let mut below_tank = match self.machines.get(&below_pos) {
                    Some(Machine::FluidJar(t)) => Some(t.clone()),
                    Some(Machine::SourceCondenser(c)) => Some(c.tank.clone()),
                    _ => None,
                };
                let gained = sl.tick_cycle(&self.rates, below_tank.as_mut());
                if let Some(updated_below) = below_tank {
                    match self.machines.get_mut(&below_pos) {
                        Some(Machine::FluidJar(t)) => *t = updated_below,
                        Some(Machine::SourceCondenser(c)) => c.tank = updated_below,
                        _ => {}
                    }
                }
                self.machines.insert(pos, Machine::FluidSourcelink(sl));
                if gained > 0 {
                    Some(format!("generated {} source", gained))
                } else {
                    None
                }
            }
            Machine::SourceCondenser(mut cond) => {
                if !force && game_time % SOURCE_CONDENSER_TICK_INTERVAL != 0 {
                    return None;
                }
                // Find a linked sourcelink or any sourcelink within 6 blocks (Manhattan <= 6)
                let source_pos = cond
                    .linked_provider
                    .filter(|p| matches!(self.machines.get(p), Some(Machine::FluidSourcelink(_))))
                    .or_else(|| {
                        self.machines.iter().find_map(|(p, m)| {
                            let dist = (p[0] - pos[0]).abs()
                                + (p[1] - pos[1]).abs()
                                + (p[2] - pos[2]).abs();
                            if dist <= 6
                                && let Machine::FluidSourcelink(sl) = m
                                && sl.source >= self.condense_cost
                            {
                                Some(*p)
                            } else {
                                None
                            }
                        })
                    });
                let available = source_pos
                    .and_then(|p| match self.machines.get(&p) {
                        Some(Machine::FluidSourcelink(sl)) => Some(sl.source),
                        _ => None,
                    })
                    .unwrap_or(0);
                let mut below_tank = match self.machines.get(&below_pos) {
                    Some(Machine::FluidJar(t)) => Some(t.clone()),
                    _ => None,
                };
                let (produced, spent) =
                    cond.tick_cycle(self.condense_cost, below_tank.as_mut(), available);
                if spent > 0
                    && let Some(sp) = source_pos
                    && let Some(Machine::FluidSourcelink(sl)) = self.machines.get_mut(&sp)
                {
                    sl.extract_source(spent, false);
                }
                if let Some(updated_below) = below_tank
                    && let Some(Machine::FluidJar(t)) = self.machines.get_mut(&below_pos)
                {
                    *t = updated_below;
                }
                self.machines.insert(pos, Machine::SourceCondenser(cond));
                if produced > 0 {
                    Some(format!("condensed {} mB ({} source spent)", produced, spent))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Count machines by category for `status` reporting.
    pub fn counts(&self) -> (usize, usize, usize, usize, u64) {
        let mut jars = 0;
        let mut sourcelinks = 0;
        let mut condensers = 0;
        let mut mixers = 0;
        let mut total_source = 0u64;
        for m in self.machines.values() {
            match m {
                Machine::FluidJar(_) => jars += 1,
                Machine::FluidSourcelink(s) => {
                    sourcelinks += 1;
                    total_source += s.source as u64;
                }
                Machine::SourceCondenser(_) => condensers += 1,
                Machine::Mixer(_) => mixers += 1,
                Machine::WixieStation(_) => {}
            }
        }
        (jars, sourcelinks, condensers, mixers, total_source)
    }
}
