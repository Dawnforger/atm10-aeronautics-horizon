//! Pure domain rules for Ars Creo (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Covers every mechanic and constant extracted from `ars_creo-1.21.1-5.4.0.jar`:
//! - `CreoConfig` (wheel base RPM 16, gold bonus RPM 24, stress capacity 16.0 SU/RPM)
//! - `StarbuncleWheelBlock` & `StarbuncleWheelTile` (directional facing, sneak-flip,
//!   adjacent wheel copying, clockwise gold-block speed boost, shaft axes, light level 10)
//! - `PotionTank` (2.5 mB per Ars Nouveau potion unit, 0.4 ceil inverse, fill/drain)
//! - `SourceJarInfo`, `CreativeSourceJarInfo`, `ContraptionSource`, `ContraptionUtils`
//!   (10,000 max source, fill state `((source / 1000) + 1).clamp(0, 11)`, creative infinite)
//! - `BasicTurretBehavior`, `TimerTurretBehavior`, `EnhancedTurretBehavior`
//! - `SourceJarDisplaySource` & `TurretDisplaySource` formatting

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ars_creo";

/// Registry id of the Starbuncle Wheel block and item.
pub const STARBUNCLE_WHEEL_ID: &str = "ars_creo:starbuncle_wheel";

/// Default base rotational speed of the Starbuncle Wheel (`CreoConfig.WHEEL_BASE_SPEED`).
pub const DEFAULT_WHEEL_BASE_SPEED: i32 = 16;

/// Default rotational speed when a gold block is in front (`CreoConfig.WHEEL_BONUS_SPEED`).
pub const DEFAULT_WHEEL_BONUS_SPEED: i32 = 24;

/// Default stress capacity multiplier (`CreoConfig.WHEEL_STRESS_CAPACITY`, SU per RPM).
pub const DEFAULT_WHEEL_STRESS_CAPACITY: f64 = 16.0;

/// Block light emission (`ModBlockRegistry`: `lightLevel -> 10`).
pub const WHEEL_LIGHT_LEVEL: u8 = 10;

/// Block hardness (`ModBlockRegistry.defaultProperties`: `strength(2.0f, 6.0f)`).
pub const WHEEL_HARDNESS: f32 = 2.0;

/// Block explosion resistance (`ModBlockRegistry.defaultProperties`: `strength(2.0f, 6.0f)`).
pub const WHEEL_RESISTANCE: f32 = 6.0;

/// Kinetic particle initial radius (`StarbuncleWheelBlock.getParticleInitialRadius`).
pub const WHEEL_PARTICLE_INITIAL_RADIUS: f32 = 1.0;

/// Kinetic particle target radius (`StarbuncleWheelBlock.getParticleTargetRadius`).
pub const WHEEL_PARTICLE_TARGET_RADIUS: f32 = 1.125;

/// `PotionTank.POTION_TO_MB`: millibuckets per Ars Nouveau potion unit.
pub const POTION_TO_MB: f64 = 2.5;

/// `PotionTank.MB_TO_POTION`: Ars Nouveau potion units per millibucket.
pub const MB_TO_POTION: f64 = 0.4;

/// Standard Ars Nouveau Source Jar capacity (`SourceJarInfo.maxSource`).
pub const SOURCE_JAR_MAX: i32 = 10_000;

/// Creative Source Jar reported source/max/transfer (`CreativeSourceJarInfo`).
pub const CREATIVE_SOURCE_AMOUNT: i32 = 1_000_000;

/// Maximum visual fill level property of a Source Jar (`SourceJarInfo.getFillState`).
pub const SOURCE_JAR_MAX_FILL_STATE: i32 = 11;

/// Validate a Horizon resource namespace or identifier token.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Configurable parameters matching `com.hollingsworth.ars_creo.CreoConfig`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelConfig {
    pub base_speed: i32,
    pub bonus_speed: i32,
    pub stress_capacity: f64,
}

impl Default for WheelConfig {
    fn default() -> Self {
        Self {
            base_speed: DEFAULT_WHEEL_BASE_SPEED,
            bonus_speed: DEFAULT_WHEEL_BONUS_SPEED,
            stress_capacity: DEFAULT_WHEEL_STRESS_CAPACITY,
        }
    }
}

/// Coordinate axis matching `net.minecraft.core.Direction.Axis`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
    X,
    Y,
    Z,
}

