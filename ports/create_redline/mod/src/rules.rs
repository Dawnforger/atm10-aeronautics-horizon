//! Pure-Rust domain rules for Create: Redline (`create_redline`).
//!
//! Shared directly between the Horizon mod and `tests/logic` (zero Horizon deps).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Speed tiers matching upstream `KineticTier.java`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KineticTier {
    Base = 0,
    Allthemodium = 1,
    Vibranium = 2,
    Unobtainium = 3,
}

impl KineticTier {
    pub const ALL: [KineticTier; 4] = [
        KineticTier::Base,
        KineticTier::Allthemodium,
        KineticTier::Vibranium,
        KineticTier::Unobtainium,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            KineticTier::Base => "base",
            KineticTier::Allthemodium => "allthemodium",
            KineticTier::Vibranium => "vibranium",
            KineticTier::Unobtainium => "unobtainium",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            KineticTier::Base => "Base",
            KineticTier::Allthemodium => "Allthemodium",
            KineticTier::Vibranium => "Vibranium",
            KineticTier::Unobtainium => "Unobtainium",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "base" | "plain" | "vanilla" => Some(KineticTier::Base),
            "allthemodium" | "atm" => Some(KineticTier::Allthemodium),
            "vibranium" | "vib" => Some(KineticTier::Vibranium),
            "unobtainium" | "unob" | "uno" => Some(KineticTier::Unobtainium),
            _ => None,
        }
    }

    /// `256 -> 1024 -> 4096 -> 16384` with default config (`base = 256, mult = 4`).
    pub fn max_rpm(self, base_max_rpm: u32, multiplier: u32) -> u32 {
        let mut cap = base_max_rpm;
        for _ in 0..(self as u32) {
            cap = cap.saturating_mul(multiplier.max(2));
        }
        cap
    }

    /// Steam Redliner output speed: `base_output` for untiered, else one doubling past
    /// the previous tier's cap (`512 / 2048 / 8192` by default).
    pub fn turbine_rpm(self, base_output_rpm: u32, base_max_rpm: u32, multiplier: u32) -> u32 {
        match self {
            KineticTier::Base => base_output_rpm,
            KineticTier::Allthemodium => KineticTier::Base
                .max_rpm(base_max_rpm, multiplier)
                .saturating_mul(2),
            KineticTier::Vibranium => KineticTier::Allthemodium
                .max_rpm(base_max_rpm, multiplier)
                .saturating_mul(2),
            KineticTier::Unobtainium => KineticTier::Vibranium
                .max_rpm(base_max_rpm, multiplier)
                .saturating_mul(2),
        }
    }

    pub fn at_least(self, other: KineticTier) -> bool {
        self as u8 >= other as u8
    }

    /// RGB color used for action-bar/chat badges & visual tinting.
    pub fn rgb(self) -> u32 {
        match self {
            KineticTier::Base => 0xAAAAAA,
            KineticTier::Allthemodium => 0xEBAE2A,
            KineticTier::Vibranium => 0x2ED698,
            KineticTier::Unobtainium => 0xB04EF5,
        }
    }
}

/// Configurable server & client parameters matching `RedlineConfig.java`.
#[derive(Clone, Debug, PartialEq)]
pub struct RedlineConfig {
    pub base_max_rpm: u32,
    pub tier_multiplier: u32,
    pub strict_attachment: bool,
    pub turbine_multiplier: f64,
    pub turbine_output_rpm: u32,
    pub turbine_water_per_tick: u32,
    pub steam_engine_capacity_su: f64,
    pub max_visual_rpm: f32,
    pub belt_max_item_rpm: u32,
}

impl Default for RedlineConfig {
    fn default() -> Self {
        Self {
            base_max_rpm: 256,
            tier_multiplier: 4,
            strict_attachment: true,
            turbine_multiplier: 4.0,
            turbine_output_rpm: 256,
            turbine_water_per_tick: 200,
            steam_engine_capacity_su: 1024.0,
            max_visual_rpm: 256.0,
            belt_max_item_rpm: 256,
        }
    }
}

impl RedlineConfig {
    /// Vanilla Create 3x3x3 tank boiler baseline SU:
    /// 3x3x3 tank caps boiler level at 6 (`27 / 4`), 9 engines share 6 levels:
    /// `6 * 16 RPM * steam_engine_capacity_su = 98,304 SU` with default Create settings.
    pub fn steam_engine_baseline_su(&self) -> f64 {
        6.0 * 16.0 * self.steam_engine_capacity_su
    }

