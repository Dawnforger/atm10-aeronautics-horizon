//! Pure domain rules for Ars Énergistique (`arseng`).
//!
//! Contains zero Horizon types so every formula, capacity table, cell state machine,
//! energy converter ratio, P2P tunnel rule, and network pool can be unit-tested directly
//! in `tests/logic`. Values match `arseng-2.1.1-beta.jar` bytecode verbatim.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "arseng";

/// AE2 key identifier registered by `SourceKeyType`.
pub const SOURCE_KEY_ID: &str = "arseng:source";

/// `SourceKeyType.getAmountPerByte()` — 1,000 source per AE byte.
pub const SOURCE_AMOUNT_PER_BYTE: i64 = 1_000;

/// `SourceKeyType.getAmountPerOperation()` — 1,000 source per transfer operation.
pub const SOURCE_AMOUNT_PER_OPERATION: i64 = 1_000;

/// `SourceCellInventory` clamps single extract requests to `Integer.MAX_VALUE`.
pub const MAX_TRANSFER: i64 = i32::MAX as i64;

/// `MESourceJarBlockEntity.clampedFill()` caps client-synced visual fill at 10,000.
pub const JAR_VISUAL_MAX_FILL: i32 = 10_000;

/// `MESourceJarBlockEntity.getSourceCapacity()` fallback when detached from a grid.
pub const JAR_DETACHED_CAPACITY: i32 = 10_000;

/// `PortableSourceCellItem` ARGB/RGB color passed to `AbstractPortableCell` (`11562973`).
pub const PORTABLE_CELL_TINT: u32 = 0xB06FDD;

/// `PortableSourceCellItem.getChargeRate()` base AE/t before energy card multiplier.
pub const PORTABLE_CELL_BASE_CHARGE_RATE: f64 = 80.0;

/// `SourceCellItem.getTotalBytes()` multiplier: `100 * 4^(tier.index - 1)`.
pub const STORAGE_CELL_BASE_BYTES: i64 = 100;

/// `PortableSourceCellItem.getTotalBytes()` multiplier: `50 * 4^(tier.index - 1)`.
pub const PORTABLE_CELL_BASE_BYTES: i64 = 50;

/// `SourceCellItem.getUpgrades()` slot count (1 Void Card max).
pub const STORAGE_CELL_UPGRADE_SLOTS: usize = 1;

/// `PortableSourceCellItem.getUpgrades()` slot count (max 2 Energy Cards + 1 Void Card).
pub const PORTABLE_CELL_UPGRADE_SLOTS: usize = 3;

/// `ArsEngItems.initCellUpgrades()` registers at most 2 Energy Cards on portable source cells.
pub const PORTABLE_CELL_MAX_ENERGY_CARDS: u32 = 2;

/// `SpellP2PTunnelPart.getPowerDrainPerTick()` idle AE/t drain (`0.5f`).
pub const SPELL_P2P_POWER_DRAIN_PER_TICK: f32 = 0.5;

/// `ArsEngConfig.AE_PER_SOURCE` default (`16.0`).
pub const DEFAULT_AE_PER_SOURCE: f64 = 16.0;

/// `ArsEngConfig.OUTPUT_P2P_BUFFER` default (`1000`).
pub const DEFAULT_OUTPUT_P2P_BUFFER: i32 = 1_000;

/// Base source jar capacity used by Horizon standalone ME source pools per attached jar.
pub const STANDALONE_SOURCE_PER_JAR: i64 = 10_000;

/// Block IDs declared by `arseng`.
pub const BLOCK_ME_SOURCE_JAR: &str = "arseng:me_source_jar";
pub const BLOCK_SOURCE_ACCEPTOR: &str = "arseng:source_acceptor";
pub const ALL_BLOCKS: [&str; 2] = [BLOCK_ME_SOURCE_JAR, BLOCK_SOURCE_ACCEPTOR];

/// Item IDs declared by `arseng`.
pub const ITEM_ME_SOURCE_JAR: &str = "arseng:me_source_jar";
pub const ITEM_SOURCE_ACCEPTOR: &str = "arseng:source_acceptor";
pub const ITEM_CABLE_SOURCE_ACCEPTOR: &str = "arseng:cable_source_acceptor";
pub const ITEM_SOURCE_CELL_HOUSING: &str = "arseng:source_cell_housing";
pub const ITEM_SOURCE_P2P_TUNNEL: &str = "arseng:source_p2p_tunnel";
pub const ITEM_SPELL_P2P_TUNNEL: &str = "arseng:spell_p2p_tunnel";

pub const ITEM_SOURCE_CELL_1K: &str = "arseng:source_storage_cell_1k";
pub const ITEM_SOURCE_CELL_4K: &str = "arseng:source_storage_cell_4k";
pub const ITEM_SOURCE_CELL_16K: &str = "arseng:source_storage_cell_16k";
pub const ITEM_SOURCE_CELL_64K: &str = "arseng:source_storage_cell_64k";
pub const ITEM_SOURCE_CELL_256K: &str = "arseng:source_storage_cell_256k";

