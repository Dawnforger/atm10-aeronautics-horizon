//! Pure-Rust Create Offroad tire, suspension, and borehead mechanics (zero Horizon types).

/// Exact `OffroadBlockConfigs` defaults from Create Offroad 1.3.2.
pub const BOREHEAD_SEARCH_RADIUS: f64 = 1.5;
pub const BOREHEAD_STALL_RECOVERY_TICKS: u32 = 10;
pub const BOREHEAD_STALLING_ENABLED: bool = true;
pub const BOREHEAD_ROTATION_DIVISOR: f64 = 4.0;

/// Exact `TireLike` radius specification.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TireSpec {
    pub id: &'static str,
    pub radius: f64,
    pub max_load: f64,
    pub suspension_stiffness: f64,
    pub suspension_damping: f64,
    pub traction: f64,
}

/// All four playable tire items + wheel-like entries from `TireLike.java`.
pub const TIRE_SPECS: [TireSpec; 7] = [
    TireSpec {
        id: "offroad:small_tire",
        radius: 0.75,
        max_load: 120.0,
        suspension_stiffness: 900.0,
        suspension_damping: 70.0,
        traction: 0.92,
    },
    TireSpec {
        id: "offroad:tire",
        radius: 0.96875,
        max_load: 240.0,
        suspension_stiffness: 1400.0,
        suspension_damping: 95.0,
        traction: 1.0,
    },
    TireSpec {
        id: "offroad:large_tire",
        radius: 1.25,
        max_load: 420.0,
        suspension_stiffness: 2100.0,
        suspension_damping: 130.0,
        traction: 1.12,
    },
    TireSpec {
        id: "offroad:monstrous_tire",
        radius: 2.0,
        max_load: 900.0,
        suspension_stiffness: 3600.0,
        suspension_damping: 200.0,
        traction: 1.28,
    },
    TireSpec {
        id: "offroad:rockcutting_wheel",
        radius: 1.0,
        max_load: 300.0,
        suspension_stiffness: 2000.0,
        suspension_damping: 120.0,
        traction: 1.35,
    },
    TireSpec {
        id: "create:crushing_wheel",
        radius: 1.0,
        max_load: 260.0,
        suspension_stiffness: 1800.0,
        suspension_damping: 110.0,
        traction: 0.85,
    },
    TireSpec {
        id: "create:flywheel",
        radius: 1.375,
        max_load: 380.0,
        suspension_stiffness: 2400.0,
        suspension_damping: 140.0,
        traction: 0.65,
    },
];

/// Look up a `TireSpec` by id (accepts `offroad:tire`, bare `tire`, or `<x:id>`-prefixed `minecraft:tire`).
pub fn tire_spec(id: &str) -> Option<&'static TireSpec> {
    let bare = id
        .strip_prefix("minecraft:")
        .or_else(|| id.strip_prefix("offroad:"))
        .unwrap_or(id);
    TIRE_SPECS
        .iter()
        .find(|t| t.id == id || t.id.split_once(':').map(|(_, p)| p) == Some(bare))
}

/// Linear ground speed (m/s) of a wheel of radius `r` spinning at `rpm`.
pub fn rolling_speed(rpm: f64, radius: f64) -> f64 {
    let omega = rpm * std::f64::consts::TAU / 60.0;
    omega * radius.max(0.0)
}

/// Spring-damper suspension normal force (clamped >= 0 since tires only push, never pull the ground).
pub fn suspension_force(compression: f64, compression_vel: f64, spec: &TireSpec) -> f64 {
    let comp = compression.clamp(0.0, spec.radius);
    let raw = comp * spec.suspension_stiffness + compression_vel * spec.suspension_damping;
    raw.max(0.0)
}

/// Effective rotational speed of a borehead bearing after Create Offroad's divisor (4.0) and stall state.
pub fn borehead_rpm(input_rpm: f64, stalled: bool) -> f64 {
    if stalled && BOREHEAD_STALLING_ENABLED {
        0.0
    } else {
        input_rpm / BOREHEAD_ROTATION_DIVISOR
    }
}

/// Borehead stall recovery state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoreheadState {
    pub stalled: bool,
    pub recovery_ticks: u32,
}

impl BoreheadState {
    pub fn trigger_stall(&mut self) {
        if BOREHEAD_STALLING_ENABLED {
            self.stalled = true;
            self.recovery_ticks = BOREHEAD_STALL_RECOVERY_TICKS;
        }
    }

    pub fn tick(&mut self) {
        if self.stalled {
            if self.recovery_ticks > 1 {
                self.recovery_ticks -= 1;
            } else {
                self.recovery_ticks = 0;
                self.stalled = false;
            }
        }
    }
}
