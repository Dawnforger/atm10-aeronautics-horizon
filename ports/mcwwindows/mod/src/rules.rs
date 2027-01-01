//! Pure domain rules for Macaw's Windows (`mcwwindows`).
//!
//! Zero Horizon types live in this module so all state machines, connection
//! rules, hinge math, flood-fill neighbor sets, and constants are unit-tested
//! directly in `tests/logic/`.

use super::catalog::BlockKind;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "mcwwindows";

/// Standalone item IDs.
pub const HAMMER_ITEM: &str = "mcwwindows:hammer";
pub const KEY_ITEM: &str = "mcwwindows:key";
pub const WINDOW_BASE_ITEM: &str = "mcwwindows:window_base";
pub const WINDOW_HALF_BAR_BASE_ITEM: &str = "mcwwindows:window_half_bar_base";
pub const WINDOW_CENTRE_BAR_BASE_ITEM: &str = "mcwwindows:window_centre_bar_base";
pub const VANILLA_SHEARS: &str = "minecraft:shears";
pub const FLOWER_POTS_TAG: &str = "minecraft:flower_pots";

/// Furnace burn duration for all 170 wooden `FuelItemBlock` items (ticks).
pub const WOODEN_BURN_TICKS: i32 = 300;

/// Sound events played by Macaw's Windows blocks.
pub const SOUND_WINDOW_OPEN: &str = "minecraft:block.wooden_trapdoor.open";
pub const SOUND_WINDOW_CLOSE: &str = "minecraft:block.wooden_trapdoor.close";
pub const SOUND_BLINDS_OPEN: &str = "minecraft:block.wooden_trapdoor.open";
pub const SOUND_BLINDS_CLOSE: &str = "minecraft:block.wooden_trapdoor.close";
pub const SOUND_BARS_OPEN: &str = "minecraft:block.iron_trapdoor.open";
pub const SOUND_BARS_CLOSE: &str = "minecraft:block.iron_trapdoor.close";
pub const SOUND_LOCK_TOGGLE: &str = "minecraft:block.iron_trapdoor.close";

/// Standard block interaction sound volume used across Macaw's Windows.
pub const SOUND_VOLUME: f32 = 0.5;

/// Tooltip lines (translation keys + English fallbacks).
pub const TOOLTIP_HAMMER_KEY: &str = "mcwwindows.hammer.desc";
pub const TOOLTIP_KEY_KEY: &str = "mcwwindows.key.desc";
pub const TOOLTIP_CRAFTING_KEY: &str = "mcwwindows.crafting.desc";

/// Maximum propagation limits matching upstream bytecode.
pub const WINDOW_TOGGLE_MAX_DEPTH: usize = 100;
pub const WINDOW_LOCK_MAX_DEPTH: usize = 1000;
pub const BLINDS_TOGGLE_MAX_DEPTH: usize = 1000;
pub const SHUTTER_TOGGLE_MAX_BUDGET: usize = 100;
pub const SHUTTER_STEP_COST: usize = 2;
pub const GOTHIC_TOGGLE_MAX_DEPTH: usize = 100;

/// Basic ID validation helper.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Whether a click with `held` on a block of `kind` is the block's own, as its `use_item_on`
/// answers it, and not the held item's.
pub fn block_takes_click(kind: BlockKind, block: &str, held: Option<&str>, locked: bool) -> bool {
    let same = held == Some(block);
    match kind {
        BlockKind::WindowBarred | BlockKind::WindowPane => held == Some(KEY_ITEM) || !(locked || same),
        BlockKind::ConnectedWindow => matches!(held, Some(HAMMER_ITEM | VANILLA_SHEARS)),
        BlockKind::Blinds | BlockKind::Shutter | BlockKind::Curtain | BlockKind::GothicWindow => !same,
        _ => false,
    }
}

/// Computes the pitched sound value matching `random * 0.1 + 0.8`.
pub fn interaction_pitch(unit_random: f32) -> f32 {
    unit_random.clamp(0.0, 1.0) * 0.1 + 0.8
}

/// Horizontal facing directions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Facing {
    North,
    East,
    South,
    West,
}