    /// Steam Redliner total stress capacity (`393,216 SU` at default `4.0x`).
    pub fn turbine_capacity_su(&self) -> f64 {
        self.steam_engine_baseline_su() * self.turbine_multiplier
    }
}

/// Light level mapping matching upstream `GlowLevels.java`:
/// `512->3, 1024->5, 2048->8, 4096->10, 8192->13, 16384->15`.
pub const GLOW_LIGHT: [u8; 7] = [0, 3, 5, 8, 10, 13, 15];

pub fn glow_step(abs_rpm: f32, base_max_rpm: u32) -> u8 {
    let base = base_max_rpm.max(1) as f32;
    if abs_rpm <= base + 0.01 {
        return 0;
    }
    let ratio = (abs_rpm / base).max(1.0);
    let doublings = ratio.log2().ceil() as i32;
    doublings.clamp(0, 6) as u8
}

pub fn glow_light_level(step: u8) -> u8 {
    GLOW_LIGHT[step.min(6) as usize]
}

/// Clamps visual rotation speed so high-RPM parts glow instead of strobing.
pub fn visual_speed_clamp(rpm: f32, max_visual_rpm: f32) -> f32 {
    if max_visual_rpm <= 0.0 || !max_visual_rpm.is_finite() {
        return rpm;
    }
    rpm.clamp(-max_visual_rpm, max_visual_rpm)
}

/// Axis of a kinetic block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    pub fn as_str(self) -> &'static str {
        match self {
            Axis::X => "x",
            Axis::Y => "y",
            Axis::Z => "z",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "x" => Some(Axis::X),
            "y" => Some(Axis::Y),
            "z" => Some(Axis::Z),
            _ => None,
        }
    }

    pub fn unit(self) -> [f32; 3] {
        match self {
            Axis::X => [1.0, 0.0, 0.0],
            Axis::Y => [0.0, 1.0, 0.0],
            Axis::Z => [0.0, 0.0, 1.0],
        }
    }

    pub fn step_axis(step: [i32; 3]) -> Option<(Axis, i32)> {
        match step {
            [1, 0, 0] => Some((Axis::X, 1)),
            [-1, 0, 0] => Some((Axis::X, -1)),
            [0, 1, 0] => Some((Axis::Y, 1)),
            [0, -1, 0] => Some((Axis::Y, -1)),
            [0, 0, 1] => Some((Axis::Z, 1)),
            [0, 0, -1] => Some((Axis::Z, -1)),
            _ => None,
        }
    }
}

/// Which kind of Redline block sits at a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PartKind {
    Shaft,
    Cogwheel,
    LargeCogwheel,
    Gearbox,
    SteamRedliner,
    ExternalMachine,
}

impl PartKind {
    pub fn is_cog(self) -> bool {
        matches!(self, PartKind::Cogwheel | PartKind::LargeCogwheel)
    }

    pub fn is_transmission(self) -> bool {
        matches!(
            self,
            PartKind::Shaft | PartKind::Cogwheel | PartKind::LargeCogwheel | PartKind::Gearbox
        )
    }

    pub fn gear_radius(self) -> f32 {
        match self {
            PartKind::LargeCogwheel => 2.0,
            _ => 1.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PartKind::Shaft => "Shaft",
            PartKind::Cogwheel => "Cogwheel",
            PartKind::LargeCogwheel => "Large Cogwheel",
            PartKind::Gearbox => "Gearbox",
            PartKind::SteamRedliner => "Steam Redliner",
            PartKind::ExternalMachine => "Machine",
        }
    }
}

/// Six facing directions for the Steam Redliner and structural offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    Up,
    Down,
    North,
    South,
    East,
    West,
}

impl Face {
    pub const ALL: [Face; 6] = [
        Face::Up,
        Face::Down,
        Face::North,
        Face::South,
        Face::East,
        Face::West,
    ];

    pub const TURBINE_ALLOWED: [Face; 5] = [
        Face::Up,
        Face::North,
        Face::South,
        Face::East,
        Face::West,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Face::Up => "up",
            Face::Down => "down",
            Face::North => "north",
            Face::South => "south",
            Face::East => "east",
            Face::West => "west",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "up" => Some(Face::Up),
            "down" => Some(Face::Down),
            "north" => Some(Face::North),
            "south" => Some(Face::South),
            "east" => Some(Face::East),
            "west" => Some(Face::West),
            _ => None,
        }
    }

    pub fn normal(self) -> [i32; 3] {
        match self {
            Face::Up => [0, 1, 0],
            Face::Down => [0, -1, 0],
            Face::North => [0, 0, -1],
            Face::South => [0, 0, 1],
            Face::East => [1, 0, 0],
            Face::West => [-1, 0, 0],
        }
    }

    pub fn opposite(self) -> Face {
        match self {
            Face::Up => Face::Down,
            Face::Down => Face::Up,
            Face::North => Face::South,
            Face::South => Face::North,
            Face::East => Face::West,
            Face::West => Face::East,
        }
    }

    pub fn axis(self) -> Axis {
        match self {
            Face::East | Face::West => Axis::X,
            Face::Up | Face::Down => Axis::Y,
            Face::North | Face::South => Axis::Z,
        }
    }
}

