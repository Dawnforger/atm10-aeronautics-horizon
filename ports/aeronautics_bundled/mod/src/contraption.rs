//! Pure-Rust Create Simulated contraption, sensor, magnet, docking, rope, and nav math (zero Horizon types).

/// Exact `SimPhysics` & `SimBlockConfigs` constants.
pub const REDSTONE_MAGNET_STRENGTH: f64 = 1000.0;
pub const REDSTONE_MAGNET_LINEAR_CLAMP: f64 = 500.0;
pub const REDSTONE_MAGNET_ANGULAR_CLAMP: f64 = 50.0;

pub const DOCKING_CONNECTOR_STRENGTH: f64 = 1000.0;
pub const DOCKING_ANGLE_TOLERANCE_DEG: f64 = 20.0;
pub const DOCKING_DISTANCE_TOLERANCE: f64 = 0.5;
pub const DOCKING_FE_CAPACITY: u32 = 10_000;
pub const DOCKING_FE_THROUGHPUT: u32 = 10_000;

pub const OPTICAL_SENSOR_MAX_RANGE: u32 = 15;
pub const LASER_POINTER_MAX_RANGE: u32 = 100;

pub const MAX_ROPE_RANGE: f64 = 40.0;
pub const MAX_ROPE_STRETCH_PCT: f64 = 25.0;
pub const MAX_ROPE_ZIPLINE_ANGLE_DEG: f64 = 85.0;

pub const HANDLE_MAX_FORCE: f64 = 120.0;
pub const PHYSICS_STAFF_LINEAR_STIFFNESS: f64 = 2650.0;
pub const PHYSICS_STAFF_LINEAR_DAMPING: f64 = 125.0;
pub const PHYSICS_STAFF_ANGULAR_STIFFNESS: f64 = 10_000.0;
pub const PHYSICS_STAFF_ANGULAR_DAMPING: f64 = 850.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MagnetPolarity {
    Off,
    Attract,
    Repel,
}

impl MagnetPolarity {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Attract,
            Self::Attract => Self::Repel,
            Self::Repel => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Attract => "attract",
            Self::Repel => "repel",
        }
    }
}

/// Inverse-square magnetic force clamped to `REDSTONE_MAGNET_LINEAR_CLAMP` (500.0).
pub fn magnet_force(distance: f64, polarity: MagnetPolarity, power_ratio: f64) -> f64 {
    let sign = match polarity {
        MagnetPolarity::Off => return 0.0,
        MagnetPolarity::Attract => 1.0,
        MagnetPolarity::Repel => -1.0,
    };
    let d = distance.max(0.5);
    let raw = REDSTONE_MAGNET_STRENGTH * power_ratio.clamp(0.0, 1.0) / (d * d);
    sign * raw.clamp(0.0, REDSTONE_MAGNET_LINEAR_CLAMP)
}

/// Check if two docking connectors are within Create Simulated's exact distance (0.5m) & angle (20°) tolerance.
pub fn docking_can_pair(distance: f64, angle_deg: f64) -> bool {
    distance >= 0.0
        && distance <= DOCKING_DISTANCE_TOLERANCE
        && angle_deg.abs() <= DOCKING_ANGLE_TOLERANCE_DEG
}

/// Transfer FE across a paired docking connector bounded by `DOCKING_FE_THROUGHPUT` (10,000) and `DOCKING_FE_CAPACITY`.
pub fn docking_fe_transfer(source_fe: u32, target_fe: u32) -> (u32, u32, u32) {
    let room = DOCKING_FE_CAPACITY.saturating_sub(target_fe);
    let moved = source_fe.min(room).min(DOCKING_FE_THROUGHPUT);
    (source_fe - moved, target_fe + moved, moved)
}

/// Rope constraint status derived from `MAX_ROPE_RANGE` (40m) and `MAX_ROPE_STRETCH_PCT` (25%).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RopeState {
    Slack,
    Taut,
    Stretched,
    Snapped,
}

pub fn rope_constraint_state(distance: f64, rest_length: f64) -> RopeState {
    let rest = rest_length.clamp(0.1, MAX_ROPE_RANGE);
    let max_stretched = rest * (1.0 + MAX_ROPE_STRETCH_PCT / 100.0);
    if distance > max_stretched || distance > MAX_ROPE_RANGE * 1.25 {
        RopeState::Snapped
    } else if distance > rest * 1.02 {
        RopeState::Stretched
    } else if distance >= rest * 0.95 {
        RopeState::Taut
    } else {
        RopeState::Slack
    }
}

