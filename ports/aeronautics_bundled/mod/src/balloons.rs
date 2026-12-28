//! Pure-Rust hot-air balloon, steam vent, levitite, and End Sea physics (zero Horizon types).

use std::collections::{HashSet, VecDeque};

/// Exact `AeroBlockConfigs` defaults from Create Aeronautics 1.3.2.
pub const HOT_AIR_BURNER_MAX_HOT_AIR: u32 = 500;
pub const HOT_AIR_BURNER_MAX_RANGE: u32 = 80;
pub const STEAM_VENT_MAX_HOT_AIR: u32 = 5000;
pub const STEAM_VENT_MAX_RANGE: u32 = 80;
pub const HOT_AIR_STRENGTH: f64 = 1.5;
pub const STEAM_STRENGTH: f64 = 1.5;

/// Exact `data/aeronautics/floating_materials/levitite.json` parameters.
pub const LEVITITE_LIFT_STRENGTH: f64 = 10.0;
pub const LEVITITE_TRANSITION_SPEED: f64 = 3.0;
pub const LEVITITE_SLOW_VERT_FRICTION: f64 = 2.0;
pub const LEVITITE_FAST_VERT_FRICTION: f64 = 0.1;
pub const LEVITITE_SLOW_HORIZ_FRICTION: f64 = 1.5;
pub const LEVITITE_FAST_HORIZ_FRICTION: f64 = 0.05;
pub const LEVITITE_PREVENT_SELF_LIFT: bool = true;

/// Exact `data/aeronautics/floating_materials/simple_drag.json` parameters.
pub const SIMPLE_DRAG_VERT_FRICTION: f64 = 1.0;
pub const SIMPLE_DRAG_HORIZ_FRICTION: f64 = 1.0;
pub const BALLOON_FLOATING_SCALE: f64 = 0.33;

/// Exact `data/simulated/end_sea/*.json` definitions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EndSeaSpec {
    pub dimension: &'static str,
    pub priority: i32,
    pub start_y: f64,
    pub depth_gradient: f64,
    pub drag: f64,
}

pub const END_SEA_SPECS: [EndSeaSpec; 2] = [
    EndSeaSpec {
        dimension: "minecraft:the_end",
        priority: 1,
        start_y: -40.0,
        depth_gradient: 1.0,
        drag: 1.0,
    },
    EndSeaSpec {
        dimension: "aether:the_aether",
        priority: 1,
        start_y: 1.0,
        depth_gradient: 1.0,
        drag: 1.0,
    },
];

/// Heater type for hot-air / steam lifting gas providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaterKind {
    AdjustableBurner,
    SteamVent,
}

/// Output lifting gas amount for a heater set to discrete power step `0..=4` (0%, 25%, 50%, 75%, 100%).
pub fn heater_output(kind: HeaterKind, power_step: u8) -> u32 {
    let step = power_step.min(4) as u32;
    let max = match kind {
        HeaterKind::AdjustableBurner => HOT_AIR_BURNER_MAX_HOT_AIR,
        HeaterKind::SteamVent => STEAM_VENT_MAX_HOT_AIR,
    };
    (max * step) / 4
}

/// Effective buoyancy lift force produced by heated gas volume and air density.
pub fn balloon_buoyancy_force(gas_amount: u32, air_density: f64, is_steam: bool) -> f64 {
    let strength = if is_steam { STEAM_STRENGTH } else { HOT_AIR_STRENGTH };
    (gas_amount as f64) * 0.08 * strength * air_density.clamp(0.1, 1.25)
}

/// Compute levitite lift and velocity damping forces for `count` levitite blocks.
///
/// Mirrors `levitite.json`:
/// - `lift_strength = 10` per block
/// - transitions from `slow_*_friction` to `fast_*_friction` around `transition_speed = 3`
/// - scales friction with gravity when enabled
pub fn levitite_lift_and_drag(
    block_count: u32,
    vel: [f64; 3],
    gravity_scale: f64,
) -> (f64, [f64; 3]) {
    if block_count == 0 {
        return (0.0, [0.0; 3]);
    }
    let lift = (block_count as f64) * LEVITITE_LIFT_STRENGTH;
    let g = gravity_scale.max(0.0);
    let blend = |speed: f64, slow: f64, fast: f64| -> f64 {
        let t = (speed.abs() / LEVITITE_TRANSITION_SPEED).clamp(0.0, 1.0);
        (slow + (fast - slow) * t) * g
    };
    let n = block_count as f64;
    let drag = [
        -vel[0] * blend(vel[0], LEVITITE_SLOW_HORIZ_FRICTION, LEVITITE_FAST_HORIZ_FRICTION) * n * 0.1,
        -vel[1] * blend(vel[1], LEVITITE_SLOW_VERT_FRICTION, LEVITITE_FAST_VERT_FRICTION) * n * 0.1,
        -vel[2] * blend(vel[2], LEVITITE_SLOW_HORIZ_FRICTION, LEVITITE_FAST_HORIZ_FRICTION) * n * 0.1,
    ];
    (lift, drag)
}

/// Compute End Sea upward buoyancy and drag force for a given dimension, altitude `y`, and vertical velocity `vy`.
pub fn end_sea_force(dimension: &str, y: f64, vy: f64) -> (f64, f64) {
    let Some(spec) = END_SEA_SPECS.iter().find(|s| s.dimension == dimension) else {
        return (0.0, 0.0);
    };
    if y >= spec.start_y {
        return (0.0, 0.0);
    }
    let depth = spec.start_y - y;
    let buoyancy = depth * spec.depth_gradient;
    let drag = -vy * spec.drag;
    (buoyancy, drag)
}

/// Result of a 3D balloon cavity flood fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CavityResult {
    pub volume: usize,
    pub leaked: bool,
    pub sealed_faces: usize,
}

/// Flood-fill a 3D balloon cavity from `origin`.
///
/// `is_wall(pos)` returns `true` for airtight blocks (e.g. `#aeronautics:airtight`).
/// Stops and marks `leaked = true` if the cavity exceeds `max_blocks`.
pub fn flood_fill_cavity<F>(origin: [i32; 3], max_blocks: usize, mut is_wall: F) -> CavityResult
where
    F: FnMut([i32; 3]) -> bool,
{
    if is_wall(origin) || max_blocks == 0 {
        return CavityResult { volume: 0, leaked: false, sealed_faces: 0 };
    }
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    visited.insert(origin);
    queue.push_back(origin);
    let mut sealed_faces = 0usize;
    let dirs = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

    while let Some([x, y, z]) = queue.pop_front() {
        for [dx, dy, dz] in dirs {
            let next = [x + dx, y + dy, z + dz];
            if visited.contains(&next) {
                continue;
            }
            if is_wall(next) {
                sealed_faces += 1;
            } else {
                if visited.len() >= max_blocks {
                    return CavityResult { volume: visited.len(), leaked: true, sealed_faces };
                }
                visited.insert(next);
                queue.push_back(next);
            }
        }
    }

    CavityResult { volume: visited.len(), leaked: false, sealed_faces }
}