/// Returns the 8 surrounding housing block positions in the plane perpendicular to `axis`,
/// paired with the direction pointing back toward `core`.
pub fn housing_positions(core: [i32; 3], axis: Axis) -> Vec<([i32; 3], Face)> {
    let (u, v) = match axis {
        Axis::X => ([0, 1, 0], [0, 0, 1]),
        Axis::Y => ([1, 0, 0], [0, 0, 1]),
        Axis::Z => ([1, 0, 0], [0, 1, 0]),
    };
    let mut out = Vec::with_capacity(8);
    for du in -1..=1 {
        for dv in -1..=1 {
            if du == 0 && dv == 0 {
                continue;
            }
            let pos = [
                core[0] + u[0] * du + v[0] * dv,
                core[1] + u[1] * du + v[1] * dv,
                core[2] + u[2] * du + v[2] * dv,
            ];
            let to_core = if du.abs() >= dv.abs() {
                let d = [-u[0] * du.signum(), -u[1] * du.signum(), -u[2] * du.signum()];
                normal_to_face(d)
            } else {
                let d = [-v[0] * dv.signum(), -v[1] * dv.signum(), -v[2] * dv.signum()];
                normal_to_face(d)
            };
            out.push((pos, to_core));
        }
    }
    out
}

fn normal_to_face(n: [i32; 3]) -> Face {
    match n {
        [0, 1, 0] => Face::Up,
        [0, -1, 0] => Face::Down,
        [0, 0, -1] => Face::North,
        [0, 0, 1] => Face::South,
        [1, 0, 0] => Face::East,
        _ => Face::West,
    }
}

/// Boiler validation status matching `SteamRedlinerBlockEntity.Status`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoilerStatus {
    Running,
    NoTank,
    WrongSize,
    Misaligned,
    SharedBoiler,
    NeedsSuperheat,
    NoWater,
    EnginesAttached,
}

impl BoilerStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            BoilerStatus::Running => "Running",
            BoilerStatus::NoTank => "No Create fluid tank behind turbine",
            BoilerStatus::WrongSize => "Tank must be exactly 3x3x3",
            BoilerStatus::Misaligned => "Turbine must be centered on a tank face",
            BoilerStatus::SharedBoiler => "Only one Steam Redliner allowed per boiler",
            BoilerStatus::NeedsSuperheat => "All 9 blaze burners beneath must be SEETHING",
            BoilerStatus::NoWater => "Insufficient water in boiler tank",
            BoilerStatus::EnginesAttached => "Remove Create steam engines from this boiler",
        }
    }
}

/// Inputs extracted from the world to validate a Steam Redliner's boiler.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoilerProbe {
    pub tank_behind: bool,
    pub tank_size: [i32; 3],
    pub centered_on_face: bool,
    pub other_turbines: usize,
    pub seething_burners: usize,
    pub steam_engines_attached: usize,
    pub has_water: bool,
}

pub fn validate_boiler(probe: &BoilerProbe) -> BoilerStatus {
    if !probe.tank_behind {
        return BoilerStatus::NoTank;
    }
    if probe.tank_size != [3, 3, 3] {
        return BoilerStatus::WrongSize;
    }
    if !probe.centered_on_face {
        return BoilerStatus::Misaligned;
    }
    if probe.other_turbines > 0 {
        return BoilerStatus::SharedBoiler;
    }
    if probe.steam_engines_attached > 0 {
        return BoilerStatus::EnginesAttached;
    }
    if probe.seething_burners < 9 {
        return BoilerStatus::NeedsSuperheat;
    }
    if !probe.has_water {
        return BoilerStatus::NoWater;
    }
    BoilerStatus::Running
}

/// Returns the 27 block positions of a 3x3x3 tank starting at `min_corner`.
pub fn boiler_tank_cells(min_corner: [i32; 3]) -> Vec<[i32; 3]> {
    let mut cells = Vec::with_capacity(27);
    for dx in 0..3 {
        for dy in 0..3 {
            for dz in 0..3 {
                cells.push([min_corner[0] + dx, min_corner[1] + dy, min_corner[2] + dz]);
            }
        }
    }
    cells
}