pub const ITEM_PORTABLE_CELL_1K: &str = "arseng:portable_source_cell_1k";
pub const ITEM_PORTABLE_CELL_4K: &str = "arseng:portable_source_cell_4k";
pub const ITEM_PORTABLE_CELL_16K: &str = "arseng:portable_source_cell_16k";
pub const ITEM_PORTABLE_CELL_64K: &str = "arseng:portable_source_cell_64k";
pub const ITEM_PORTABLE_CELL_256K: &str = "arseng:portable_source_cell_256k";

pub const STORAGE_CELL_ITEMS: [&str; 5] = [
    ITEM_SOURCE_CELL_1K,
    ITEM_SOURCE_CELL_4K,
    ITEM_SOURCE_CELL_16K,
    ITEM_SOURCE_CELL_64K,
    ITEM_SOURCE_CELL_256K,
];

pub const PORTABLE_CELL_ITEMS: [&str; 5] = [
    ITEM_PORTABLE_CELL_1K,
    ITEM_PORTABLE_CELL_4K,
    ITEM_PORTABLE_CELL_16K,
    ITEM_PORTABLE_CELL_64K,
    ITEM_PORTABLE_CELL_256K,
];

pub const ALL_CELL_ITEMS: [&str; 10] = [
    ITEM_SOURCE_CELL_1K,
    ITEM_SOURCE_CELL_4K,
    ITEM_SOURCE_CELL_16K,
    ITEM_SOURCE_CELL_64K,
    ITEM_SOURCE_CELL_256K,
    ITEM_PORTABLE_CELL_1K,
    ITEM_PORTABLE_CELL_4K,
    ITEM_PORTABLE_CELL_16K,
    ITEM_PORTABLE_CELL_64K,
    ITEM_PORTABLE_CELL_256K,
];

pub const ALL_ITEMS: [&str; 16] = [
    ITEM_ME_SOURCE_JAR,
    ITEM_SOURCE_ACCEPTOR,
    ITEM_CABLE_SOURCE_ACCEPTOR,
    ITEM_SOURCE_CELL_HOUSING,
    ITEM_SOURCE_CELL_1K,
    ITEM_SOURCE_CELL_4K,
    ITEM_SOURCE_CELL_16K,
    ITEM_SOURCE_CELL_64K,
    ITEM_SOURCE_CELL_256K,
    ITEM_PORTABLE_CELL_1K,
    ITEM_PORTABLE_CELL_4K,
    ITEM_PORTABLE_CELL_16K,
    ITEM_PORTABLE_CELL_64K,
    ITEM_PORTABLE_CELL_256K,
    ITEM_SOURCE_P2P_TUNNEL,
    ITEM_SPELL_P2P_TUNNEL,
];

/// Data component IDs stored on cell stacks.
/// `ArsEngComponents.SOURCE_CELL_AMOUNT` is registered as `arseng:source_amount`.
pub const COMP_CELL_AMOUNT: &str = "arseng:source_amount";
pub const COMP_CELL_VOID: &str = "arseng:source_cell_void";
pub const COMP_CELL_ENERGY_CARDS: &str = "arseng:source_cell_energy_cards";

/// Placeholder-free identifier validator (`[a-z0-9_.-:]`).
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Mirror of `ArsEngConfig.SPEC`.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// How much AE energy the Source Converter produces per unit of source (`>= 0.0`).
    pub ae_per_source: f64,
    /// Maximum source capacity of Source P2P output tunnels (`0..=i32::MAX`).
    pub output_p2p_buffer: i32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ae_per_source: DEFAULT_AE_PER_SOURCE,
            output_p2p_buffer: DEFAULT_OUTPUT_P2P_BUFFER,
        }
    }
}

impl Config {
    /// Set `ae_per_source`, rejecting negative or non-finite values.
    pub fn set_ae_per_source(&mut self, value: f64) -> Result<f64, &'static str> {
        if !value.is_finite() || value < 0.0 {
            return Err("ae_per_source must be a finite number >= 0");
        }
        self.ae_per_source = value;
        Ok(value)
    }

    /// Set `output_p2p_buffer`, rejecting negative values.
    pub fn set_output_p2p_buffer(&mut self, value: i32) -> Result<i32, &'static str> {
        if value < 0 {
            return Err("output_p2p_buffer must be >= 0");
        }
        self.output_p2p_buffer = value;
        Ok(value)
    }
}

/// AE2 `StorageTier` subset used by Ars Énergistique cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StorageTier {
    K1,
    K4,
    K16,
    K64,
    K256,
}

impl StorageTier {
    pub const ALL: [StorageTier; 5] = [
        StorageTier::K1,
        StorageTier::K4,
        StorageTier::K16,
        StorageTier::K64,
        StorageTier::K256,
    ];

    /// 1-based AE2 `StorageTier.index()`.
    pub const fn index(self) -> u32 {
        match self {
            StorageTier::K1 => 1,
            StorageTier::K4 => 2,
            StorageTier::K16 => 3,
            StorageTier::K64 => 4,
            StorageTier::K256 => 5,
        }
    }

