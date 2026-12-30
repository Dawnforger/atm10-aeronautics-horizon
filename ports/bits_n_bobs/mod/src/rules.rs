//! Pure domain rules for Create Bits 'n' Bobs (`bits_n_bobs`).
//!
//! Zero Horizon types — unit-tested standalone in `tests/logic/`.
//! Constants and formulas match `bits_n_bobs-2.3.5.jar` clean-room from bytecode inspection.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "bits_n_bobs";

/// Root command literal from `BnbCommands.java`.
pub const COMMAND_ROOT: &str = "bitsnbobs";

/// Create's default maximum rotation speed (RPM).
pub const CREATE_MAX_ROTATION_SPEED: f32 = 256.0;

/// Minimum meaningful angular mass before a flywheel is considered empty (`FlywheelMovementMechanics`).
pub const ANGULAR_MASS_EPSILON: f32 = 0.01;

/// Base stress units per kinetic energy joule (`FlywheelMovementMechanics.STRESS_UNITS_PER_KE_JOULE`).
pub const STRESS_UNITS_PER_KE_JOULE: f32 = 8.0;

/// Default stress transfer capacity per unit of angular mass (`FlywheelMovementMechanics`).
pub const DEFAULT_TRANSFER_CAPACITY_PER_ANGULAR_MASS: f32 = 5.0;

/// Minimum velocity smoothing factor used when a driven flywheel matches shaft speed.
pub const FLYWHEEL_MIN_DRIVEN_ALPHA: f32 = 0.005;

/// Total number of blocks in `bits_n_bobs-2.3.5.jar` (`assets/bits_n_bobs/blockstates/`).
pub const TOTAL_BLOCK_COUNT: usize = 148;

/// All 14 stone tile palette families (`BnbPaletteStoneTypes`).
pub const STONE_FAMILIES: [&str; 14] = [
    "andesite",
    "asurine",
    "calcite",
    "crimsite",
    "deepslate",
    "diorite",
    "dripstone",
    "granite",
    "limestone",
    "ochrum",
    "scorchia",
    "scoria",
    "tuff",
    "veridium",
];

/// All 16 Minecraft dye color names used by chairs, large nixie tubes, and nixie boards.
pub const DYE_COLORS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// Valid Horizon / resource identifier check.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Server & common config values mirroring `BnbServerConfig` and `BnbCommonConfig`.
#[derive(Debug, Clone, PartialEq)]
pub struct BnbConfig {
    /// `flywheelBearingStorageCapability` (default `false`; experimental feature flag).
    pub flywheel_storage_capacity: bool,
    /// `flywheelStorageFactor` (`[0.0, 100.0]`, default `1.0`).
    pub flywheel_storage_factor: f32,
    /// `flywheelTransferCapacityPerAngularMass` (`[0.1, 100.0]`, default `5.0`).
    pub flywheel_transfer_capacity_per_angular_mass: f32,
    /// `flywheelMaxRpmFactor` (`[0.1, 64.0]`, default `0.25` -> 64 RPM at max 256).
    pub flywheel_max_rpm_factor: f32,
    /// `cogwheelChainDriveCostFactor` (`[0.0, 10.0]`, default `1.0`).
    pub cogwheel_chain_drive_cost_factor: f32,
    /// `headlampCCBlockRange` (`[1, 128]`, default `32`).
    pub headlamp_cc_block_range: i32,
    /// `cogwheelMaxBounds` (`[1, 256]`, default `64`).
    pub cogwheel_max_bounds: i32,
    /// `cogwheelMaxNodeCount` (`[1, 256]`, default `64`).
    pub cogwheel_max_node_count: i32,
    /// `suppressExternalWoodenCogwheels` (default `true`).
    pub suppress_external_wooden_cogwheels: bool,
}