/// Zipline angle check (`<= 85.0°`).
pub fn zipline_allowed(angle_deg: f64) -> bool {
    angle_deg.abs() <= MAX_ROPE_ZIPLINE_ANGLE_DEG
}

/// Altitude sensor redstone output (`0..=15`) comparing `y` against `target_y ± half_band`.
pub fn altitude_sensor_signal(y: f64, target_y: f64, half_band: f64) -> u8 {
    let band = half_band.max(1.0);
    let ratio = 1.0 - ((y - target_y).abs() / band);
    (ratio.clamp(0.0, 1.0) * 15.0).round() as u8
}

/// Velocity sensor redstone output (`0..=15`) scaled to `max_speed`.
pub fn velocity_sensor_signal(speed: f64, max_speed: f64) -> u8 {
    let denom = max_speed.max(0.1);
    ((speed.abs() / denom).clamp(0.0, 1.0) * 15.0).round() as u8
}

/// Gimbal sensor redstone output (`0..=15`) from tilt angle in degrees (`0° = 0`, `90° = 15`).
pub fn gimbal_sensor_signal(tilt_deg: f64) -> u8 {
    ((tilt_deg.abs() / 90.0).clamp(0.0, 1.0) * 15.0).round() as u8
}

/// Optical / laser sensor redstone output (`0..=15`), strongest at point-blank, 0 beyond `max_range`.
pub fn optical_sensor_signal(distance: f64, max_range: u32) -> u8 {
    let r = max_range.max(1) as f64;
    if distance < 0.0 || distance > r {
        return 0;
    }
    ((1.0 - distance / r) * 15.0).round() as u8
}

/// Convert throttle lever step `-4..=4` (-100%..+100%) to a `0..=15` redstone signal.
pub fn throttle_to_signal(step: i8) -> u8 {
    let clamped = step.clamp(-4, 4);
    if clamped <= 0 {
        0
    } else {
        ((clamped as f64 / 4.0) * 15.0).round() as u8
    }
}

/// Redstone accumulator ramps smoothly toward input signal (1 step per tick while charged).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RedstoneAccumulator {
    pub level: u8,
}

impl RedstoneAccumulator {
    pub fn tick(&mut self, input_signal: u8) -> u8 {
        let target = input_signal.min(15);
        if self.level < target {
            self.level += 1;
        } else if self.level > target {
            self.level -= 1;
        }
        self.level
    }
}

/// Redstone inductor resists sudden changes and outputs spike difference clamped to `0..=15`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RedstoneInductor {
    pub last_input: u8,
    pub output: u8,
}

impl RedstoneInductor {
    pub fn tick(&mut self, input_signal: u8) -> u8 {
        let cur = input_signal.min(15);
        self.output = cur.abs_diff(self.last_input).min(15);
        self.last_input = cur;
        self.output
    }
}

/// Compute 3D distance, horizontal distance, compass bearing (degrees, 0=+Z south, 90=-X west), and pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NavSolution {
    pub distance: f64,
    pub horizontal_distance: f64,
    pub bearing_deg: f64,
    pub pitch_deg: f64,
}

pub fn navigation_bearing_distance(from: [f64; 3], to: [f64; 3]) -> NavSolution {
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let dz = to[2] - from[2];
    let horiz = (dx * dx + dz * dz).sqrt();
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    let bearing_deg = (-dx).atan2(dz).to_degrees().rem_euclid(360.0);
    let pitch_deg = dy.atan2(horiz.max(1e-9)).to_degrees();
    NavSolution { distance: dist, horizontal_distance: horiz, bearing_deg, pitch_deg }
}

/// Summary snapshot of an assembled virtual physics contraption.
#[derive(Debug, Clone, PartialEq)]
pub struct ContraptionSummary {
    pub id: u32,
    pub anchor: [i32; 3],
    pub block_count: usize,
    pub mass: f64,
    pub lift: f64,
    pub thrust: f64,
    pub net_vertical: f64,
    pub twr: f64,
}

/// Physics staff spring-damper grab force clamped to finite safe magnitude.
pub fn physics_staff_force(target_pos: [f64; 3], current_pos: [f64; 3], vel: [f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for i in 0..3 {
        let f = (target_pos[i] - current_pos[i]) * PHYSICS_STAFF_LINEAR_STIFFNESS
            - vel[i] * PHYSICS_STAFF_LINEAR_DAMPING;
        out[i] = f.clamp(-5000.0, 5000.0);
    }
    out
}