    /// Short suffix (`1k`, `4k`, `16k`, `64k`, `256k`).
    pub const fn label(self) -> &'static str {
        match self {
            StorageTier::K1 => "1k",
            StorageTier::K4 => "4k",
            StorageTier::K16 => "16k",
            StorageTier::K64 => "64k",
            StorageTier::K256 => "256k",
        }
    }

    /// AE2 `StorageTier.idleDrain()` in AE/t.
    pub const fn idle_drain(self) -> f64 {
        match self {
            StorageTier::K1 => 0.5,
            StorageTier::K4 => 1.0,
            StorageTier::K16 => 1.5,
            StorageTier::K64 => 2.0,
            StorageTier::K256 => 2.5,
        }
    }

    /// `SourceCellItem.getTotalBytes()`: `100 * 4^(index - 1)`.
    pub const fn storage_bytes(self) -> i64 {
        STORAGE_CELL_BASE_BYTES * (1_i64 << (2 * (self.index() - 1)))
    }

    /// `PortableSourceCellItem.getTotalBytes()`: `50 * 4^(index - 1)`.
    pub const fn portable_bytes(self) -> i64 {
        PORTABLE_CELL_BASE_BYTES * (1_i64 << (2 * (self.index() - 1)))
    }

    /// Total source capacity of a `SourceCellItem` of this tier.
    pub const fn storage_capacity(self) -> i64 {
        self.storage_bytes() * SOURCE_AMOUNT_PER_BYTE
    }

    /// Total source capacity of a `PortableSourceCellItem` of this tier.
    pub const fn portable_capacity(self) -> i64 {
        self.portable_bytes() * SOURCE_AMOUNT_PER_BYTE
    }

    /// Item ID of the AE2 cell component recovered on disassembly.
    pub const fn cell_component_id(self) -> &'static str {
        match self {
            StorageTier::K1 => "ae2:cell_component_1k",
            StorageTier::K4 => "ae2:cell_component_4k",
            StorageTier::K16 => "ae2:cell_component_16k",
            StorageTier::K64 => "ae2:cell_component_64k",
            StorageTier::K256 => "ae2:cell_component_256k",
        }
    }

    /// Item ID of the ME Source Storage Cell for this tier.
    pub const fn storage_cell_item(self) -> &'static str {
        match self {
            StorageTier::K1 => ITEM_SOURCE_CELL_1K,
            StorageTier::K4 => ITEM_SOURCE_CELL_4K,
            StorageTier::K16 => ITEM_SOURCE_CELL_16K,
            StorageTier::K64 => ITEM_SOURCE_CELL_64K,
            StorageTier::K256 => ITEM_SOURCE_CELL_256K,
        }
    }

    /// Item ID of the Portable Source Cell for this tier.
    pub const fn portable_cell_item(self) -> &'static str {
        match self {
            StorageTier::K1 => ITEM_PORTABLE_CELL_1K,
            StorageTier::K4 => ITEM_PORTABLE_CELL_4K,
            StorageTier::K16 => ITEM_PORTABLE_CELL_16K,
            StorageTier::K64 => ITEM_PORTABLE_CELL_64K,
            StorageTier::K256 => ITEM_PORTABLE_CELL_256K,
        }
    }
}

/// Whether a cell is a drive-mounted ME Source Cell or a handheld Portable Source Cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CellKind {
    Storage,
    Portable,
}

impl CellKind {
    pub const fn upgrade_slots(self) -> usize {
        match self {
            CellKind::Storage => STORAGE_CELL_UPGRADE_SLOTS,
            CellKind::Portable => PORTABLE_CELL_UPGRADE_SLOTS,
        }
    }

    pub const fn total_bytes(self, tier: StorageTier) -> i64 {
        match self {
            CellKind::Storage => tier.storage_bytes(),
            CellKind::Portable => tier.portable_bytes(),
        }
    }

    pub const fn capacity(self, tier: StorageTier) -> i64 {
        match self {
            CellKind::Storage => tier.storage_capacity(),
            CellKind::Portable => tier.portable_capacity(),
        }
    }

    pub const fn item_id(self, tier: StorageTier) -> &'static str {
        match self {
            CellKind::Storage => tier.storage_cell_item(),
            CellKind::Portable => tier.portable_cell_item(),
        }
    }
}

