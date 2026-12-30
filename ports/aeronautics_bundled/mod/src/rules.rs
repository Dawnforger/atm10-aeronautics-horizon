//! Pure domain rules and exact Create Aeronautics 1.3.2 constants (zero Horizon types).

/// Mod identifier used in Horizon manifests.
pub const MOD_ID: &str = "aeronautics_bundled";

/// In-game namespaces owned by this bundled port.
pub const NAMESPACES: [&str; 3] = ["aeronautics", "offroad", "simulated"];

/// Expected total registered blocks across all three bundled modules.
pub const TOTAL_BLOCKS: usize = 141;

/// Expected total standalone (non-block) items across all three bundled modules.
pub const TOTAL_STANDALONE_ITEMS: usize = 17;

/// Expected total kept vanilla-clean crafting recipes across all three bundled modules.
pub const TOTAL_RECIPES: usize = 39;

/// Standard Minecraft dye color prefixes in longest-first order for prefix matching.
pub const DYE_COLORS: [&str; 16] = [
    "light_blue",
    "light_gray",
    "magenta",
    "yellow",
    "orange",
    "purple",
    "white",
    "black",
    "brown",
    "green",
    "lime",
    "pink",
    "gray",
    "cyan",
    "blue",
    "red",
];

/// Compute the recolored block ID when right-clicking a dyeable block with a vanilla dye.
pub fn dye_variant(block_id: &str, held_item_id: &str) -> Option<String> {
    let color = held_item_id
        .strip_prefix("minecraft:")?
        .strip_suffix("_dye")?;
    if !DYE_COLORS.contains(&color) {
        return None;
    }
    let (ns, path) = block_id.split_once(':')?;
    let current = DYE_COLORS
        .iter()
        .find(|c| path.starts_with(*c) && path.as_bytes().get(c.len()) == Some(&b'_'))?;
    let suffix = &path[current.len() + 1..];
    if !matches!(
        suffix,
        "envelope" | "envelope_encased_shaft" | "symmetric_sail" | "nameplate" | "portable_engine"
    ) {
        return None;
    }
    if *current == color {
        return None;
    }
    Some(format!("{ns}:{color}_{suffix}"))
}

/// Default Minecraft gravitational acceleration (m/s^2 equivalent in Horizon ticks).
pub const GRAVITY: f64 = 9.81;

/// Sea-level air density factor (dimensionless normalized baseline).
pub const SEA_LEVEL_Y: f64 = 64.0;

/// Exact Create Aeronautics 1.3.2 `AeroPhysics` config defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AeroPhysicsDefaults {
    pub mounted_potato_cannon_recoil: f32,
    pub propeller_bearing_thrust: f32,
    pub propeller_bearing_airflow: f32,
    pub wooden_propeller_thrust: f32,
    pub wooden_propeller_airflow: f32,
    pub andesite_propeller_thrust: f32,
    pub andesite_propeller_airflow: f32,
    pub smart_propeller_thrust: f32,
    pub smart_propeller_airflow: f32,
    pub hot_air_strength: f32,
    pub steam_strength: f32,
}

impl Default for AeroPhysicsDefaults {
    fn default() -> Self {
        Self {
            mounted_potato_cannon_recoil: 0.2,
            propeller_bearing_thrust: 0.2,
            propeller_bearing_airflow: 0.05,
            wooden_propeller_thrust: 1.0,
            wooden_propeller_airflow: 0.1,
            andesite_propeller_thrust: 1.0,
            andesite_propeller_airflow: 0.1,
            smart_propeller_thrust: 1.0,
            smart_propeller_airflow: 0.1,
            hot_air_strength: 1.5,
            steam_strength: 1.5,
        }
    }
}

/// Exact Create Offroad 1.3.2 `OffroadBlockConfigs` defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffroadDefaults {
    pub borehead_search_radius: f32,
    pub borehead_stall_recovery_ticks: u32,
    pub borehead_stalling_enabled: bool,
    pub borehead_rotation_divisor: f32,
}

impl Default for OffroadDefaults {
    fn default() -> Self {
        Self {
            borehead_search_radius: 1.5,
            borehead_stall_recovery_ticks: 10,
            borehead_stalling_enabled: true,
            borehead_rotation_divisor: 4.0,
        }
    }
}