impl Default for BnbConfig {
    fn default() -> Self {
        Self {
            flywheel_storage_capacity: false,
            flywheel_storage_factor: 1.0,
            flywheel_transfer_capacity_per_angular_mass: DEFAULT_TRANSFER_CAPACITY_PER_ANGULAR_MASS,
            flywheel_max_rpm_factor: 0.25,
            cogwheel_chain_drive_cost_factor: 1.0,
            headlamp_cc_block_range: 32,
            cogwheel_max_bounds: 64,
            cogwheel_max_node_count: 64,
            suppress_external_wooden_cogwheels: true,
        }
    }
}

impl BnbConfig {
    /// Clamp every field to the exact bounds enforced in `BnbServerConfig`.
    pub fn clamped(&self) -> Self {
        Self {
            flywheel_storage_capacity: self.flywheel_storage_capacity,
            flywheel_storage_factor: self.flywheel_storage_factor.clamp(0.0, 100.0),
            flywheel_transfer_capacity_per_angular_mass: self
                .flywheel_transfer_capacity_per_angular_mass
                .clamp(0.1, 100.0),
            flywheel_max_rpm_factor: self.flywheel_max_rpm_factor.clamp(0.1, 64.0),
            cogwheel_chain_drive_cost_factor: self.cogwheel_chain_drive_cost_factor.clamp(0.0, 10.0),
            headlamp_cc_block_range: self.headlamp_cc_block_range.clamp(1, 128),
            cogwheel_max_bounds: self.cogwheel_max_bounds.clamp(1, 256),
            cogwheel_max_node_count: self.cogwheel_max_node_count.clamp(1, 256),
            suppress_external_wooden_cogwheels: self.suppress_external_wooden_cogwheels,
        }
    }
}

/// Block mass class matching `BnbTags.BnbBlockTags` in `FlywheelMovementMechanics.getMassOfBlock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockMassClass {
    /// `sable:weightless` (e.g. `chain_rope`, `chain_pulley_magnet`).
    Weightless,
    /// `sable:light` (default for chairs, nixies, trusses, flanged cogwheels, etc.).
    Light,
    /// Standard untagged block.
    Normal,
    /// `sable:heavy` (e.g. `flywheel_bearing`).
    Heavy,
    /// `sable:super_heavy`.
    SuperHeavy,
}

impl BlockMassClass {
    /// Mass contribution in `FlywheelMovementMechanics.getMassOfBlock`.
    pub fn mass(self) -> f32 {
        match self {
            BlockMassClass::Weightless => 0.0,
            BlockMassClass::Light => 0.5,
            BlockMassClass::Normal => 1.0,
            BlockMassClass::Heavy => 2.0,
            BlockMassClass::SuperHeavy => 4.0,
        }
    }
}

/// Axis enum shared across kinetic/chain/flywheel rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    /// Unit vector along this axis.
    pub fn unit(self) -> [f64; 3] {
        match self {
            Axis::X => [1.0, 0.0, 0.0],
            Axis::Y => [0.0, 1.0, 0.0],
            Axis::Z => [0.0, 0.0, 1.0],
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Axis::X => "x",
            Axis::Y => "y",
            Axis::Z => "z",
        }
    }
}

/// Cardinal horizontal/vertical direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Facing {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Facing {
    pub fn opposite(self) -> Self {
        match self {
            Facing::Down => Facing::Up,
            Facing::Up => Facing::Down,
            Facing::North => Facing::South,
            Facing::South => Facing::North,
            Facing::West => Facing::East,
            Facing::East => Facing::West,
        }
    }

    /// Clockwise horizontal rotation when viewed from above.
    pub fn rotate_cw(self) -> Self {
        match self {
            Facing::North => Facing::East,
            Facing::East => Facing::South,
            Facing::South => Facing::West,
            Facing::West => Facing::North,
            other => other,
        }
    }

    /// Counter-clockwise horizontal rotation when viewed from above.
    pub fn rotate_ccw(self) -> Self {
        match self {
            Facing::North => Facing::West,
            Facing::West => Facing::South,
            Facing::South => Facing::East,
            Facing::East => Facing::North,
            other => other,
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s {
            "down" => Some(Facing::Down),
            "up" => Some(Facing::Up),
            "north" => Some(Facing::North),
            "south" => Some(Facing::South),
            "west" => Some(Facing::West),
            "east" => Some(Facing::East),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Facing::Down => "down",
            Facing::Up => "up",
            Facing::North => "north",
            Facing::South => "south",
            Facing::West => "west",
            Facing::East => "east",
        }
    }
}