/// Parse an item ID into its `(CellKind, StorageTier)` if it is an `arseng` cell.
pub fn parse_cell_item(item_id: &str) -> Option<(CellKind, StorageTier)> {
    match item_id {
        ITEM_SOURCE_CELL_1K => Some((CellKind::Storage, StorageTier::K1)),
        ITEM_SOURCE_CELL_4K => Some((CellKind::Storage, StorageTier::K4)),
        ITEM_SOURCE_CELL_16K => Some((CellKind::Storage, StorageTier::K16)),
        ITEM_SOURCE_CELL_64K => Some((CellKind::Storage, StorageTier::K64)),
        ITEM_SOURCE_CELL_256K => Some((CellKind::Storage, StorageTier::K256)),
        ITEM_PORTABLE_CELL_1K => Some((CellKind::Portable, StorageTier::K1)),
        ITEM_PORTABLE_CELL_4K => Some((CellKind::Portable, StorageTier::K4)),
        ITEM_PORTABLE_CELL_16K => Some((CellKind::Portable, StorageTier::K16)),
        ITEM_PORTABLE_CELL_64K => Some((CellKind::Portable, StorageTier::K64)),
        ITEM_PORTABLE_CELL_256K => Some((CellKind::Portable, StorageTier::K256)),
        _ => None,
    }
}

/// `PortableSourceCellItem.getChargeRate()`: `80.0 * (energy_cards + 1)`, clamped to 2 cards.
pub fn portable_charge_rate(energy_cards: u32) -> f64 {
    let cards = energy_cards.min(PORTABLE_CELL_MAX_ENERGY_CARDS);
    PORTABLE_CELL_BASE_CHARGE_RATE * f64::from(cards + 1)
}

/// AE2 `CellState` indicator for LED / tooltip status matching `SourceCellInventory.getStatus()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellStatus {
    Empty,
    NotEmpty,
    TypesFull,
    Full,
}

impl CellStatus {
    pub const fn label(self) -> &'static str {
        match self {
            CellStatus::Empty => "Empty",
            CellStatus::NotEmpty => "In Use",
            CellStatus::TypesFull => "Over Half",
            CellStatus::Full => "Full",
        }
    }

    pub const fn led_color(self) -> u32 {
        match self {
            CellStatus::Empty => 0xFF55FF55,
            CellStatus::NotEmpty => 0xFF55FFFF,
            CellStatus::TypesFull => 0xFFFFAA00,
            CellStatus::Full => 0xFFFF5555,
        }
    }
}

/// Pure mirror of `SourceCellInventory.java`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCell {
    pub kind: CellKind,
    pub tier: StorageTier,
    pub amount: i64,
    pub has_void_card: bool,
    pub energy_cards: u32,
}

impl SourceCell {
    pub fn new(kind: CellKind, tier: StorageTier) -> Self {
        Self {
            kind,
            tier,
            amount: 0,
            has_void_card: false,
            energy_cards: 0,
        }
    }

    pub fn from_item_id(
        item_id: &str,
        amount: i64,
        has_void_card: bool,
        energy_cards: u32,
    ) -> Option<Self> {
        let (kind, tier) = parse_cell_item(item_id)?;
        let cap = kind.capacity(tier);
        let max_energy = if kind == CellKind::Portable {
            PORTABLE_CELL_MAX_ENERGY_CARDS
        } else {
            0
        };
        Some(Self {
            kind,
            tier,
            amount: amount.clamp(0, cap),
            has_void_card,
            energy_cards: energy_cards.min(max_energy),
        })
    }

    pub const fn total_bytes(&self) -> i64 {
        self.kind.total_bytes(self.tier)
    }

    pub const fn capacity(&self) -> i64 {
        self.kind.capacity(self.tier)
    }

    pub const fn idle_drain(&self) -> f64 {
        self.tier.idle_drain()
    }

    pub const fn used_bytes(&self) -> i64 {
        if self.amount <= 0 {
            0
        } else {
            (self.amount + SOURCE_AMOUNT_PER_BYTE - 1) / SOURCE_AMOUNT_PER_BYTE
        }
    }

    pub fn free_space(&self) -> i64 {
        (self.capacity() - self.amount).max(0)
    }

    pub fn fill_ratio(&self) -> f64 {
        let cap = self.capacity();
        if cap <= 0 {
            0.0
        } else {
            (self.amount as f64 / cap as f64).clamp(0.0, 1.0)
        }
    }

    pub fn status(&self) -> CellStatus {
        if self.amount <= 0 {
            CellStatus::Empty
        } else if self.amount >= self.capacity() {
            CellStatus::Full
        } else if self.amount > self.capacity() / 2 {
            CellStatus::TypesFull
        } else {
            CellStatus::NotEmpty
        }
    }

    pub fn charge_rate(&self) -> Option<f64> {
        (self.kind == CellKind::Portable).then(|| portable_charge_rate(self.energy_cards))
    }

    /// Mirror of `SourceCellInventory.insert(SourceKey, requested, action)`.
    ///
    /// - Bytecode does NOT clamp `insert` to `MAX_TRANSFER` (only `extract` clamps).
    /// - Stores at most `capacity - amount`.
    /// - When a Void Card is installed, reports the full `requested` as accepted
    ///   while capping the stored source at `capacity`.
    pub fn insert(&mut self, requested: i64, simulate: bool) -> i64 {
        if requested <= 0 {
            return 0;
        }
        let inserted = requested.min(self.free_space());
        if !simulate && inserted > 0 {
            self.amount = (self.amount + inserted).min(self.capacity());
        }
        if self.has_void_card {
            requested
        } else {
            inserted
        }
    }