/// Exact Create Simulated 1.3.2 `SimPhysics` & `SimBlockConfigs` defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimPhysicsDefaults {
    pub redstone_magnet_strength: f32,
    pub redstone_magnet_linear_clamp: f32,
    pub redstone_magnet_angular_clamp: f32,
    pub docking_connector_strength: f32,
    pub docking_connector_linear_clamp: f32,
    pub docking_connector_angular_clamp: f32,
    pub docking_connector_angle_tolerance_deg: f32,
    pub docking_connector_distance_tolerance: f32,
    pub docking_connector_fe_capacity: u32,
    pub docking_connector_fe_throughput: u32,
    pub swivel_bearing_stiffness: f32,
    pub swivel_bearing_friction: f32,
    pub swivel_bearing_damping: f32,
    pub swivel_bearing_max_speed_rpm: f32,
    pub handle_max_force: f32,
    pub physics_staff_linear_stiffness: f32,
    pub physics_staff_linear_damping: f32,
    pub physics_staff_angular_stiffness: f32,
    pub physics_staff_angular_damping: f32,
    pub optical_sensor_max_range: u32,
    pub laser_pointer_max_range: u32,
    pub max_rope_range: f32,
    pub max_rope_stretch_pct: f32,
    pub max_rope_zipline_angle_deg: f32,
}

impl Default for SimPhysicsDefaults {
    fn default() -> Self {
        Self {
            redstone_magnet_strength: 1000.0,
            redstone_magnet_linear_clamp: 500.0,
            redstone_magnet_angular_clamp: 50.0,
            docking_connector_strength: 1000.0,
            docking_connector_linear_clamp: 500.0,
            docking_connector_angular_clamp: 50.0,
            docking_connector_angle_tolerance_deg: 20.0,
            docking_connector_distance_tolerance: 0.5,
            docking_connector_fe_capacity: 10_000,
            docking_connector_fe_throughput: 10_000,
            swivel_bearing_stiffness: 1600.0,
            swivel_bearing_friction: 0.3,
            swivel_bearing_damping: 40.0,
            swivel_bearing_max_speed_rpm: 96.0,
            handle_max_force: 120.0,
            physics_staff_linear_stiffness: 2650.0,
            physics_staff_linear_damping: 125.0,
            physics_staff_angular_stiffness: 10_000.0,
            physics_staff_angular_damping: 850.0,
            optical_sensor_max_range: 15,
            laser_pointer_max_range: 100,
            max_rope_range: 40.0,
            max_rope_stretch_pct: 25.0,
            max_rope_zipline_angle_deg: 85.0,
        }
    }
}

/// Which bundled module owns a block or item id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subsystem {
    Aeronautics,
    Offroad,
    Simulated,
}

/// Physics properties for one registered block, derived from MIT-licensed
/// `physics_block_properties/*.json` and `floating_materials/*.json`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockProperties {
    pub subsystem: Subsystem,
    pub mass: f64,
    pub volume: f64,
    pub drag_scale: f64,
    pub is_airtight: bool,
    pub is_levitite: bool,
    pub is_signal_source: bool,
}

/// Validate a Horizon resource path or namespaced id.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Return true if `id` belongs to one of this port's three namespaces.
pub fn is_owned_id(id: &str) -> bool {
    NAMESPACES.iter().any(|ns| id.starts_with(ns) && id.as_bytes().get(ns.len()) == Some(&b':'))
}

/// Human-readable subsystem name.
pub fn subsystem_of(id: &str) -> Option<Subsystem> {
    if id.starts_with("aeronautics:") {
        Some(Subsystem::Aeronautics)
    } else if id.starts_with("offroad:") {
        Some(Subsystem::Offroad)
    } else if id.starts_with("simulated:") {
        Some(Subsystem::Simulated)
    } else {
        None
    }
}

/// Return physics properties for a block id (including `docking_connector` extended state).
pub fn block_properties(id: &str, extended_or_assembled: bool) -> BlockProperties {
    let subsystem = subsystem_of(id).unwrap_or(Subsystem::Simulated);
    let path = id.split_once(':').map(|(_, p)| p).unwrap_or(id);

    // Exact overrides from data/simulated/physics_block_properties/*.json
    if id == "simulated:docking_connector" {
        let (m, v) = if extended_or_assembled { (0.5, 0.5) } else { (1.0, 1.0) };
        return BlockProperties {
            subsystem,
            mass: m,
            volume: v,
            drag_scale: 1.0,
            is_airtight: false,
            is_levitite: false,
            is_signal_source: false,
        };
    }
    if id == "simulated:paired_docking_connector" {
        return BlockProperties {
            subsystem,
            mass: 0.5,
            volume: 0.5,
            drag_scale: 1.0,
            is_airtight: false,
            is_levitite: false,
            is_signal_source: false,
        };
    }
    if id == "simulated:swivel_bearing" {
        return BlockProperties {
            subsystem,
            mass: if extended_or_assembled { 0.75 } else { 1.0 },
            volume: 1.0,
            drag_scale: 1.0,
            is_airtight: false,
            is_levitite: false,
            is_signal_source: false,
        };
    }

    // Exact overrides from data/aeronautics/physics_block_properties/*.json
    if path.contains("levitite") && path != "levitite_blend" {
        return BlockProperties {
            subsystem,
            mass: 2.0,
            volume: 1.0,
            drag_scale: 1.0,
            is_airtight: false,
            is_levitite: true,
            is_signal_source: false,
        };
    }
    if path.contains("envelope") {
        return BlockProperties {
            subsystem,
            mass: 0.25,
            volume: 1.0,
            drag_scale: 0.33,
            is_airtight: true,
            is_levitite: false,
            is_signal_source: false,
        };
    }

    let is_signal_source = is_redstone_source_block(id);
    let mass = if path.contains("propeller") {
        1.5
    } else if path.contains("burner") || path.contains("steam_vent") || path.contains("portable_engine") {
        2.5
    } else if subsystem == Subsystem::Offroad {
        3.0
    } else if path.contains("sail") || path.contains("nameplate") {
        0.3
    } else if path.contains("handle") || path.contains("throttle") {
        0.4
    } else if path.contains("magnet") || path.contains("assembler") {
        2.2
    } else {
        1.0
    };

    BlockProperties {
        subsystem,
        mass,
        volume: 1.0,
        drag_scale: if path.contains("sail") { 1.6 } else { 1.0 },
        is_airtight: path.contains("envelope"),
        is_levitite: false,
        is_signal_source,
    }
}