/// Six cardinal block facings matching `net.minecraft.core.Direction`.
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
    /// All six facings in deterministic order.
    pub const ALL: [Facing; 6] = [
        Facing::North,
        Facing::South,
        Facing::East,
        Facing::West,
        Facing::Up,
        Facing::Down,
    ];

    /// Parse a serialized blockstate `facing` property value.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "north" => Some(Self::North),
            "south" => Some(Self::South),
            "east" => Some(Self::East),
            "west" => Some(Self::West),
            "up" => Some(Self::Up),
            "down" => Some(Self::Down),
            _ => None,
        }
    }

    /// Serialized blockstate `facing` property name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::South => "south",
            Self::East => "east",
            Self::West => "west",
            Self::Up => "up",
            Self::Down => "down",
        }
    }

    /// Opposite direction (`Direction.getOpposite`).
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }

    /// Rotation axis (`Direction.getAxis`).
    pub const fn axis(self) -> Axis {
        match self {
            Self::East | Self::West => Axis::X,
            Self::Up | Self::Down => Axis::Y,
            Self::North | Self::South => Axis::Z,
        }
    }

    /// Horizontal clockwise direction (`Direction.getClockWise` on Y axis).
    /// Returns `None` for vertical directions (`Up` / `Down`).
    pub const fn clockwise_y(self) -> Option<Self> {
        match self {
            Self::North => Some(Self::East),
            Self::East => Some(Self::South),
            Self::South => Some(Self::West),
            Self::West => Some(Self::North),
            Self::Up | Self::Down => None,
        }
    }

    /// Unit block step offset for this direction.
    pub const fn offset(self) -> [i32; 3] {
        match self {
            Self::North => [0, 0, -1],
            Self::South => [0, 0, 1],
            Self::East => [1, 0, 0],
            Self::West => [-1, 0, 0],
            Self::Up => [0, 1, 0],
            Self::Down => [0, -1, 0],
        }
    }

    /// Positive axis direction (`AxisDirection.POSITIVE`).
    pub const fn is_positive(self) -> bool {
        matches!(self, Self::East | Self::Up | Self::South)
    }

    /// Horizontal facing from a player's yaw angle in degrees (Minecraft convention).
    pub fn from_yaw(yaw_deg: f32) -> Self {
        let norm = yaw_deg.rem_euclid(360.0);
        if !(45.0..315.0).contains(&norm) {
            Self::South
        } else if norm < 135.0 {
            Self::West
        } else if norm < 225.0 {
            Self::North
        } else {
            Self::East
        }
    }
}

/// Add a unit offset to a block coordinate.
pub const fn add_pos(pos: [i32; 3], delta: [i32; 3]) -> [i32; 3] {
    [pos[0] + delta[0], pos[1] + delta[1], pos[2] + delta[2]]
}

/// Compute placement facing matching `StarbuncleWheelBlock.getStateForPlacement`:
/// 1. If placed against another Starbuncle Wheel, copy its facing.
/// 2. Otherwise use the player's horizontal facing (flipped if sneaking).
pub fn placement_facing(
    adjacent_wheel_facing: Option<Facing>,
    player_horizontal: Facing,
    sneaking: bool,
) -> Facing {
    if let Some(existing) = adjacent_wheel_facing {
        return existing;
    }
    if sneaking {
        player_horizontal.opposite()
    } else {
        player_horizontal
    }
}

/// Whether the wheel exposes a kinetic shaft on `side` (`StarbuncleWheelBlock.hasShaftTowards`).
pub fn has_shaft_towards(facing: Facing, side: Facing) -> bool {
    facing.axis() == side.axis()
}

/// Offset to check for a gold block speed boost (`StarbuncleWheelTile.findGoldBlock`).
///
/// Ars Creo checks `pos.relative(facing.getClockWise())` when `facing` is horizontal.
pub const fn gold_block_offset(facing: Facing) -> Option<[i32; 3]> {
    match facing.clockwise_y() {
        Some(dir) => Some(dir.offset()),
        None => None,
    }
}

/// Whether `block_id` counts as a gold storage block (`Tags.Blocks.STORAGE_BLOCKS_GOLD`).
pub fn is_gold_block_id(block_id: &str) -> bool {
    matches!(block_id, "minecraft:gold_block" | "gold_block")
}

/// Convert unsigned speed magnitude to signed rotational direction
/// (Create's `GeneratingKineticBlockEntity.convertToDirection`).
pub fn convert_to_direction(speed: f32, facing: Facing) -> f32 {
    if facing.is_positive() {
        speed
    } else {
        -speed
    }
}