    /// Mirror of `SourceCellInventory.extract(SourceKey, requested, action)`.
    pub fn extract(&mut self, requested: i64, simulate: bool) -> i64 {
        if requested <= 0 || self.amount <= 0 {
            return 0;
        }
        let req = requested.min(MAX_TRANSFER);
        let extracted = req.min(self.amount);
        if !simulate && extracted > 0 {
            self.amount = (self.amount - extracted).max(0);
        }
        extracted
    }

    /// Cells can be disassembled when they hold no source (matching AE2 cell disassembly).
    pub fn can_disassemble(&self) -> bool {
        self.amount == 0
    }

    /// Returns the items yielded by disassembling this cell, matching the 10
    /// `ae2:storage_cell_disassembly` recipe JSONs in the source jar.
    pub fn disassembly_items(&self) -> Vec<(&'static str, u32)> {
        let mut out = vec![
            (self.tier.cell_component_id(), 1),
            (ITEM_SOURCE_CELL_HOUSING, 1),
        ];
        if self.kind == CellKind::Portable {
            out.push(("ae2:chest", 1));
            out.push(("ae2:energy_cell", 1));
        }
        out
    }

    /// Human-readable single-line summary used in commands and tooltips.
    pub fn summary(&self) -> String {
        let cap = self.capacity();
        let void_tag = if self.has_void_card { " [Void]" } else { "" };
        format!(
            "{} / {} Source ({} / {} B){void_tag}",
            format_source(self.amount),
            format_source(cap),
            self.used_bytes(),
            self.total_bytes(),
        )
    }
}

/// Mirror of `SourceEnergyAdaptor.java` conversion math.
pub mod converter {
    /// Convert a quantity of Source into AE energy.
    pub fn source_to_ae(source: i32, ae_per_source: f64) -> f64 {
        if source <= 0 || !ae_per_source.is_finite() || ae_per_source <= 0.0 {
            0.0
        } else {
            f64::from(source) * ae_per_source
        }
    }

    /// Mirror of `SourceEnergyAdaptor.getSourceCapacity()`.
    pub fn ae_to_source_capacity(max_stored_ae: f64, ae_per_source: f64) -> i32 {
        if !max_stored_ae.is_finite()
            || max_stored_ae <= 0.0
            || !ae_per_source.is_finite()
            || ae_per_source <= 0.0
        {
            return 0;
        }
        let raw = max_stored_ae / ae_per_source;
        if raw >= f64::from(i32::MAX) {
            i32::MAX
        } else {
            raw as i32
        }
    }

    /// Mirror of `SourceEnergyAdaptor.getSource()`: `capacity - round(ae_demand / ae_per_source)`.
    pub fn current_source(capacity: i32, ae_demand: f64, ae_per_source: f64) -> i32 {
        if capacity <= 0 || !ae_per_source.is_finite() || ae_per_source <= 0.0 {
            return 0;
        }
        let missing = (ae_demand.max(0.0) / ae_per_source).round() as i64;
        (i64::from(capacity) - missing).clamp(0, i64::from(i32::MAX)) as i32
    }

    /// Mirror of `SourceEnergyAdaptor.receiveSource(amount, simulate)`.
    /// Returns `(accepted_source, ae_to_inject)`.
    pub fn receive_source(
        requested: i32,
        current: i32,
        capacity: i32,
        ae_per_source: f64,
    ) -> (i32, f64) {
        if requested <= 0 || capacity <= current {
            return (0, 0.0);
        }
        let room = capacity.saturating_sub(current);
        let accepted = requested.min(room);
        let ae = source_to_ae(accepted, ae_per_source);
        (accepted, ae)
    }
}

/// Swap between `arseng:source_acceptor` block item and `arseng:cable_source_acceptor` part item.
pub fn swap_converter_form(item_id: &str) -> Option<&'static str> {
    match item_id {
        ITEM_SOURCE_ACCEPTOR => Some(ITEM_CABLE_SOURCE_ACCEPTOR),
        ITEM_CABLE_SOURCE_ACCEPTOR => Some(ITEM_SOURCE_ACCEPTOR),
        _ => None,
    }
}

/// Horizontal facing matching `assets/arseng/blockstates/me_source_jar.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Facing {
    North,
    South,
    East,
    West,
}

impl Facing {
    pub const fn as_str(self) -> &'static str {
        match self {
            Facing::North => "north",
            Facing::South => "south",
            Facing::East => "east",
            Facing::West => "west",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "north" => Some(Facing::North),
            "south" => Some(Facing::South),
            "east" => Some(Facing::East),
            "west" => Some(Facing::West),
            _ => None,
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Facing::North => Facing::South,
            Facing::South => Facing::North,
            Facing::East => Facing::West,
            Facing::West => Facing::East,
        }
    }
}