/// True if a block outputs a redstone signal in Horizon's `is_signal_source` / `block_signal` hooks.
pub fn is_redstone_source_block(id: &str) -> bool {
    matches!(
        id,
        "simulated:altitude_sensor"
            | "simulated:velocity_sensor"
            | "simulated:gimbal_sensor"
            | "simulated:optical_sensor"
            | "simulated:laser_sensor"
            | "simulated:throttle_lever"
            | "simulated:directional_linked_receiver"
            | "simulated:modulating_linked_receiver"
            | "simulated:redstone_accumulator"
            | "simulated:redstone_inductor"
    )
}

/// Normalized atmospheric density at altitude `y` (1.0 at sea level, tapering above Y=64, clamped [0.1, 1.25]).
pub fn air_density_at_y(y: f64) -> f64 {
    let delta = y - SEA_LEVEL_Y;
    let raw = (-delta / 240.0).exp();
    raw.clamp(0.1, 1.25)
}

/// 3D rigid-body flight state used by virtual contraption simulation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightState {
    pub pos: [f64; 3],
    pub vel: [f64; 3],
    pub mass: f64,
    pub drag_coeff: f64,
    pub yaw_deg: f64,
    pub pitch_deg: f64,
}

impl FlightState {
    pub fn new(pos: [f64; 3], mass: f64, drag_coeff: f64) -> Self {
        Self {
            pos,
            vel: [0.0; 3],
            mass: mass.max(0.1),
            drag_coeff: drag_coeff.max(0.05),
            yaw_deg: 0.0,
            pitch_deg: 0.0,
        }
    }

    /// Integrate one fixed timestep `dt` (seconds) with thrust, buoyancy/lift, gravity, and quadratic drag.
    pub fn step(&mut self, dt: f64, thrust: [f64; 3], vertical_lift: f64, extra_drag: f64) {
        if dt <= 0.0 {
            return;
        }
        let density = air_density_at_y(self.pos[1]);
        let drag_factor = (self.drag_coeff * density + extra_drag).max(0.0);

        let fx = thrust[0] - drag_factor * self.vel[0] * self.vel[0].abs();
        let fy = thrust[1] + vertical_lift - self.mass * GRAVITY - drag_factor * self.vel[1] * self.vel[1].abs();
        let fz = thrust[2] - drag_factor * self.vel[2] * self.vel[2].abs();

        let inv_m = 1.0 / self.mass;
        self.vel[0] = (self.vel[0] + fx * inv_m * dt).clamp(-200.0, 200.0);
        self.vel[1] = (self.vel[1] + fy * inv_m * dt).clamp(-200.0, 200.0);
        self.vel[2] = (self.vel[2] + fz * inv_m * dt).clamp(-200.0, 200.0);

        self.pos[0] += self.vel[0] * dt;
        self.pos[1] = (self.pos[1] + self.vel[1] * dt).clamp(-128.0, 1024.0);
        self.pos[2] += self.vel[2] * dt;
    }

    /// Current scalar speed.
    pub fn speed(&self) -> f64 {
        (self.vel[0] * self.vel[0] + self.vel[1] * self.vel[1] + self.vel[2] * self.vel[2]).sqrt()
    }
}

/// Convert a block/item identifier like `aeronautics:propeller_bearing` to a clean display label.
pub fn block_label(id: &str) -> String {
    let path = id.split_once(':').map(|(_, p)| p).unwrap_or(id);
    path.split('_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