/// Computes the expected 3x3x3 tank min-corner if a turbine at `core` facing `facing`
/// is properly centered on one of its 5 valid faces (4 sides or top).
pub fn expected_tank_min_corner(core: [i32; 3], facing: Face) -> Option<[i32; 3]> {
    if facing == Face::Down {
        return None;
    }
    let back = facing.opposite().normal();
    // Centre of the 3x3x3 tank is 2 blocks behind the turbine core.
    let centre = [core[0] + back[0] * 2, core[1] + back[1] * 2, core[2] + back[2] * 2];
    Some([centre[0] - 1, centre[1] - 1, centre[2] - 1])
}

/// Returns the 9 burner positions directly underneath a 3x3x3 tank.
pub fn boiler_burner_cells(min_corner: [i32; 3]) -> Vec<[i32; 3]> {
    let mut out = Vec::with_capacity(9);
    for dx in 0..3 {
        for dz in 0..3 {
            out.push([min_corner[0] + dx, min_corner[1] - 1, min_corner[2] + dz]);
        }
    }
    out
}

/// A kinetic node in the Redline solver graph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RedlineNode {
    pub kind: PartKind,
    pub tier: KineticTier,
    pub axis: Axis,
    pub facing: Face,
    pub generated_rpm: f32,
    pub stress_capacity: f32,
    pub stress_impact: f32,
}

/// Rule 2: attachment check between two adjacent nodes.
/// - Axial connections between a shaft and a gear/gearbox require `shaft.tier >= target.tier`
///   when `strict_attachment` is enabled.
/// - Cog-to-cog meshing is NOT tier-gated so players can always gear back down.
/// - Machines/generators accept any tier.
pub fn can_link(a: &RedlineNode, b: &RedlineNode, step: [i32; 3], strict_attachment: bool) -> bool {
    let Some((step_axis, step_sign)) = Axis::step_axis(step) else {
        return false;
    };

    // Gearbox connects to any face perpendicular to its closed axis (its own axis).
    let a_has_shaft = node_has_shaft(a, step_axis, step_sign);
    let b_has_shaft = node_has_shaft(b, step_axis, -step_sign);

    if a_has_shaft && b_has_shaft {
        if strict_attachment && a.kind.is_transmission() && b.kind.is_transmission() {
            // Shaft feeding a gear/gearbox must be at least as strong.
            let a_is_gear_like = a.kind.is_cog() || a.kind == PartKind::Gearbox;
            let b_is_gear_like = b.kind.is_cog() || b.kind == PartKind::Gearbox;
            if a.kind == PartKind::Shaft && b_is_gear_like && !a.tier.at_least(b.tier) {
                return false;
            }
            if b.kind == PartKind::Shaft && a_is_gear_like && !b.tier.at_least(a.tier) {
                return false;
            }
        }
        return true;
    }

    // Small cog <-> Small cog meshing (same axis, side-by-side perpendicular to axis).
    if a.kind == PartKind::Cogwheel
        && b.kind == PartKind::Cogwheel
        && a.axis == b.axis
        && step_axis != a.axis
    {
        return true;
    }

    // Small cog <-> Large cog or Large <-> Large: perpendicular axes (diagonal or direct).
    if a.kind.is_cog() && b.kind.is_cog() && a.axis == b.axis && step_axis != a.axis {
        // Same-axis side-by-side meshing works for equal cogs (or mixed radii for simplified grid).
        return true;
    }

    false
}

fn node_has_shaft(node: &RedlineNode, step_axis: Axis, step_sign: i32) -> bool {
    match node.kind {
        PartKind::Gearbox => step_axis != node.axis,
        PartKind::SteamRedliner => {
            let n = node.facing.normal();
            node.facing.axis() == step_axis
                && (n[0] + n[1] + n[2]) == step_sign
        }
        _ => node.axis == step_axis,
    }
}

/// Speed transmission ratio from `a` to `b` across `step`.
pub fn transmission_ratio(a: &RedlineNode, b: &RedlineNode, step: [i32; 3]) -> Option<f32> {
    let Some((step_axis, step_sign)) = Axis::step_axis(step) else {
        return None;
    };
    let a_shaft = node_has_shaft(a, step_axis, step_sign);
    let b_shaft = node_has_shaft(b, step_axis, -step_sign);

    if a_shaft && b_shaft {
        // Gearbox reverses perpendicular faces in vanilla Create.
        let sign = if (a.kind == PartKind::Gearbox) ^ (b.kind == PartKind::Gearbox) {
            -1.0
        } else {
            1.0
        };
        return Some(sign);
    }

    if a.kind.is_cog() && b.kind.is_cog() && a.axis == b.axis && step_axis != a.axis {
        return Some(-(a.kind.gear_radius() / b.kind.gear_radius()));
    }

    None
}