impl Facing {
    /// Parse a serialized lowercase facing string.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Self::North),
            "east" => Some(Self::East),
            "south" => Some(Self::South),
            "west" => Some(Self::West),
            _ => None,
        }
    }

    /// Serialized lowercase string used in blockstate properties.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
        }
    }

    /// Convert Minecraft horizontal yaw (degrees) to player look direction
    /// (matching `BlockPlaceContext.getHorizontalDirection()`).
    pub fn from_yaw(yaw_deg: f32) -> Self {
        let mut y = yaw_deg % 360.0;
        if y < 0.0 {
            y += 360.0;
        }
        // In MC: 0=south, 90=west, 180=north, 270=east
        if !(45.0..315.0).contains(&y) {
            Self::South
        } else if y < 135.0 {
            Self::West
        } else if y < 225.0 {
            Self::North
        } else {
            Self::East
        }
    }

    /// 90 degrees clockwise when viewed from above.
    pub const fn clockwise(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    /// 90 degrees counter-clockwise when viewed from above.
    pub const fn counter_clockwise(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }

    /// Opposite horizontal direction.
    pub const fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    /// Unit `(dx, dz)` step for this direction.
    pub const fn step_xz(self) -> (i32, i32) {
        match self {
            Self::North => (0, -1),
            Self::South => (0, 1),
            Self::East => (1, 0),
            Self::West => (-1, 0),
        }
    }

    /// Returns `true` for East/West (X axis).
    pub const fn is_x_axis(self) -> bool {
        matches!(self, Self::East | Self::West)
    }

    /// Clamp a 4-way facing to the 2-way `ConnectedWindow` facing (`north`/`east`).
    pub const fn clamp_connected(self) -> Self {
        match self {
            Self::West | Self::East => Self::East,
            Self::South | Self::North => Self::North,
        }
    }
}

/// Exact placement facing rules extracted from each block class's `getStateForPlacement`.
pub const fn window_placement_facing(player_look: Facing) -> Facing {
    player_look
}

/// Placement facing for `Blinds` (`getHorizontalDirection().getOpposite()`).
pub const fn blinds_placement_facing(player_look: Facing) -> Facing {
    player_look.opposite()
}

/// Placement facing for `Shutter` (`getHorizontalDirection().getClockWise()`).
pub const fn shutter_placement_facing(player_look: Facing) -> Facing {
    player_look.clockwise()
}

/// Placement facing for `Curtain` (`getHorizontalDirection().getClockWise()`).
pub const fn curtain_placement_facing(player_look: Facing) -> Facing {
    player_look.clockwise()
}

/// Placement facing for `CurtainRod` (`getHorizontalDirection().getOpposite()`).
pub const fn curtain_rod_placement_facing(player_look: Facing) -> Facing {
    player_look.opposite()
}

/// Placement facing for `ArrowSill` (inherits `WindowBase`: `getCounterClockWise()`).
pub const fn arrow_slit_placement_facing(player_look: Facing) -> Facing {
    player_look.counter_clockwise()
}

/// Placement facing for `GothicWindow` (`getHorizontalDirection().getOpposite()`).
pub const fn gothic_placement_facing(player_look: Facing) -> Facing {
    player_look.opposite()
}

/// Placement facing for `OneWayGlass` (`getHorizontalDirection().getCounterClockWise()`).
pub const fn one_way_glass_placement_facing(player_look: Facing) -> Facing {
    player_look.counter_clockwise()
}

/// Placement facing for `OneWayPane` (`getHorizontalDirection()`).
pub const fn one_way_pane_placement_facing(player_look: Facing) -> Facing {
    player_look
}

/// Placement facing for `Parapet` (`getHorizontalDirection().getClockWise()`).
pub const fn parapet_placement_facing(player_look: Facing) -> Facing {
    player_look.clockwise()
}

/// 4-state vertical part (`WindowPart`: `ArrowSill`, `GothicWindow`, `MosaicBlock`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowPart {
    Base,
    Top,
    Middle,
    Bottom,
}

