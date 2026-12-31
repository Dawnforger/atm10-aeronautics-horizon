//! Pure-Rust domain rules for Lumen Lance (`lumenlance`).
//!
//! Shared directly between the Horizon mod and `tests/logic` (zero Horizon deps).

use std::collections::BTreeSet;

// ---------------------------------------------------------------------------
// Component tiers
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CapacitorTier {
    Basic,
    Reinforced,
    Resonant,
    Hyper,
    Singularity,
}

impl CapacitorTier {
    pub const ALL: [CapacitorTier; 5] = [
        CapacitorTier::Basic,
        CapacitorTier::Reinforced,
        CapacitorTier::Resonant,
        CapacitorTier::Hyper,
        CapacitorTier::Singularity,
    ];

    pub fn key(self) -> &'static str {
        match self {
            CapacitorTier::Basic => "basic",
            CapacitorTier::Reinforced => "reinforced",
            CapacitorTier::Resonant => "resonant",
            CapacitorTier::Hyper => "hyper",
            CapacitorTier::Singularity => "singularity",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CapacitorTier::Basic => "Basic Capacitor",
            CapacitorTier::Reinforced => "Reinforced Capacitor",
            CapacitorTier::Resonant => "Resonant Capacitor",
            CapacitorTier::Hyper => "Hyper Capacitor",
            CapacitorTier::Singularity => "Singularity Capacitor",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "basic" | "basic_capacitor" => Some(CapacitorTier::Basic),
            "reinforced" | "reinforced_capacitor" => Some(CapacitorTier::Reinforced),
            "resonant" | "resonant_capacitor" => Some(CapacitorTier::Resonant),
            "hyper" | "hyper_capacitor" => Some(CapacitorTier::Hyper),
            "singularity" | "singularity_capacitor" => Some(CapacitorTier::Singularity),
            _ => None,
        }
    }

    pub fn max_fe_per_tick(self) -> u64 {
        match self {
            CapacitorTier::Basic => 4_000,
            CapacitorTier::Reinforced => 40_000,
            CapacitorTier::Resonant => 200_000,
            CapacitorTier::Hyper => 1_000_000,
            CapacitorTier::Singularity => 20_000_000,
        }
    }

    pub fn buffer_fe(self) -> u64 {
        self.max_fe_per_tick() * 20
    }

    pub fn overcharge_cap(self) -> f64 {
        match self {
            CapacitorTier::Basic => 1.0,
            CapacitorTier::Reinforced => 1.5,
            CapacitorTier::Resonant => 2.0,
            CapacitorTier::Hyper => 2.5,
            CapacitorTier::Singularity => 8.0,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&c| c == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LensTier {
    Glass,
    Quartz,
    Emerald,
    Diamond,
    EndCrystal,
}

impl LensTier {
    pub const ALL: [LensTier; 5] = [
        LensTier::Glass,
        LensTier::Quartz,
        LensTier::Emerald,
        LensTier::Diamond,
        LensTier::EndCrystal,
    ];

    pub fn key(self) -> &'static str {
        match self {
            LensTier::Glass => "glass",
            LensTier::Quartz => "quartz",
            LensTier::Emerald => "emerald",
            LensTier::Diamond => "diamond",
            LensTier::EndCrystal => "end_crystal",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LensTier::Glass => "Glass Lens",
            LensTier::Quartz => "Quartz Lens",
            LensTier::Emerald => "Emerald Lens",
            LensTier::Diamond => "Diamond Lens",
            LensTier::EndCrystal => "End Crystal Lens",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "glass" | "glass_lens" => Some(LensTier::Glass),
            "quartz" | "quartz_lens" => Some(LensTier::Quartz),
            "emerald" | "emerald_lens" => Some(LensTier::Emerald),
            "diamond" | "diamond_lens" => Some(LensTier::Diamond),
            "end_crystal" | "endcrystal" | "end_crystal_lens" => Some(LensTier::EndCrystal),
            _ => None,
        }
    }

    pub fn max_radius(self) -> i32 {
        match self {
            LensTier::Glass => 1,
            LensTier::Quartz => 2,
            LensTier::Emerald => 3,
            LensTier::Diamond => 5,
            LensTier::EndCrystal => 8,
        }
    }

    pub fn max_length(self) -> i32 {
        match self {
            LensTier::Glass => 16,
            LensTier::Quartz => 32,
            LensTier::Emerald => 40,
            LensTier::Diamond => 48,
            LensTier::EndCrystal => 64,
        }
    }

    pub fn blast_radius(self) -> i32 {
        match self {
            LensTier::Glass => 1,
            LensTier::Quartz => 2,
            LensTier::Emerald => 4,
            LensTier::Diamond => 6,
            LensTier::EndCrystal => 8,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&l| l == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FilterTier {
    Basic,
    Advanced,
    Arcane,
}

impl FilterTier {
    pub const ALL: [FilterTier; 3] = [
        FilterTier::Basic,
        FilterTier::Advanced,
        FilterTier::Arcane,
    ];

    pub fn key(self) -> &'static str {
        match self {
            FilterTier::Basic => "basic",
            FilterTier::Advanced => "advanced",
            FilterTier::Arcane => "arcane",
        }
    }

    pub fn rule_slots(self) -> usize {
        match self {
            FilterTier::Basic => 0,
            FilterTier::Advanced => 9,
            FilterTier::Arcane => 27,
        }
    }

    pub fn allows_mode(self, mode: FiringMode) -> bool {
        match self {
            FilterTier::Basic => matches!(mode, FiringMode::Channel | FiringMode::Pulse),
            FilterTier::Advanced | FilterTier::Arcane => true,
        }
    }

    pub fn allowed_modes(self) -> &'static [FiringMode] {
        match self {
            FilterTier::Basic => &[FiringMode::Channel, FiringMode::Pulse],
            FilterTier::Advanced | FilterTier::Arcane => &[
                FiringMode::Channel,
                FiringMode::Pulse,
                FiringMode::Projectile,
            ],
        }
    }

    pub fn next(self) -> Self {
        match self {
            FilterTier::Basic => FilterTier::Advanced,
            FilterTier::Advanced => FilterTier::Arcane,
            FilterTier::Arcane => FilterTier::Basic,
        }
    }
}

// ---------------------------------------------------------------------------
// Firing modes, shapes, particles, roles
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FiringMode {
    Channel,
    Pulse,
    Projectile,
}

impl FiringMode {
    pub fn as_str(self) -> &'static str {
        match self {
            FiringMode::Channel => "channel",
            FiringMode::Pulse => "pulse",
            FiringMode::Projectile => "projectile",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FiringMode::Channel => "Channel",
            FiringMode::Pulse => "Pulse",
            FiringMode::Projectile => "Projectile",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "channel" | "beam" => Some(FiringMode::Channel),
            "pulse" | "burst" => Some(FiringMode::Pulse),
            "projectile" | "bolt" | "aoe" => Some(FiringMode::Projectile),
            _ => None,
        }
    }

    pub fn comparator_base(self) -> u8 {
        match self {
            FiringMode::Channel => 1,
            FiringMode::Pulse => 2,
            FiringMode::Projectile => 3,
        }
    }

    pub fn next_allowed(self, tier: FilterTier) -> Self {
        let allowed = tier.allowed_modes();
        let idx = allowed.iter().position(|&m| m == self).unwrap_or(0);
        allowed[(idx + 1) % allowed.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BeamShape {
    Solid,
    Helix,
    Ringed,
    Pulsing,
}

impl BeamShape {
    pub const ALL: [BeamShape; 4] = [
        BeamShape::Solid,
        BeamShape::Helix,
        BeamShape::Ringed,
        BeamShape::Pulsing,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            BeamShape::Solid => "solid",
            BeamShape::Helix => "helix",
            BeamShape::Ringed => "ringed",
            BeamShape::Pulsing => "pulsing",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BeamShape::Solid => "Solid",
            BeamShape::Helix => "Helix",
            BeamShape::Ringed => "Ringed",
            BeamShape::Pulsing => "Pulsing",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "solid" => Some(BeamShape::Solid),
            "helix" => Some(BeamShape::Helix),
            "ringed" => Some(BeamShape::Ringed),
            "pulsing" => Some(BeamShape::Pulsing),
            _ => None,
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ParticleSet {
    None,
    Sparks,
    Embers,
    Motes,
}

impl ParticleSet {
    pub const ALL: [ParticleSet; 4] = [
        ParticleSet::None,
        ParticleSet::Sparks,
        ParticleSet::Embers,
        ParticleSet::Motes,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ParticleSet::None => "none",
            ParticleSet::Sparks => "sparks",
            ParticleSet::Embers => "embers",
            ParticleSet::Motes => "motes",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuleAction {
    Destroy,
    Pass,
    Stop,
}

impl RuleAction {
    pub fn as_str(self) -> &'static str {
        match self {
            RuleAction::Destroy => "destroy",
            RuleAction::Pass => "pass",
            RuleAction::Stop => "stop",
        }
    }

    pub fn next(self) -> Self {
        match self {
            RuleAction::Destroy => RuleAction::Pass,
            RuleAction::Pass => RuleAction::Stop,
            RuleAction::Stop => RuleAction::Destroy,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropMode {
    Collect,
    Void,
    Ground,
}

impl DropMode {
    pub fn as_str(self) -> &'static str {
        match self {
            DropMode::Collect => "collect",
            DropMode::Void => "void",
            DropMode::Ground => "ground",
        }
    }

    pub fn next(self) -> Self {
        match self {
            DropMode::Collect => DropMode::Void,
            DropMode::Void => DropMode::Ground,
            DropMode::Ground => DropMode::Collect,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FaceRole {
    Trigger,
    Mode,
    Output,
    None,
}

impl FaceRole {
    pub fn label(self) -> &'static str {
        match self {
            FaceRole::Trigger => "Trigger",
            FaceRole::Mode => "Mode",
            FaceRole::Output => "Output",
            FaceRole::None => "None",
        }
    }

    pub fn next(self) -> Self {
        match self {
            FaceRole::Trigger => FaceRole::Mode,
            FaceRole::Mode => FaceRole::Output,
            FaceRole::Output => FaceRole::None,
            FaceRole::None => FaceRole::Trigger,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    North,
    South,
    East,
    West,
    Up,
    Down,
}

impl Facing {
    pub const ALL: [Facing; 6] = [
        Facing::North,
        Facing::South,
        Facing::East,
        Facing::West,
        Facing::Up,
        Facing::Down,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Facing::North => "north",
            Facing::South => "south",
            Facing::East => "east",
            Facing::West => "west",
            Facing::Up => "up",
            Facing::Down => "down",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "north" => Some(Facing::North),
            "south" => Some(Facing::South),
            "east" => Some(Facing::East),
            "west" => Some(Facing::West),
            "up" => Some(Facing::Up),
            "down" => Some(Facing::Down),
            _ => None,
        }
    }

    pub fn normal(self) -> [i32; 3] {
        match self {
            Facing::North => [0, 0, -1],
            Facing::South => [0, 0, 1],
            Facing::East => [1, 0, 0],
            Facing::West => [-1, 0, 0],
            Facing::Up => [0, 1, 0],
            Facing::Down => [0, -1, 0],
        }
    }

    pub fn basis(self) -> ([i32; 3], [i32; 3]) {
        match self {
            Facing::East | Facing::West => ([0, 1, 0], [0, 0, 1]),
            Facing::Up | Facing::Down => ([1, 0, 0], [0, 0, 1]),
            Facing::North | Facing::South => ([1, 0, 0], [0, 1, 0]),
        }
    }
}

/// Default face roles matching `docs/design.md` §4.2:
/// back = Output, left = Mode, every other face = Trigger.
pub fn default_face_roles() -> [FaceRole; 5] {
    // [Back, Left, Right, Top, Bottom]
    [
        FaceRole::Output,
        FaceRole::Mode,
        FaceRole::Trigger,
        FaceRole::Trigger,
        FaceRole::Trigger,
    ]
}

pub fn emitter_comparator_output(mode: FiringMode, firing: bool) -> u8 {
    mode.comparator_base() + if firing { 8 } else { 0 }
}

pub fn uplink_comparator_output(paid: f64, total: f64) -> u8 {
    if total <= 0.0 || paid <= 0.0 {
        return 0;
    }
    ((paid / total).clamp(0.0, 1.0) * 15.0).round() as u8
}

// ---------------------------------------------------------------------------
// Server math matching BeamMath.java
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct BeamConfig {
    pub beam_cost_constant: f64,
    pub bolt_cost_constant: f64,
    pub orbital_cost_constant: f64,
    pub block_break_cost_per_hardness: f64,
    pub damage_per_sqrt_fe: f64,
    pub max_damage_per_hit: f32,
    pub channel_ramp_per_second: f64,
    pub channel_max_ramp: f64,
    pub pulse_min_charge_ticks: u32,
    pub pulse_max_charge_ticks: u32,
    pub pulse_burst_ticks: u32,
    pub pulse_cooldown_ticks: u32,
    pub bolt_interval_ticks: u32,
    pub blocks_per_tick: usize,
    pub orbital_charge_ticks: u32,
    pub orbital_max_range: f64,
    pub designator_range: i32,
}

impl Default for BeamConfig {
    fn default() -> Self {
        Self {
            beam_cost_constant: 980.0, // r=8, L=64 -> ~2.0M FE/t base
            bolt_cost_constant: 15_000.0,
            orbital_cost_constant: 40_000.0,
            block_break_cost_per_hardness: 250.0,
            damage_per_sqrt_fe: 0.06,
            max_damage_per_hit: 200.0,
            channel_ramp_per_second: 1.02,
            channel_max_ramp: 4.0,
            pulse_min_charge_ticks: 20,
            pulse_max_charge_ticks: 60,
            pulse_burst_ticks: 10,
            pulse_cooldown_ticks: 20,
            bolt_interval_ticks: 3,
            blocks_per_tick: 128,
            orbital_charge_ticks: 100,
            orbital_max_range: 512.0,
            designator_range: 256,
        }
    }
}

pub fn beam_cost(radius: i32, length: i32, cfg: &BeamConfig) -> f64 {
    let r = radius.max(1) as f64;
    let l = length.max(1) as f64;
    cfg.beam_cost_constant * r * r * r * (l / 16.0)
}

pub fn bolt_cost(blast_radius: i32, cfg: &BeamConfig) -> f64 {
    let r = blast_radius.max(1) as f64;
    cfg.bolt_cost_constant * r * r * r
}

pub fn orbital_cost(radius: i32, depth: i32, cfg: &BeamConfig) -> f64 {
    let r = radius.max(1) as f64;
    let d = depth.max(1) as f64;
    cfg.orbital_cost_constant * r * r * r * d
}

pub fn block_break_cost(hardness: f32, cfg: &BeamConfig) -> f64 {
    cfg.block_break_cost_per_hardness * hardness.max(0.0) as f64
}

pub fn hit_damage(fe_spent: f64, multiplier: f64, cfg: &BeamConfig) -> f32 {
    let dmg = cfg.damage_per_sqrt_fe * fe_spent.max(0.0).sqrt() * multiplier;
    dmg.min(cfg.max_damage_per_hit as f64) as f32
}

pub fn channel_ramp(firing_ticks: u32, cfg: &BeamConfig) -> f64 {
    let ramp = cfg
        .channel_ramp_per_second
        .powf(firing_ticks as f64 / 20.0);
    ramp.min(cfg.channel_max_ramp)
}

pub fn pulse_charge_ticks(radius: i32, largest_radius: i32, cfg: &BeamConfig) -> u32 {
    let t = if largest_radius <= 1 {
        1.0
    } else {
        ((radius - 1) as f64 / (largest_radius - 1) as f64).clamp(0.0, 1.0)
    };
    let min = cfg.pulse_min_charge_ticks as f64;
    let max = cfg.pulse_max_charge_ticks.max(cfg.pulse_min_charge_ticks) as f64;
    (min + (max - min) * t).round() as u32
}

/// Computes the largest radius `<= requested` affordable with `available_fe` (brownout shrinking).
/// Returns `0` if not even radius 1 can fire.
pub fn brownout_radius(requested: i32, length: i32, available_fe: f64, cfg: &BeamConfig) -> i32 {
    for r in (1..=requested.max(1)).rev() {
        if available_fe >= beam_cost(r, length, cfg) {
            return r;
        }
    }
    0
}

pub fn overcharge_multiplier(
    base_cost: f64,
    available_fe: f64,
    overcharge_cap: f64,
) -> f64 {
    if base_cost <= 0.0 || available_fe <= base_cost {
        return 1.0;
    }
    (available_fe / base_cost).clamp(1.0, overcharge_cap.max(1.0))
}

/// Analog redstone sizing: strength `1..=15` scales radius `1..=set_radius`.
pub fn analog_radius(set_radius: i32, signal: u8) -> i32 {
    if signal == 0 {
        return 0;
    }
    let s = signal.clamp(1, 15) as f32 / 15.0;
    (set_radius.max(1) as f32 * s).round().max(1.0) as i32
}

// ---------------------------------------------------------------------------
// Filter rules & matching
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterRule {
    pub pattern: String,
    pub action: RuleAction,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BeamLook {
    pub primary_rgb: u32,
    pub secondary_rgb: u32,
    pub shape: BeamShape,
    pub particles: ParticleSet,
}

impl Default for BeamLook {
    fn default() -> Self {
        Self {
            primary_rgb: 0x38D9FF,
            secondary_rgb: 0xFFFFFF,
            shape: BeamShape::Helix,
            particles: ParticleSet::Sparks,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilterSettings {
    pub break_blocks: bool,
    pub damage_entities: bool,
    pub mode_lock: Option<FiringMode>,
    pub drop_mode: DropMode,
    pub look: BeamLook,
    pub block_rules: Vec<FilterRule>,
    pub entity_rules: Vec<FilterRule>,
}

impl Default for FilterSettings {
    fn default() -> Self {
        Self {
            break_blocks: true,
            damage_entities: true,
            mode_lock: None,
            drop_mode: DropMode::Collect,
            look: BeamLook::default(),
            block_rules: Vec::new(),
            entity_rules: Vec::new(),
        }
    }
}

impl FilterSettings {
    /// Evaluates a block ID (and optional tags) top-to-bottom; first match wins.
    pub fn eval_block(&self, block_id: &str, tags: &BTreeSet<String>) -> RuleAction {
        for rule in &self.block_rules {
            if matches_target(&rule.pattern, block_id, tags, None) {
                return rule.action;
            }
        }
        if self.break_blocks {
            RuleAction::Destroy
        } else {
            RuleAction::Stop
        }
    }

    /// Evaluates an entity ID + category (`$players`, `$hostile`, `$passive`, `$items`, `$vehicles`, `$crew`).
    pub fn eval_entity(&self, entity_id: &str, category: &str) -> RuleAction {
        let empty = BTreeSet::new();
        for rule in &self.entity_rules {
            if matches_target(&rule.pattern, entity_id, &empty, Some(category)) {
                return rule.action;
            }
        }
        if self.damage_entities {
            RuleAction::Destroy
        } else {
            RuleAction::Pass
        }
    }

    /// Presets for quick configuration via `/lumenlance filter_preset`.
    pub fn preset(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "miner" => Some(Self {
                break_blocks: true,
                damage_entities: false,
                mode_lock: Some(FiringMode::Channel),
                drop_mode: DropMode::Collect,
                look: BeamLook {
                    primary_rgb: 0x38D9FF,
                    secondary_rgb: 0x99F0FF,
                    shape: BeamShape::Solid,
                    particles: ParticleSet::Sparks,
                },
                block_rules: vec![
                    FilterRule {
                        pattern: "#c:ores".to_owned(),
                        action: RuleAction::Pass,
                    },
                    FilterRule {
                        pattern: "minecraft:obsidian".to_owned(),
                        action: RuleAction::Stop,
                    },
                ],
                entity_rules: vec![FilterRule {
                    pattern: "$players".to_owned(),
                    action: RuleAction::Pass,
                }],
            }),
            "weapon" => Some(Self {
                break_blocks: false,
                damage_entities: true,
                mode_lock: Some(FiringMode::Channel),
                drop_mode: DropMode::Void,
                look: BeamLook {
                    primary_rgb: 0xFF2848,
                    secondary_rgb: 0xFFAA30,
                    shape: BeamShape::Helix,
                    particles: ParticleSet::Embers,
                },
                block_rules: vec![FilterRule {
                    pattern: "minecraft:glass".to_owned(),
                    action: RuleAction::Pass,
                }],
                entity_rules: vec![
                    FilterRule {
                        pattern: "$crew".to_owned(),
                        action: RuleAction::Pass,
                    },
                    FilterRule {
                        pattern: "$hostile".to_owned(),
                        action: RuleAction::Destroy,
                    },
                ],
            }),
            "siege" => Some(Self {
                break_blocks: true,
                damage_entities: true,
                mode_lock: Some(FiringMode::Projectile),
                drop_mode: DropMode::Void,
                look: BeamLook {
                    primary_rgb: 0xB84CFF,
                    secondary_rgb: 0xFF55E0,
                    shape: BeamShape::Ringed,
                    particles: ParticleSet::Motes,
                },
                block_rules: Vec::new(),
                entity_rules: Vec::new(),
            }),
            _ => None,
        }
    }
}

pub fn matches_target(
    pattern: &str,
    id: &str,
    tags: &BTreeSet<String>,
    entity_category: Option<&str>,
) -> bool {
    let p = pattern.trim();
    if p.is_empty() {
        return false;
    }
    if let Some(tag) = p.strip_prefix('#') {
        return tags.contains(tag);
    }
    if let Some(ns) = p.strip_prefix('@') {
        return id.split_once(':').is_some_and(|(m, _)| m == ns);
    }
    if p.starts_with('$') {
        return entity_category.is_some_and(|c| c.eq_ignore_ascii_case(p));
    }
    id == p
}

// ---------------------------------------------------------------------------
// Beam disc & sphere geometry
// ---------------------------------------------------------------------------

/// Generates 2D disc offsets `(du, dv)` within `radius`, sorted center-outward.
pub fn disc_offsets(radius: i32) -> Vec<(i32, i32)> {
    let r = radius.max(0);
    let r2 = r * r;
    let mut out = Vec::new();
    for du in -r..=r {
        for dv in -r..=r {
            if du * du + dv * dv <= r2 {
                out.push((du, dv));
            }
        }
    }
    out.sort_by_key(|&(du, dv)| (du * du + dv * dv, du.abs(), dv.abs()));
    out
}

/// Generates 3D sphere offsets `(dx, dy, dz)` within `radius`, sorted center-outward.
pub fn sphere_offsets(radius: i32) -> Vec<[i32; 3]> {
    let r = radius.max(0);
    let r2 = r * r;
    let mut out = Vec::new();
    for dx in -r..=r {
        for dy in -r..=r {
            for dz in -r..=r {
                if dx * dx + dy * dy + dz * dz <= r2 {
                    out.push([dx, dy, dz]);
                }
            }
        }
    }
    out.sort_by_key(|&[x, y, z]| x * x + y * y + z * z);
    out
}

/// Converts a 0xRRGGBB color into normalized linear RGB `[r, g, b]` for WGSL shaders.
pub fn rgb_to_f32(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
    ]
}

/// Pulse mode state machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PulsePhase {
    Idle,
    Charging { ticks: u32, needed: u32 },
    Bursting { ticks_left: u32 },
    Cooldown { ticks_left: u32 },
}

impl PulsePhase {
    /// Advances the pulse state machine by one tick given `rising_edge`.
    /// Returns `true` when the beam should actively fire this tick.
    pub fn step(
        &mut self,
        rising_edge: bool,
        radius: i32,
        max_radius: i32,
        cfg: &BeamConfig,
    ) -> bool {
        match *self {
            PulsePhase::Idle => {
                if rising_edge {
                    let needed = pulse_charge_ticks(radius, max_radius, cfg);
                    *self = PulsePhase::Charging { ticks: 0, needed };
                }
                false
            }
            PulsePhase::Charging { ticks, needed } => {
                if ticks + 1 >= needed {
                    *self = PulsePhase::Bursting {
                        ticks_left: cfg.pulse_burst_ticks,
                    };
                } else {
                    *self = PulsePhase::Charging {
                        ticks: ticks + 1,
                        needed,
                    };
                }
                false
            }
            PulsePhase::Bursting { ticks_left } => {
                if ticks_left <= 1 {
                    *self = PulsePhase::Cooldown {
                        ticks_left: cfg.pulse_cooldown_ticks,
                    };
                } else {
                    *self = PulsePhase::Bursting {
                        ticks_left: ticks_left - 1,
                    };
                }
                true
            }
            PulsePhase::Cooldown { ticks_left } => {
                if ticks_left <= 1 {
                    *self = PulsePhase::Idle;
                } else {
                    *self = PulsePhase::Cooldown {
                        ticks_left: ticks_left - 1,
                    };
                }
                false
            }
        }
    }
}

/// Blocks immune to beams/bolts/strikes (matches `data/lumenlance/tags/block/beam_immune.json`).
pub fn is_beam_immune(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:bedrock"
            | "minecraft:barrier"
            | "minecraft:end_portal_frame"
            | "minecraft:end_portal"
            | "minecraft:end_gateway"
            | "minecraft:nether_portal"
            | "minecraft:command_block"
            | "minecraft:chain_command_block"
            | "minecraft:repeating_command_block"
            | "minecraft:structure_block"
            | "minecraft:structure_void"
            | "minecraft:jigsaw"
            | "minecraft:reinforced_deepslate"
            | "minecraft:light"
    )
}