/// Snapshot of a placed Starbuncle Wheel's kinetic output.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WheelStatus {
    pub facing: Facing,
    pub has_gold_block: bool,
    pub rpm_magnitude: f32,
    pub signed_rpm: f32,
    pub stress_capacity: f64,
}

/// Compute a Starbuncle Wheel's exact output given facing, gold-block presence, and config.
pub fn compute_wheel_status(facing: Facing, has_gold_block: bool, cfg: &WheelConfig) -> WheelStatus {
    let bonus_active = has_gold_block && gold_block_offset(facing).is_some();
    let rpm_magnitude = if bonus_active {
        cfg.bonus_speed.max(0) as f32
    } else {
        cfg.base_speed.max(0) as f32
    };
    let signed_rpm = convert_to_direction(rpm_magnitude, facing);
    let stress_capacity = f64::from(rpm_magnitude.abs()) * cfg.stress_capacity.max(0.0);
    WheelStatus {
        facing,
        has_gold_block: bonus_active,
        rpm_magnitude,
        signed_rpm,
        stress_capacity,
    }
}

/// Convert Ars Nouveau potion units to Create fluid millibuckets (`(amount * 2.5) as i32`).
pub fn potion_to_mb(potion_amount: i32) -> i32 {
    if potion_amount <= 0 {
        return 0;
    }
    ((potion_amount as f64) * POTION_TO_MB) as i32
}

/// Convert Create fluid millibuckets to Ars Nouveau potion units (`ceil(mb * 0.4)`).
pub fn mb_to_potion_ceil(mb: i32) -> i32 {
    if mb <= 0 {
        return 0;
    }
    ((mb as f64) * MB_TO_POTION).ceil() as i32
}

/// Pure-Rust model of `com.hollingsworth.ars_creo.common.PotionTank`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PotionTankState {
    pub max_fill: i32,
    pub amount: i32,
    pub potion_id: Option<String>,
}

impl PotionTankState {
    pub fn new(max_fill: i32) -> Self {
        Self {
            max_fill: max_fill.max(0),
            amount: 0,
            potion_id: None,
        }
    }

    pub fn capacity_mb(&self) -> i32 {
        potion_to_mb(self.max_fill)
    }

    pub fn fluid_amount_mb(&self) -> i32 {
        potion_to_mb(self.amount)
    }

    pub fn is_empty(&self) -> bool {
        self.amount <= 0
    }

    pub fn can_accept(&self, potion_id: &str) -> bool {
        match &self.potion_id {
            None => self.amount == 0 && self.max_fill > 0,
            Some(current) => current == potion_id && self.amount < self.max_fill,
        }
    }

    /// Fill `mb` millibuckets of `potion_id`. Returns accepted mB.
    pub fn fill(&mut self, potion_id: &str, mb: i32, simulate: bool) -> i32 {
        if mb <= 0 || !self.can_accept(potion_id) {
            return 0;
        }
        let free_mb = (self.capacity_mb() - self.fluid_amount_mb()).max(0);
        if free_mb <= 0 {
            return 0;
        }
        let accepted_mb = mb.min(free_mb);
        let to_add = mb_to_potion_ceil(accepted_mb);
        if to_add <= 0 {
            return 0;
        }
        if !simulate {
            self.potion_id = Some(potion_id.to_owned());
            self.amount = (self.amount + to_add).min(self.max_fill);
        }
        accepted_mb
    }

    /// Drain up to `max_mb` millibuckets. Returns `(drained_potion_id, drained_mb)`.
    pub fn drain(&mut self, max_mb: i32, simulate: bool) -> (Option<String>, i32) {
        if max_mb <= 0 || self.is_empty() {
            return (None, 0);
        }
        let drained_mb = max_mb.min(self.fluid_amount_mb());
        let id = self.potion_id.clone();
        if !simulate && drained_mb > 0 {
            let remove_units = mb_to_potion_ceil(drained_mb);
            self.amount = (self.amount - remove_units).max(0);
            if self.amount == 0 {
                self.potion_id = None;
            }
        }
        (id, drained_mb)
    }
}

/// Exact formula from `SourceJarInfo.getFillState()`:
/// `min(11, max(0, source / 1000 + 1))`.
pub fn source_jar_fill_state(source: i32) -> i32 {
    let raw = source / 1000 + 1;
    raw.clamp(0, SOURCE_JAR_MAX_FILL_STATE)
}

/// A Source Jar attached to a Create contraption (`SourceJarInfo` / `CreativeSourceJarInfo`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceJar {
    pub source: i32,
    pub max_source: i32,
    pub creative: bool,
}