impl WindowPart {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Top => "top",
            Self::Middle => "middle",
            Self::Bottom => "bottom",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "base" => Some(Self::Base),
            "top" => Some(Self::Top),
            "middle" => Some(Self::Middle),
            "bottom" => Some(Self::Bottom),
            _ => None,
        }
    }

    /// Compute vertical connection part matching `WindowBase.WindowState()`.
    pub const fn compute(has_above: bool, has_below: bool) -> Self {
        match (has_above, has_below) {
            (true, true) => Self::Middle,
            (false, true) => Self::Top,
            (true, false) => Self::Bottom,
            (false, false) => Self::Base,
        }
    }

    /// Cycle order for Hammer interaction on `GothicWindow`.
    pub const fn cycle(self) -> Self {
        match self {
            Self::Base => Self::Top,
            Self::Top => Self::Middle,
            Self::Middle => Self::Bottom,
            Self::Bottom => Self::Base,
        }
    }
}

/// 4-state vertical part for `Window` (`*_pane_window`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtendablePart {
    Base,
    Above,
    Middle,
    Below,
}

impl ExtendablePart {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Above => "above",
            Self::Middle => "middle",
            Self::Below => "below",
        }
    }

    /// Compute vertical part matching `Window.WindowState()`.
    pub const fn compute(has_above: bool, has_below: bool) -> Self {
        match (has_above, has_below) {
            (true, true) => Self::Middle,
            (false, true) => Self::Above,
            (true, false) => Self::Below,
            (false, false) => Self::Base,
        }
    }
}

/// 4-state window open/locked property (`WindowBarred` & `Window`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowState {
    Closed,
    OpenLeft,
    OpenRight,
    Locked,
}

impl WindowState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::OpenLeft => "open_left",
            Self::OpenRight => "open_right",
            Self::Locked => "locked",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "closed" => Some(Self::Closed),
            "open_left" => Some(Self::OpenLeft),
            "open_right" => Some(Self::OpenRight),
            "locked" => Some(Self::Locked),
            _ => None,
        }
    }

    /// Determine hinge opening direction from sub-block click coordinates
    /// (`dx = hit.x - pos.x`, `dz = hit.z - pos.z`), matching
    /// `WindowBarred.getHingeDirectionFromContext()`.
    pub fn hinge_from_click(facing: Facing, dx: f64, dz: f64) -> Self {
        let (sx, sz) = facing.step_xz();
        let right = !((sx < 0 && dz < 0.5)
            || (sx > 0 && dz > 0.5)
            || (sz < 0 && dx > 0.5)
            || (sz > 0 && dx < 0.5));
        if right {
            Self::OpenRight
        } else {
            Self::OpenLeft
        }
    }

    /// Target state when using the Window Key on this block.
    pub const fn toggle_lock(self) -> Self {
        if matches!(self, Self::Locked) {
            Self::Closed
        } else {
            Self::Locked
        }
    }

    /// Returns `(next_state, is_opening)` for a non-key click, or `None` if locked.
    pub fn toggle_open(self, facing: Facing, dx: f64, dz: f64) -> Option<(Self, bool)> {
        match self {
            Self::Locked => None,
            Self::Closed => Some((Self::hinge_from_click(facing, dx, dz), true)),
            Self::OpenLeft | Self::OpenRight => Some((Self::Closed, false)),
        }
    }
}

/// 16-state connection status for `ConnectedWindow` (`*_window`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConnectionStatus {
    Base,
    Top,
    Middle,
    Bottom,
    TopL,
    TopM,
    TopR,
    MidL,
    MidM,
    MidR,
    BotL,
    BotM,
    BotR,
    SingleL,
    SingleM,
    SingleR,
}