/// Attach face for `ThrottleLeverBlock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachFace {
    Floor,
    Wall,
    Ceiling,
}

impl AttachFace {
    pub fn from_str_name(s: &str) -> Option<Self> {
        match s {
            "floor" => Some(AttachFace::Floor),
            "wall" => Some(AttachFace::Wall),
            "ceiling" => Some(AttachFace::Ceiling),
            _ => None,
        }
    }
}

/// Maximum angular velocity in degrees/tick from `FlywheelMovementMechanics.getConfiguredMaxAngularVelocity`.
pub fn configured_max_angular_velocity(config: &BnbConfig, max_rpm: f32) -> f32 {
    360.0 * max_rpm * config.flywheel_max_rpm_factor / 1200.0
}

/// Convert RPM to degrees/tick (same factor `360 / 1200 = 0.3`).
pub fn rpm_to_deg_per_tick(rpm: f32) -> f32 {
    rpm * 360.0 / 1200.0
}

/// Effective stress units per kinetic energy joule.
pub fn actual_su_per_kj(config: &BnbConfig) -> f32 {
    STRESS_UNITS_PER_KE_JOULE * config.flywheel_storage_factor
}

/// Angular mass description key suffix matching `FlywheelMovementMechanics.getAngularMassDescription`.
pub fn angular_mass_tier(angular_mass: f32) -> &'static str {
    if (angular_mass as f64) <= ANGULAR_MASS_EPSILON as f64 {
        "none"
    } else if angular_mass <= 1.0 {
        "super_light"
    } else if angular_mass <= 10.0 {
        "light"
    } else if angular_mass <= 100.0 {
        "medium"
    } else if angular_mass <= 1000.0 {
        "heavy"
    } else if angular_mass <= 10000.0 {
        "super_heavy"
    } else {
        "absurdly_heavy"
    }
}

/// Human-readable angular mass string matching `FlywheelMovementMechanics.formatAngularMass`.
pub fn format_angular_mass(angular_mass: f32) -> String {
    if (angular_mass as f64) <= ANGULAR_MASS_EPSILON as f64 {
        "0 cg·m²".to_string()
    } else if angular_mass < 0.1 {
        "<0.1 cg·m²".to_string()
    } else {
        format!("{angular_mass:.1} cg·m²")
    }
}

/// Compute moment of inertia `sum(mass * (perp_dist + 1)^2)` matching `FlywheelMovementMechanics`.
pub fn compute_angular_mass(blocks: &[([i32; 3], BlockMassClass)], center: [i32; 3], axis: Axis) -> f32 {
    let a = axis.unit();
    let mut total = 0.0f32;
    for &(pos, class) in blocks {
        let m = class.mass();
        if m <= 0.0 {
            continue;
        }
        let d = [
            f64::from(pos[0] - center[0]),
            f64::from(pos[1] - center[1]),
            f64::from(pos[2] - center[2]),
        ];
        // |d x a|
        let cx = d[1] * a[2] - d[2] * a[1];
        let cy = d[2] * a[0] - d[0] * a[2];
        let cz = d[0] * a[1] - d[1] * a[0];
        let r = (cx * cx + cy * cy + cz * cz).sqrt() as f32 + 1.0;
        total += m * r * r;
    }
    total
}