/// Resolved kinetic state at a single block position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedNode {
    pub signed_rpm: f32,
    pub capacity_su: f32,
    pub impact_su: f32,
    pub overstressed: bool,
    pub conflicted: bool,
    pub overspeed: bool,
    pub glow: u8,
}

/// Solves all connected components in `nodes` applying Rule 1 (overspeed) and Rule 2 (attachment).
pub fn solve_networks(
    nodes: &BTreeMap<[i32; 3], RedlineNode>,
    cfg: &RedlineConfig,
) -> (BTreeMap<[i32; 3], ResolvedNode>, Vec<[i32; 3]>) {
    let mut results = BTreeMap::new();
    let mut visited = BTreeSet::new();
    let mut overspeed_breaks = Vec::new();

    for &start in nodes.keys() {
        if visited.contains(&start) {
            continue;
        }
        // BFS connected component
        let mut comp = BTreeSet::new();
        let mut queue = VecDeque::new();
        comp.insert(start);
        visited.insert(start);
        queue.push_back(start);

        while let Some(pos) = queue.pop_front() {
            let a = &nodes[&pos];
            for face in Face::ALL {
                let step = face.normal();
                let next = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
                if let Some(b) = nodes.get(&next)
                    && can_link(a, b, step, cfg.strict_attachment)
                    && comp.insert(next)
                {
                    visited.insert(next);
                    queue.push_back(next);
                }
            }
        }

        // Totals + sources
        let mut capacity = 0.0_f32;
        let mut impact = 0.0_f32;
        let mut assigned: BTreeMap<[i32; 3], f32> = BTreeMap::new();
        let mut sq = VecDeque::new();
        for &pos in &comp {
            let n = &nodes[&pos];
            capacity += n.stress_capacity.max(0.0);
            impact += n.stress_impact.max(0.0);
            if n.generated_rpm != 0.0 && n.generated_rpm.is_finite() {
                assigned.insert(pos, n.generated_rpm);
                sq.push_back(pos);
            }
        }

        let mut conflicted = false;
        while let Some(pos) = sq.pop_front() {
            let a = &nodes[&pos];
            let a_rpm = assigned[&pos];
            for face in Face::ALL {
                let step = face.normal();
                let next = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
                if !comp.contains(&next) {
                    continue;
                }
                let b = &nodes[&next];
                if !can_link(a, b, step, cfg.strict_attachment) {
                    continue;
                }
                let Some(ratio) = transmission_ratio(a, b, step) else {
                    continue;
                };
                let cand = a_rpm * ratio;
                if !cand.is_finite() {
                    conflicted = true;
                    continue;
                }
                match assigned.get(&next) {
                    None => {
                        assigned.insert(next, cand);
                        sq.push_back(next);
                    }
                    Some(&existing)
                        if (existing - cand).abs() > 1e-3 * (1.0 + existing.abs().max(cand.abs())) =>
                    {
                        conflicted = true;
                    }
                    _ => {}
                }
            }
        }

        let overstressed = impact > capacity;
        for &pos in &comp {
            let n = &nodes[&pos];
            let rpm = if !conflicted && !overstressed {
                assigned.get(&pos).copied().unwrap_or(0.0)
            } else {
                0.0
            };
            let cap = if n.kind.is_transmission() {
                n.tier.max_rpm(cfg.base_max_rpm, cfg.tier_multiplier)
            } else {
                KineticTier::Unobtainium.max_rpm(cfg.base_max_rpm, cfg.tier_multiplier)
            };
            let is_overspeed = n.kind.is_transmission() && rpm.abs() > cap as f32 + 0.01;
            if is_overspeed {
                overspeed_breaks.push(pos);
            }
            let glow = if n.kind.is_transmission() {
                glow_step(rpm.abs(), cfg.base_max_rpm)
            } else {
                0
            };
            results.insert(
                pos,
                ResolvedNode {
                    signed_rpm: rpm,
                    capacity_su: capacity,
                    impact_su: impact,
                    overstressed,
                    conflicted,
                    overspeed: is_overspeed,
                    glow,
                },
            );
        }
    }

    (results, overspeed_breaks)
}