/// Block face directions used by `MESourceJarBlockEntity.getGridConnectableSides` and Spell P2P.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Direction {
    pub const fn step(self) -> [i32; 3] {
        match self {
            Direction::Down => [0, -1, 0],
            Direction::Up => [0, 1, 0],
            Direction::North => [0, 0, -1],
            Direction::South => [0, 0, 1],
            Direction::West => [-1, 0, 0],
            Direction::East => [1, 0, 0],
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Direction::Down => "down",
            Direction::Up => "up",
            Direction::North => "north",
            Direction::South => "south",
            Direction::West => "west",
            Direction::East => "east",
        }
    }

    pub fn from_facing(f: Facing) -> Self {
        match f {
            Facing::North => Direction::North,
            Facing::South => Direction::South,
            Facing::East => Direction::East,
            Facing::West => Direction::West,
        }
    }
}

/// Mirror of `MESourceJarBlockEntity.getGridConnectableSides()`: `UP`, `DOWN`, and `BACK`.
pub fn jar_connectable_sides(facing: Facing) -> [Direction; 3] {
    [
        Direction::Up,
        Direction::Down,
        Direction::from_facing(facing.opposite()),
    ]
}

/// Mirror of `MESourceJarBlockEntity.clampedFill()`.
pub fn jar_clamped_fill(source: i64) -> i32 {
    source.clamp(0, i64::from(JAR_VISUAL_MAX_FILL)) as i32
}

/// Mirror of `MESourceJarBlock.getAnalogOutputSignal()`:
/// `floor(clampedFill() / 10000.0 * 15.0)`.
pub fn jar_comparator_output(source: i64) -> i32 {
    let fill = f64::from(jar_clamped_fill(source));
    ((fill / f64::from(JAR_VISUAL_MAX_FILL)) * 15.0).floor() as i32
}

/// Pure mirror of `SourceP2PTunnelPart` buffer behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceP2PTunnel {
    pub frequency: u16,
    pub buffer: i32,
    pub max_buffer: i32,
}

impl SourceP2PTunnel {
    pub fn new(frequency: u16, max_buffer: i32) -> Self {
        Self {
            frequency,
            buffer: 0,
            max_buffer: max_buffer.max(0),
        }
    }

    /// Receive source into the output tunnel's internal buffer.
    pub fn receive(&mut self, amount: i32, simulate: bool) -> i32 {
        if amount <= 0 {
            return 0;
        }
        let room = (self.max_buffer - self.buffer).max(0);
        let accepted = amount.min(room);
        if !simulate {
            self.buffer += accepted;
        }
        accepted
    }

    /// Extract source from the output tunnel's internal buffer.
    pub fn extract(&mut self, amount: i32, simulate: bool) -> i32 {
        if amount <= 0 || self.buffer <= 0 {
            return 0;
        }
        let extracted = amount.min(self.buffer);
        if !simulate {
            self.buffer -= extracted;
        }
        extracted
    }
}

/// Exact item IDs listed in `data/arseng/tags/item/p2p_attunements/spell_p2p_tunnel.json`.
pub const SPELL_P2P_ATTUNEMENT_ITEMS: [&str; 9] = [
    "ars_nouveau:novice_spell_book",
    "ars_nouveau:apprentice_spell_book",
    "ars_nouveau:archmage_spell_book",
    "ars_nouveau:creative_spell_book",
    "ars_nouveau:spell_prism",
    "ars_nouveau:void_prism",
    "ars_nouveau:spell_parchment",
    "ars_nouveau:spell_bow",
    "ars_nouveau:spell_crossbow",
];

/// Exact tag IDs listed in `data/arseng/tags/item/p2p_attunements/source_p2p_tunnel.json`.
pub const SOURCE_P2P_ATTUNEMENT_TAGS: [&str; 6] = [
    "c:gems/source",
    "c:storage_blocks/source",
    "c:logs/archwood",
    "ars_nouveau:an_decorative",
    "ars_nouveau:magic_saplings",
    "ars_nouveau:magic_plants",
];

/// Returns true if `item_id` attunes a Spell P2P Tunnel.
pub fn is_spell_p2p_attunement(item_id: &str) -> bool {
    SPELL_P2P_ATTUNEMENT_ITEMS.contains(&item_id)
}

/// Mirror of `SpellP2PTunnelPart` projectile redirection speed:
/// `max(0.1, 0.5 + 0.1 * min(2.0, accelerate - 0.5 * decelerate))`.
pub fn spell_p2p_speed(accelerate: i32, decelerate: i32) -> f64 {
    let net = f64::from(accelerate.max(0)) - 0.5 * f64::from(decelerate.max(0));
    (0.5 + 0.1 * net.min(2.0)).max(0.1)
}

/// Velocity vector emitted by a Spell P2P output facing `dir`.
pub fn spell_p2p_velocity(dir: Direction, accelerate: i32, decelerate: i32) -> [f64; 3] {
    let speed = spell_p2p_speed(accelerate, decelerate);
    let step = dir.step();
    [
        f64::from(step[0]) * speed,
        f64::from(step[1]) * speed,
        f64::from(step[2]) * speed,
    ]
}