/// Pure-Rust simulation state for `FlywheelBearingBlockEntity` + `FlywheelMovementMechanics`.
#[derive(Debug, Clone, PartialEq)]
pub struct FlywheelState {
    pub angular_velocity: f32,
    pub angle: f32,
    pub angular_mass: f32,
    pub kinetic_transfer: f32,
}

impl Default for FlywheelState {
    fn default() -> Self {
        Self {
            angular_velocity: 0.0,
            angle: 0.0,
            angular_mass: 1.0,
            kinetic_transfer: 0.0,
        }
    }
}

impl FlywheelState {
    /// Reset speed, angle, and transfer to zero while keeping angular mass.
    pub fn zero(&mut self) {
        self.angular_velocity = 0.0;
        self.angle = 0.0;
        self.kinetic_transfer = 0.0;
    }

    /// Maximum stress units/tick this flywheel can absorb or release.
    pub fn max_transfer_capacity(&self, config: &BnbConfig) -> f32 {
        (self.angular_mass * config.flywheel_transfer_capacity_per_angular_mass).max(1.0)
    }

    /// Currently stored kinetic stress ticks: `0.5 * I * w^2 * (8 * storage_factor)`.
    pub fn stored_stress_ticks(&self, config: &BnbConfig) -> f32 {
        let ke = 0.5 * self.angular_mass * self.angular_velocity * self.angular_velocity;
        ke * actual_su_per_kj(config)
    }

    /// Maximum storable stress ticks at configured max angular velocity.
    pub fn max_stored_stress_ticks(&self, config: &BnbConfig, max_rpm: f32) -> f32 {
        let max_w = configured_max_angular_velocity(config, max_rpm);
        0.5 * self.angular_mass * max_w * max_w * actual_su_per_kj(config)
    }

    /// True if angular velocity is below configured max.
    pub fn can_receive_stress(&self, config: &BnbConfig, max_rpm: f32) -> bool {
        self.angular_velocity < configured_max_angular_velocity(config, max_rpm)
    }

    /// True if stored stress is at least one full tick of transfer capacity.
    pub fn can_provide_stress(&self, config: &BnbConfig) -> bool {
        self.stored_stress_ticks(config) >= self.max_transfer_capacity(config)
    }

    /// Step the flywheel in kinetic-storage mode (`FlywheelMovementMechanics.tickForStorageBehaviour`).
    pub fn tick_storage(&mut self, stress_delta: f32, config: &BnbConfig, max_rpm: f32) {
        let max_transfer = self.max_transfer_capacity(config);
        let transfer = stress_delta.clamp(-max_transfer, max_transfer);
        self.kinetic_transfer = transfer;

        let su_per_kj = actual_su_per_kj(config);
        if su_per_kj <= 0.0 || (self.angular_mass as f64) <= ANGULAR_MASS_EPSILON as f64 {
            self.angular_velocity = 0.0;
            return;
        }

        let delta_ke = transfer / su_per_kj;
        let current_ke = 0.5 * self.angular_mass * self.angular_velocity * self.angular_velocity;
        let next_ke = (current_ke + delta_ke).max(0.0);
        let max_w = configured_max_angular_velocity(config, max_rpm);
        self.angular_velocity = ((2.0 * next_ke / self.angular_mass) as f64).sqrt() as f32;
        if self.angular_velocity > max_w {
            self.angular_velocity = max_w;
        }
        self.angle += self.angular_velocity;
    }

    /// Step the flywheel in decorative/driven mode (`FlywheelMovementMechanics.tick`).
    pub fn tick_driven(&mut self, target_rpm: f32) {
        let target_w = rpm_to_deg_per_tick(target_rpm);
        let alpha = if (self.angular_mass as f64) <= ANGULAR_MASS_EPSILON as f64 {
            1.0
        } else {
            (1.0 / self.angular_mass).clamp(FLYWHEEL_MIN_DRIVEN_ALPHA, 1.0)
        };
        self.angular_velocity = target_w * alpha + self.angular_velocity * (1.0 - alpha);
        self.angle += self.angular_velocity;
    }
}