impl ConnectionStatus {
    pub const ALL: [Self; 16] = [
        Self::Base,
        Self::Top,
        Self::Middle,
        Self::Bottom,
        Self::TopL,
        Self::TopM,
        Self::TopR,
        Self::MidL,
        Self::MidM,
        Self::MidR,
        Self::BotL,
        Self::BotM,
        Self::BotR,
        Self::SingleL,
        Self::SingleM,
        Self::SingleR,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Top => "top",
            Self::Middle => "middle",
            Self::Bottom => "bottom",
            Self::TopL => "top_l",
            Self::TopM => "top_m",
            Self::TopR => "top_r",
            Self::MidL => "mid_l",
            Self::MidM => "mid_m",
            Self::MidR => "mid_r",
            Self::BotL => "bot_l",
            Self::BotM => "bot_m",
            Self::BotR => "bot_r",
            Self::SingleL => "single_l",
            Self::SingleM => "single_m",
            Self::SingleR => "single_r",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.as_str() == s)
    }

    /// Cycle to the next connection status (used by Hammer / Shears).
    pub fn cycle(self) -> Self {
        let idx = Self::ALL.iter().position(|v| *v == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    /// Compute connected window part matching `ConnectedWindow.WindowState()`.
    ///
    /// For `North` facing: left = west, right = east.
    /// For `East` facing: left = north, right = south.
    #[allow(clippy::too_many_arguments)]
    pub const fn compute(
        facing: Facing,
        up: bool,
        down: bool,
        north: bool,
        east: bool,
        south: bool,
        west: bool,
    ) -> Self {
        let (left, right) = match facing.clamp_connected() {
            Facing::North => (west, east),
            Facing::East => (north, south),
            _ => (false, false),
        };
        match (up, down, left, right) {
            (false, true, true, true) => Self::TopM,
            (false, true, true, false) => Self::TopL,
            (false, true, false, true) => Self::TopR,
            (false, true, false, false) => Self::Top,

            (true, true, true, true) => Self::MidM,
            (true, true, true, false) => Self::MidL,
            (true, true, false, true) => Self::MidR,
            (true, true, false, false) => Self::Middle,

            (true, false, true, true) => Self::BotM,
            (true, false, true, false) => Self::BotL,
            (true, false, false, true) => Self::BotR,
            (true, false, false, false) => Self::Bottom,

            (false, false, true, true) => Self::SingleM,
            (false, false, true, false) => Self::SingleL,
            (false, false, false, true) => Self::SingleR,
            (false, false, false, false) => Self::Base,
        }
    }
}

/// 3-state blinds opening mode (`CLOSED -> OPEN -> RAISED -> CLOSED`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlindsState {
    Closed,
    Open,
    Raised,
}

impl BlindsState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::Open => "open",
            Self::Raised => "raised",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "closed" => Some(Self::Closed),
            "open" => Some(Self::Open),
            "raised" => Some(Self::Raised),
            _ => None,
        }
    }

    /// Cycle matching `Blinds.cycleBlindsState()`.
    pub const fn cycle(self) -> Self {
        match self {
            Self::Closed => Self::Open,
            Self::Open => Self::Raised,
            Self::Raised => Self::Closed,
        }
    }

    /// Light blocking level (`15` when closed, `0` when open/raised).
    pub const fn light_block(self) -> u8 {
        match self {
            Self::Closed => 15,
            Self::Open | Self::Raised => 0,
        }
    }
}

/// Vertical part for `Blinds` (`top` when no matching blind above, else `bottom`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GaragePart {
    Top,
    Bottom,
}

impl GaragePart {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }

    pub const fn compute(has_same_above: bool) -> Self {
        if has_same_above {
            Self::Bottom
        } else {
            Self::Top
        }
    }
}

/// Hinge side for `Shutter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShutterHinge {
    Left,
    Right,
}

impl ShutterHinge {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// Compute shutter hinge side matching `Shutter.getHinge()` bytecode.
    ///
    /// Note: upstream checks player look direction `step_xz` and sub-block hit `(dx, dz)` only.
    pub fn compute(player_look: Facing, dx: f64, dz: f64) -> Self {
        let (sx, sz) = player_look.step_xz();
        let right = (sx < 0 && dz < 0.5)
            || (sx > 0 && dz > 0.5)
            || (sz < 0 && dx > 0.5)
            || (sz > 0 && dx < 0.5);
        if right { Self::Right } else { Self::Left }
    }
}

/// 13-state curtain shape enum in exact upstream ordinal order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TiedEnum {
    None,
    Left,
    Right,
    HalfRightTie,
    HalfRight,
    HalfRightBottom,
    HalfLeftTie,
    HalfLeft,
    HalfLeftBottom,
    Single,
    HalfSingle,
    BaseWave,
    BaseHalfWave,
}