/// Exact metadata for the 3 `ars_nouveau:enchanting_apparatus` recipes in `arseng-2.1.1-beta.jar`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApparatusRecipeSpec {
    pub result: &'static str,
    pub reagent: &'static str,
    pub source_cost: u32,
    pub pedestals: &'static [&'static str],
}

pub const APPARATUS_RECIPES: [ApparatusRecipeSpec; 3] = [
    ApparatusRecipeSpec {
        result: ITEM_ME_SOURCE_JAR,
        reagent: "ars_nouveau:source_jar",
        source_cost: 0,
        pedestals: &["ars_nouveau:manipulation_essence", "#ae2:interface"],
    },
    ApparatusRecipeSpec {
        result: ITEM_SOURCE_ACCEPTOR,
        reagent: "ae2:energy_acceptor",
        source_cost: 10_000,
        pedestals: &[
            "ars_nouveau:source_gem_block",
            "ars_nouveau:source_gem_block",
            "ars_nouveau:source_gem_block",
            "ars_nouveau:source_gem_block",
            "minecraft:gold_block",
            "minecraft:gold_block",
            "minecraft:gold_block",
            "minecraft:gold_block",
        ],
    },
    ApparatusRecipeSpec {
        result: ITEM_SOURCE_CELL_HOUSING,
        reagent: "ae2:item_cell_housing",
        source_cost: 0,
        pedestals: &[
            "ars_nouveau:manipulation_essence",
            "ars_nouveau:manipulation_essence",
            "ars_nouveau:source_gem",
            "ars_nouveau:source_gem",
            "minecraft:gold_ingot",
            "minecraft:gold_ingot",
            "minecraft:gold_ingot",
            "minecraft:gold_ingot",
        ],
    },
];

/// Placed ME Source Jar tracked in the standalone Horizon network pool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JarNode {
    pub facing: Facing,
    pub visual_fill: i32,
}

/// Deterministic standalone world state for `arseng` (no HashMap iteration order).
#[derive(Debug, Clone, Default)]
pub struct WorldState {
    pub config: Config,
    /// Placed ME Source Jars keyed by `(dimension, pos)`.
    pub jars: BTreeMap<(String, [i32; 3]), JarNode>,
    /// Placed Source Converters keyed by `(dimension, pos)`.
    pub converters: BTreeMap<(String, [i32; 3]), f64>,
    /// Shared digital Source pool stored across jars in Horizon standalone mode.
    pub network_source: i64,
    /// Total AE energy produced via Source Converters.
    pub total_ae_generated: f64,
    /// Active Source P2P tunnels keyed by frequency.
    pub p2p_tunnels: BTreeMap<u16, SourceP2PTunnel>,
}

impl WorldState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn jar_count(&self) -> usize {
        self.jars.len()
    }

    pub fn network_capacity(&self) -> i64 {
        (self.jars.len() as i64) * STANDALONE_SOURCE_PER_JAR
    }

    pub fn place_jar(&mut self, dimension: impl Into<String>, pos: [i32; 3], facing: Facing) {
        let fill = jar_clamped_fill(self.network_source);
        self.jars.insert(
            (dimension.into(), pos),
            JarNode {
                facing,
                visual_fill: fill,
            },
        );
    }

    pub fn remove_jar(&mut self, dimension: &str, pos: [i32; 3]) -> Option<JarNode> {
        let removed = self.jars.remove(&(dimension.to_owned(), pos));
        let cap = self.network_capacity();
        if self.network_source > cap {
            self.network_source = cap;
        }
        removed
    }

    pub fn place_converter(&mut self, dimension: impl Into<String>, pos: [i32; 3]) {
        self.converters.entry((dimension.into(), pos)).or_insert(0.0);
    }

    pub fn remove_converter(&mut self, dimension: &str, pos: [i32; 3]) -> Option<f64> {
        self.converters.remove(&(dimension.to_owned(), pos))
    }

    pub fn insert_network_source(&mut self, amount: i64) -> i64 {
        if amount <= 0 {
            return 0;
        }
        let room = (self.network_capacity() - self.network_source).max(0);
        let accepted = amount.min(room).min(MAX_TRANSFER);
        self.network_source += accepted;
        self.sync_jar_fills();
        accepted
    }

    pub fn extract_network_source(&mut self, amount: i64) -> i64 {
        if amount <= 0 || self.network_source <= 0 {
            return 0;
        }
        let extracted = amount.min(self.network_source).min(MAX_TRANSFER);
        self.network_source -= extracted;
        self.sync_jar_fills();
        extracted
    }

    /// Recompute clamped visual fill on all jars; returns the number of jars whose fill changed.
    pub fn sync_jar_fills(&mut self) -> usize {
        let fill = jar_clamped_fill(self.network_source);
        let mut changed = 0;
        for jar in self.jars.values_mut() {
            if jar.visual_fill != fill {
                jar.visual_fill = fill;
                changed += 1;
            }
        }
        changed
    }

    /// Convert `source` units to AE energy through the converter at `(dimension, pos)`.
    pub fn convert_at(&mut self, dimension: &str, pos: [i32; 3], source: i32) -> f64 {
        let ae = converter::source_to_ae(source, self.config.ae_per_source);
        if ae > 0.0 {
            self.total_ae_generated += ae;
            let entry = self
                .converters
                .entry((dimension.to_owned(), pos))
                .or_insert(0.0);
            *entry += ae;
        }
        ae
    }

    pub fn tunnel_mut(&mut self, frequency: u16) -> &mut SourceP2PTunnel {
        let cap = self.config.output_p2p_buffer;
        let t = self
            .p2p_tunnels
            .entry(frequency)
            .or_insert_with(|| SourceP2PTunnel::new(frequency, cap));
        t.max_buffer = cap;
        t.buffer = t.buffer.min(cap);
        t
    }
}