impl SourceJar {
    pub fn standard(source: i32) -> Self {
        Self {
            source: source.clamp(0, SOURCE_JAR_MAX),
            max_source: SOURCE_JAR_MAX,
            creative: false,
        }
    }

    pub fn creative() -> Self {
        Self {
            source: CREATIVE_SOURCE_AMOUNT,
            max_source: CREATIVE_SOURCE_AMOUNT,
            creative: true,
        }
    }

    pub fn fill_state(&self) -> i32 {
        if self.creative {
            SOURCE_JAR_MAX_FILL_STATE
        } else {
            source_jar_fill_state(self.source)
        }
    }

    pub fn transfer_rate(&self) -> i32 {
        self.max_source
    }
}

/// Aggregated source storage across a contraption (`ContraptionSource` & `ContraptionUtils`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContraptionSourcePool {
    pub jars: Vec<SourceJar>,
}

impl ContraptionSourcePool {
    pub fn new(jars: Vec<SourceJar>) -> Self {
        Self { jars }
    }

    pub fn has_infinite_source(&self) -> bool {
        self.jars.iter().any(|j| j.creative)
    }

    pub fn total_source(&self) -> i32 {
        self.jars.iter().fold(0i32, |acc, j| acc.saturating_add(j.source))
    }

    pub fn max_source(&self) -> i32 {
        self.jars.iter().fold(0i32, |acc, j| acc.saturating_add(j.max_source))
    }

    pub fn transfer_rate(&self) -> i32 {
        self.jars.iter().map(SourceJar::transfer_rate).max().unwrap_or(0)
    }

    pub fn can_accept_source(&self) -> bool {
        self.total_source() < self.max_source()
    }

    /// Add source across non-creative jars, returning leftover source not accepted.
    pub fn add_source(&mut self, amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let mut remaining = amount;
        for jar in &mut self.jars {
            if jar.creative {
                continue;
            }
            let space = (jar.max_source - jar.source).max(0);
            let added = remaining.min(space);
            jar.source += added;
            remaining -= added;
            if remaining == 0 {
                break;
            }
        }
        remaining
    }

    /// All-or-nothing source deduction matching `ContraptionUtils.removeSourceFromContraption`.
    /// Returns `true` immediately if any creative jar is present.
    pub fn remove_source(&mut self, amount: i32) -> bool {
        if amount <= 0 {
            return true;
        }
        if self.has_infinite_source() {
            return true;
        }
        if self.total_source() < amount {
            return false;
        }
        let mut remaining = amount;
        for jar in &mut self.jars {
            if jar.source >= remaining {
                jar.source -= remaining;
                return true;
            }
            remaining -= jar.source;
            jar.source = 0;
        }
        true
    }
}

/// Turret behavior modes matching `BasicTurretBehavior`, `TimerTurretBehavior`, `EnhancedTurretBehavior`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurretKind {
    Basic,
    Timer { interval_ticks: i32 },
    Enhanced,
}

/// Whether a timer turret should cast on `game_time`.
pub fn should_fire_timer(game_time: u64, interval_ticks: i32) -> bool {
    interval_ticks > 0 && game_time % (interval_ticks as u64) == 0
}

/// Whether an enhanced turret moved to a new block position (`visitNewPosition`).
pub fn should_fire_enhanced(last_pos: Option<[i32; 3]>, new_pos: [i32; 3]) -> bool {
    last_pos != Some(new_pos)
}

/// Attempt to cast a turret spell consuming `spell_cost` from `pool`.
pub fn try_fire_turret(pool: &mut ContraptionSourcePool, spell_cost: i32) -> bool {
    pool.remove_source(spell_cost)
}

/// Format lines for `SourceJarDisplaySource.provideText`.
pub fn format_source_display(max_rows: i32, lectern: bool, source: i32) -> Vec<String> {
    if max_rows < 2 {
        return vec!["Not enough space for source status".to_owned()];
    }
    let line = format!("Source: {source}");
    if lectern {
        vec![line]
    } else {
        vec![line]
    }
}

/// Format lines for `TurretDisplaySource.provideText`.
pub fn format_turret_display(max_rows: i32, lectern: bool, spell_name: Option<&str>) -> Vec<String> {
    if max_rows < 2 {
        return vec!["Not enough space for turret status".to_owned()];
    }
    let lines = match spell_name {
        None | Some("") => vec!["No Spell set.".to_owned()],
        Some(name) => vec![format!("Spell: {name}"), name.to_owned()],
    };
    if lectern {
        vec![lines.join("\n")]
    } else {
        lines
    }
}