/// Pure-Rust state for `LightBlock`, `BrassLamp`, and `LightbulbBlock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightState {
    pub facing: Facing,
    pub power: u8,
    pub forced_on: bool,
    pub caged: bool,
}

impl Default for LightState {
    fn default() -> Self {
        Self {
            facing: Facing::Up,
            power: 0,
            forced_on: false,
            caged: false,
        }
    }
}

impl LightState {
    /// Emitted light level (`LightBlock.getLightEmission` logic).
    pub fn effective_light_level(&self) -> u8 {
        if self.forced_on {
            15
        } else {
            self.power.min(15)
        }
    }

    /// Whether the block should render its "on" model.
    pub fn should_use_on_model(&self) -> bool {
        self.forced_on || self.power > 0
    }

    /// Empty-hand right click toggles `forced_on`.
    pub fn toggle_forced_on(&mut self) -> bool {
        self.forced_on = !self.forced_on;
        self.forced_on
    }

    /// Wrenching a lightbulb toggles `cage`.
    pub fn toggle_cage(&mut self) -> bool {
        self.caged = !self.caged;
        self.caged
    }

    /// Update redstone neighbor signal (`0..=15`).
    pub fn set_power(&mut self, power: u8) {
        self.power = power.min(15);
    }
}

/// Quadrant alignment inside a headlamp block (`HeadlampBlockEntity.HeadlampAlignment`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeadlampAlignment {
    LeftOrTop,
    RightOrBottom,
}

impl HeadlampAlignment {
    /// Compute alignment from `[0, 1]` offset within a block face.
    pub fn from_offset(offset: f64) -> Self {
        if offset >= 0.5 {
            HeadlampAlignment::RightOrBottom
        } else {
            HeadlampAlignment::LeftOrTop
        }
    }

    pub fn bit_index(self) -> u8 {
        match self {
            HeadlampAlignment::LeftOrTop => 0,
            HeadlampAlignment::RightOrBottom => 1,
        }
    }
}

/// 4-bit addressing mask for a headlamp block (`CCLightAddressing`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadlampMask(pub u8);

impl Default for HeadlampMask {
    /// Default mask `15` (`0b1111`, all four quadrants enabled).
    fn default() -> Self {
        Self(0b1111)
    }
}

impl HeadlampMask {
    /// Set quadrant `(x, y)` where `x, y in {0, 1}` using bit `1 << (x + y * 2)`.
    pub fn set(&mut self, x: u8, y: u8, on: bool) {
        if x > 1 || y > 1 {
            return;
        }
        let bit = 1u8 << (x + y * 2);
        if on {
            self.0 |= bit;
        } else {
            self.0 &= !bit;
        }
    }

    /// Query whether quadrant `(x, y)` is enabled.
    pub fn is_on(&self, x: u8, y: u8) -> bool {
        if x > 1 || y > 1 {
            return false;
        }
        (self.0 & (1u8 << (x + y * 2))) != 0
    }

    /// Toggle quadrant `(x, y)` and return the new value.
    pub fn toggle(&mut self, x: u8, y: u8) -> bool {
        let next = !self.is_on(x, y);
        self.set(x, y, next);
        next
    }

    /// Count active quadrants (`0..=4`).
    pub fn active_count(&self) -> u32 {
        (self.0 & 0b1111).count_ones()
    }
}

/// Check CC headlamp range from `BnbServerConfig.HEADLAMP_CC_BLOCK_RANGE`:
/// each relative lamp coordinate must lie in `[3 - block_range * 2, block_range * 2]`.
pub fn is_within_headlamp_cc_range(coord: [i32; 3], block_range: i32) -> bool {
    let min = 3 - block_range * 2;
    let max = block_range * 2;
    coord.iter().all(|&c| c >= min && c <= max)
}

/// Pure-Rust state for `ThrottleLeverBlock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThrottleLeverState {
    pub face: AttachFace,
    pub facing: Facing,
    pub power: u8,
}