impl TiedEnum {
    pub const ALL: [Self; 13] = [
        Self::None,
        Self::Left,
        Self::Right,
        Self::HalfRightTie,
        Self::HalfRight,
        Self::HalfRightBottom,
        Self::HalfLeftTie,
        Self::HalfLeft,
        Self::HalfLeftBottom,
        Self::Single,
        Self::HalfSingle,
        Self::BaseWave,
        Self::BaseHalfWave,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Left => "left",
            Self::Right => "right",
            Self::HalfRightTie => "half_right_tie",
            Self::HalfRight => "half_right",
            Self::HalfRightBottom => "half_right_bottom",
            Self::HalfLeftTie => "half_left_tie",
            Self::HalfLeft => "half_left",
            Self::HalfLeftBottom => "half_left_bottom",
            Self::Single => "single",
            Self::HalfSingle => "half_single",
            Self::BaseWave => "base_wave",
            Self::BaseHalfWave => "base_half_wave",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.as_str() == s)
    }

    /// Cycle forward (standing) or backward (crouching), matching `Curtain.useItemOn()`.
    pub fn cycle(self, crouching: bool) -> Self {
        let idx = Self::ALL.iter().position(|v| *v == self).unwrap_or(0) as isize;
        let step = if crouching { -1 } else { 1 };
        let len = Self::ALL.len() as isize;
        Self::ALL[((idx + step + len) % len) as usize]
    }
}

/// 2-state flower pot detection for `Parapet`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParapetFlower {
    Flower,
    Empty,
}

impl ParapetFlower {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Flower => "flower",
            Self::Empty => "empty",
        }
    }

    pub const fn from_flower_pot(is_flower_pot: bool) -> Self {
        if is_flower_pot {
            Self::Flower
        } else {
            Self::Empty
        }
    }
}

/// Vertical neighbors toggled together by `WindowBarred.toggleWindowState()`.
pub const fn window_toggle_neighbors(pos: [i32; 3]) -> [[i32; 3]; 2] {
    [
        [pos[0], pos[1] + 1, pos[2]],
        [pos[0], pos[1] - 1, pos[2]],
    ]
}

/// Neighbors locked together by `WindowBarred.lockWindow()` (perp horizontal + vertical).
pub const fn window_lock_neighbors(pos: [i32; 3], facing: Facing) -> [[i32; 3]; 4] {
    let (h1, h2) = if facing.is_x_axis() {
        ([pos[0], pos[1], pos[2] + 1], [pos[0], pos[1], pos[2] - 1])
    } else {
        ([pos[0] + 1, pos[1], pos[2]], [pos[0] - 1, pos[1], pos[2]])
    };
    [
        h1,
        h2,
        [pos[0], pos[1] + 1, pos[2]],
        [pos[0], pos[1] - 1, pos[2]],
    ]
}

/// 6 orthogonal neighbors toggled together by `Blinds.toggleBlinds()`.
pub const fn blinds_toggle_neighbors(pos: [i32; 3]) -> [[i32; 3]; 6] {
    [
        [pos[0], pos[1], pos[2] + 1],
        [pos[0], pos[1], pos[2] - 1],
        [pos[0] + 1, pos[1], pos[2]],
        [pos[0] - 1, pos[1], pos[2]],
        [pos[0], pos[1] - 1, pos[2]],
        [pos[0], pos[1] + 1, pos[2]],
    ]
}

/// 7 neighbors toggled together by `Shutter.toggleShutter()` (includes `y - 2`).
pub const fn shutter_toggle_neighbors(pos: [i32; 3]) -> [[i32; 3]; 7] {
    [
        [pos[0], pos[1], pos[2] + 1],
        [pos[0], pos[1], pos[2] - 1],
        [pos[0] + 1, pos[1], pos[2]],
        [pos[0] - 1, pos[1], pos[2]],
        [pos[0], pos[1] - 1, pos[2]],
        [pos[0], pos[1] - 2, pos[2]],
        [pos[0], pos[1] + 1, pos[2]],
    ]
}
