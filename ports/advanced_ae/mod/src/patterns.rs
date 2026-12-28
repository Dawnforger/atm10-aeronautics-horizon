//! Pure-Rust Advanced Processing Pattern direction routing and Stock Export delta math.

/// Push face direction matching `adv_pattern_provider` / `small_adv_pattern_provider` blockstates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PushDirection {
    All,
    North,
    South,
    East,
    West,
    Up,
    Down,
}

impl PushDirection {
    pub const ALL: [PushDirection; 7] = [
        PushDirection::All,
        PushDirection::North,
        PushDirection::South,
        PushDirection::East,
        PushDirection::West,
        PushDirection::Up,
        PushDirection::Down,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            PushDirection::All => "all",
            PushDirection::North => "north",
            PushDirection::South => "south",
            PushDirection::East => "east",
            PushDirection::West => "west",
            PushDirection::Up => "up",
            PushDirection::Down => "down",
        }
    }

    pub fn from_str_name(s: &str) -> Option<Self> {
        match s {
            "all" => Some(PushDirection::All),
            "north" => Some(PushDirection::North),
            "south" => Some(PushDirection::South),
            "east" => Some(PushDirection::East),
            "west" => Some(PushDirection::West),
            "up" => Some(PushDirection::Up),
            "down" => Some(PushDirection::Down),
            _ => None,
        }
    }

    /// Cycle to the next face direction (matches wrenching the provider).
    pub fn next(self) -> Self {
        match self {
            PushDirection::All => PushDirection::Up,
            PushDirection::Up => PushDirection::Down,
            PushDirection::Down => PushDirection::North,
            PushDirection::North => PushDirection::South,
            PushDirection::South => PushDirection::West,
            PushDirection::West => PushDirection::East,
            PushDirection::East => PushDirection::All,
        }
    }

    /// Relative offset vector for directional faces (`None` for `All`).
    pub fn offset(self) -> Option<[i32; 3]> {
        match self {
            PushDirection::All => None,
            PushDirection::North => Some([0, 0, -1]),
            PushDirection::South => Some([0, 0, 1]),
            PushDirection::East => Some([1, 0, 0]),
            PushDirection::West => Some([-1, 0, 0]),
            PushDirection::Up => Some([0, 1, 0]),
            PushDirection::Down => Some([0, -1, 0]),
        }
    }
}

/// Pattern slot capacity for Advanced Pattern Provider variants.
pub const SMALL_ADV_PATTERN_PROVIDER_SLOTS: usize = 9;
pub const LARGE_ADV_PATTERN_PROVIDER_SLOTS: usize = 36;

/// Compute how many items a Stock Export Bus should export to reach `target_stock`.
pub fn stock_export_delta(current_in_target: u32, target_stock: u32, max_transfer: u32) -> u32 {
    target_stock.saturating_sub(current_in_target).min(max_transfer)
}