impl Default for ThrottleLeverState {
    fn default() -> Self {
        Self {
            face: AttachFace::Wall,
            facing: Facing::North,
            power: 0,
        }
    }
}

impl ThrottleLeverState {
    /// Set lever output power, clamped to redstone range `0..=15`.
    pub fn set_power(&mut self, power: u8) {
        self.power = power.min(15);
    }

    /// Step power by a signed notch (used on right-click / drag).
    pub fn step_power(&mut self, delta: i32) -> u8 {
        let next = (i32::from(self.power) + delta).clamp(0, 15) as u8;
        self.power = next;
        next
    }

    /// Cycle power in discrete throttle steps `0 -> 5 -> 10 -> 15 -> 0`.
    pub fn cycle_notch(&mut self) -> u8 {
        self.power = match self.power {
            0..=4 => 5,
            5..=9 => 10,
            10..=14 => 15,
            _ => 0,
        };
        self.power
    }

    /// Direction pointing into the supporting block (`ThrottleLeverBlock.getShaftDirection`).
    pub fn shaft_direction(&self) -> Facing {
        match self.face {
            AttachFace::Floor => Facing::Down,
            AttachFace::Ceiling => Facing::Up,
            AttachFace::Wall => self.facing.opposite(),
        }
    }
}

/// Connection shape state for `ChairBlock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChairState {
    pub facing: Facing,
    pub left_arm: bool,
    pub right_arm: bool,
    pub back_flat: bool,
    pub forced_back_flat: bool,
    pub corner: bool,
    pub inverted_corner: bool,
}

impl ChairState {
    pub fn new(facing: Facing) -> Self {
        Self {
            facing,
            left_arm: true,
            right_arm: true,
            back_flat: false,
            forced_back_flat: false,
            corner: false,
            inverted_corner: false,
        }
    }

    /// Recompute arms, corners, and flat back from adjacent chair facings.
    pub fn recompute(
        &mut self,
        left_chair: Option<Facing>,
        right_chair: Option<Facing>,
        front_chair: Option<Facing>,
        back_chair: Option<Facing>,
        back_solid: bool,
    ) {
        let cw = self.facing.rotate_cw();
        let ccw = self.facing.rotate_ccw();

        self.left_arm = left_chair != Some(self.facing) && left_chair != Some(ccw);
        self.right_arm = right_chair != Some(self.facing) && right_chair != Some(cw);

        self.corner = front_chair == Some(cw) || front_chair == Some(ccw);
        self.inverted_corner =
            !self.corner && (back_chair == Some(cw) || back_chair == Some(ccw));
        self.back_flat = self.forced_back_flat || back_solid;
    }

    /// Wrenching toggles `forced_back_flat`.
    pub fn toggle_forced_back_flat(&mut self) -> bool {
        self.forced_back_flat = !self.forced_back_flat;
        if self.forced_back_flat {
            self.back_flat = true;
        }
        self.forced_back_flat
    }
}

/// Error returned when validating a cogwheel chain node (`PlacingCogwheelChain`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainError {
    TooManyNodes,
    OutOfBounds,
    AxisMismatch,
    DuplicatePosition,
}

/// Compute chains required for a closed loop of `length` blocks
/// (`PlacingCogwheelChain.getChainsRequiredForLength`).
pub fn chains_required_for_length(
    length: f64,
    config_cost_factor: f32,
    type_cost_factor: f64,
    always_one: bool,
) -> u32 {
    if config_cost_factor == 0.0 {
        return 0;
    }
    if always_one {
        return 1;
    }
    let raw = (f64::from(config_cost_factor) * type_cost_factor * length / 5.0).round() as i64;
    raw.max(1) as u32
}