/// Format source amounts cleanly with thousands separators (`100,000`).
pub fn format_source(amount: i64) -> String {
    let neg = amount < 0;
    let digits = amount.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + usize::from(neg));
    if neg {
        out.push('-');
    }
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Parse `/arseng ...` command arguments and compute the response line.
#[derive(Debug, Clone, PartialEq)]
pub enum ArsengCommand {
    Status,
    CellInfo,
    CellFill(i64),
    CellDrain(i64),
    CellVoid(bool),
    Convert(i32),
    P2pSource(Option<u16>),
    P2pSpell { accel: i32, decel: i32 },
    ConfigGetAe,
    ConfigSetAe(f64),
    ConfigGetBuffer,
    ConfigSetBuffer(i32),
}

/// Parse a command string starting with `arseng` (with or without leading `/`).
pub fn parse_command(raw: &str) -> Result<ArsengCommand, &'static str> {
    let trimmed = raw.trim().strip_prefix('/').unwrap_or(raw.trim());
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.first().copied() != Some("arseng") {
        return Err("not an arseng command");
    }
    match parts.get(1).copied() {
        None | Some("status") => Ok(ArsengCommand::Status),
        Some("cell") => match parts.get(2).copied() {
            None | Some("info") => Ok(ArsengCommand::CellInfo),
            Some("fill") => parts
                .get(3)
                .ok_or("usage: /arseng cell fill <amount>")
                .and_then(|s| s.parse::<i64>().map_err(|_| "amount must be an integer"))
                .map(ArsengCommand::CellFill),
            Some("drain") => parts
                .get(3)
                .ok_or("usage: /arseng cell drain <amount>")
                .and_then(|s| s.parse::<i64>().map_err(|_| "amount must be an integer"))
                .map(ArsengCommand::CellDrain),
            Some("void") => match parts.get(3).copied() {
                Some("on") | Some("true") => Ok(ArsengCommand::CellVoid(true)),
                Some("off") | Some("false") => Ok(ArsengCommand::CellVoid(false)),
                _ => Err("usage: /arseng cell void <on|off>"),
            },
            _ => Err("usage: /arseng cell <info|fill|drain|void>"),
        },
        Some("convert") => parts
            .get(2)
            .ok_or("usage: /arseng convert <source_amount>")
            .and_then(|s| s.parse::<i32>().map_err(|_| "source_amount must be an integer"))
            .map(ArsengCommand::Convert),
        Some("p2p") => match parts.get(2).copied() {
            Some("source") => {
                let freq = match parts.get(3) {
                    Some(s) => Some(s.parse::<u16>().map_err(|_| "frequency must be 0..=65535")?),
                    None => None,
                };
                Ok(ArsengCommand::P2pSource(freq))
            }
            Some("spell") => {
                let accel = parts
                    .get(3)
                    .map(|s| s.parse::<i32>().map_err(|_| "accel must be an integer"))
                    .transpose()?
                    .unwrap_or(0);
                let decel = parts
                    .get(4)
                    .map(|s| s.parse::<i32>().map_err(|_| "decel must be an integer"))
                    .transpose()?
                    .unwrap_or(0);
                Ok(ArsengCommand::P2pSpell { accel, decel })
            }
            _ => Err("usage: /arseng p2p <source [freq]|spell [accel] [decel]>"),
        },
        Some("config") => match parts.get(2).copied() {
            Some("ae_per_source") => match parts.get(3) {
                None => Ok(ArsengCommand::ConfigGetAe),
                Some(s) => s
                    .parse::<f64>()
                    .map_err(|_| "ae_per_source must be a number")
                    .map(ArsengCommand::ConfigSetAe),
            },
            Some("output_p2p_buffer") => match parts.get(3) {
                None => Ok(ArsengCommand::ConfigGetBuffer),
                Some(s) => s
                    .parse::<i32>()
                    .map_err(|_| "output_p2p_buffer must be an integer")
                    .map(ArsengCommand::ConfigSetBuffer),
            },
            _ => Err("usage: /arseng config <ae_per_source|output_p2p_buffer> [value]"),
        },
        _ => Err("usage: /arseng <status|cell|convert|p2p|config>"),
    }
}