/// Closed-loop Euclidean perimeter across ordered cogwheel node centers.
pub fn total_loop_length(positions: &[[i32; 3]]) -> f64 {
    if positions.len() < 2 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..positions.len() {
        let a = positions[i];
        let b = positions[(i + 1) % positions.len()];
        let dx = f64::from(b[0] - a[0]);
        let dy = f64::from(b[1] - a[1]);
        let dz = f64::from(b[2] - a[2]);
        sum += (dx * dx + dy * dy + dz * dz).sqrt();
    }
    sum
}

/// Validate adding `pos` with `axis` to a cogwheel chain against `BnbConfig` limits.
pub fn validate_chain_node(
    pos: [i32; 3],
    axis: Axis,
    existing: &[([i32; 3], Axis)],
    config: &BnbConfig,
) -> Result<(), ChainError> {
    if existing.len() >= config.cogwheel_max_node_count.max(1) as usize {
        return Err(ChainError::TooManyNodes);
    }
    if existing.iter().any(|(p, _)| *p == pos) {
        return Err(ChainError::DuplicatePosition);
    }
    if let Some(&(first_pos, first_axis)) = existing.first() {
        if first_axis != axis {
            return Err(ChainError::AxisMismatch);
        }
        let max_b = config.cogwheel_max_bounds.max(1);
        for i in 0..3 {
            if (pos[i] - first_pos[i]).abs() > max_b {
                return Err(ChainError::OutOfBounds);
            }
        }
    }
    Ok(())
}

/// Helper checking if a block id belongs to `bits_n_bobs`.
pub fn is_bnb_id(id: &str) -> bool {
    id.starts_with("bits_n_bobs:")
}

/// True for any of the 16 dyed chair block ids.
pub fn is_chair_block(id: &str) -> bool {
    id.starts_with("bits_n_bobs:") && id.ends_with("_chair")
}

/// True for `bits_n_bobs:brass_lamp` or `bits_n_bobs:lightbulb`.
pub fn is_light_block(id: &str) -> bool {
    matches!(id, "bits_n_bobs:brass_lamp" | "bits_n_bobs:lightbulb")
}

/// Parse an unsigned integer property from a Horizon block state string (`prop=val`).
pub fn parse_power_prop(raw: &str) -> u8 {
    raw.parse::<u8>().unwrap_or(0).min(15)
}

/// Extract a property value from a serialized block state string like `mod:block[a=1,b=true]`.
pub fn parse_block_state_prop<'a>(state_str: &'a str, prop: &str) -> Option<&'a str> {
    let inner = state_str.split_once('[')?.1.strip_suffix(']')?;
    for pair in inner.split(',') {
        let (k, v) = pair.split_once('=')?;
        if k == prop {
            return Some(v);
        }
    }
    None
}

/// Replace (or insert) a single property inside a serialized block state string while preserving all others.
pub fn replace_block_state_prop(state_str: &str, prop: &str, value: &str) -> Option<String> {
    if state_str.is_empty() {
        return None;
    }
    let Some((block, rest)) = state_str.split_once('[') else {
        return Some(format!("{state_str}[{prop}={value}]"));
    };
    let inner = rest.strip_suffix(']')?;
    let mut parts: Vec<String> = Vec::new();
    let mut replaced = false;
    for pair in inner.split(',').filter(|p| !p.is_empty()) {
        if let Some((k, _)) = pair.split_once('=') {
            if k == prop {
                parts.push(format!("{prop}={value}"));
                replaced = true;
                continue;
            }
        }
        parts.push(pair.to_string());
    }
    if !replaced {
        parts.push(format!("{prop}={value}"));
    }
    Some(format!("{block}[{}]", parts.join(",")))
}

/// Compute effective light emission (`0..=15`) directly from a serialized lamp/lightbulb block state.
pub fn effective_light_from_state_str(state_str: &str) -> Option<u8> {
    if parse_block_state_prop(state_str, "forced_on") == Some("true") {
        return Some(15);
    }
    parse_block_state_prop(state_str, "power").map(parse_power_prop)
}
