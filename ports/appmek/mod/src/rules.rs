//! Pure domain rules for Applied Mekanistics (`appmek`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic`.
//! Every numeric constant and algorithm matches Applied Mekanistics 1.6.3
//! (`Applied-Mekanistics-1.6.3.jar`) and AE2 19.2.17's `StorageTier` / `PortableCellItem`.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "appmek";

/// AE2 key type ID registered by `MekanismKeyType`.
pub const KEY_TYPE_ID: &str = "appmek:chemical";

/// `MekanismKeyType.getAmountPerOperation()` (mB).
pub const AMOUNT_PER_OPERATION: u64 = 125;

/// `MekanismKeyType.getAmountPerByte()` (mB per AE2 storage byte).
pub const AMOUNT_PER_BYTE: u64 = 8_000;

/// `MekanismKeyType.getAmountPerUnit()` (mB per display unit `B`).
pub const AMOUNT_PER_UNIT: u64 = 1_000;

/// `MekanismKeyType.getUnitSymbol()`.
pub const UNIT_SYMBOL: &str = "B";

/// Tint passed to `ChemicalPortableCellItem` (`0x80CAFF`).
pub const PORTABLE_CELL_TINT: u32 = 8_440_575;

/// `ChemicalStorageCell` total chemical types (fixed across all tiers).
pub const STORAGE_CELL_TOTAL_TYPES: usize = 5;

/// `ChemicalPortableCellItem` total chemical types (fixed across all tiers).
pub const PORTABLE_CELL_TOTAL_TYPES: usize = 18;

/// `PortableCellItem.getChargeRate()` base AE/t charge rate.
pub const BASE_CHARGE_RATE: f64 = 80.0;

/// `PortableCellItem.getIdleDrain()` idle AE/t drain for all portable chemical cells.
pub const PORTABLE_IDLE_DRAIN: f64 = 0.5;

/// Default portable cell internal energy capacity (matches AE2 `PortableCellItem` base).
pub const PORTABLE_BASE_ENERGY: f64 = 20_000.0;

/// `appmek:chemical_cell_housing` item id.
pub const CHEMICAL_CELL_HOUSING: &str = "appmek:chemical_cell_housing";

/// `appmek:chemical_p2p_tunnel` item id.
pub const CHEMICAL_P2P_TUNNEL: &str = "appmek:chemical_p2p_tunnel";

/// Item tag `appmek:p2p_attunements/chemical_p2p_tunnel`.
pub const P2P_ATTUNEMENTS: [&str; 5] = [
    "mekanism:basic_chemical_tank",
    "mekanism:advanced_chemical_tank",
    "mekanism:elite_chemical_tank",
    "mekanism:ultimate_chemical_tank",
    "mekanism:creative_chemical_tank",
];

/// Every item declared by Applied Mekanistics (12 total).
pub const ALL_ITEMS: [&str; 12] = [
    CHEMICAL_CELL_HOUSING,
    "appmek:chemical_storage_cell_1k",
    "appmek:chemical_storage_cell_4k",
    "appmek:chemical_storage_cell_16k",
    "appmek:chemical_storage_cell_64k",
    "appmek:chemical_storage_cell_256k",
    "appmek:portable_chemical_cell_1k",
    "appmek:portable_chemical_cell_4k",
    "appmek:portable_chemical_cell_16k",
    "appmek:portable_chemical_cell_64k",
    "appmek:portable_chemical_cell_256k",
    CHEMICAL_P2P_TUNNEL,
];

/// Validate a Horizon/Minecraft lowercase identifier (`[a-z0-9_.:-]+`).
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// The five AE2 storage tiers used by Applied Mekanistics (`AMItems.Tier`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    /// 1k (1,024 bytes).
    T1k,
    /// 4k (4,096 bytes).
    T4k,
    /// 16k (16,384 bytes).
    T16k,
    /// 64k (65,536 bytes).
    T64k,
    /// 256k (262,144 bytes).
    T256k,
}

impl Tier {
    /// All tiers in ascending order.
    pub const ALL: [Tier; 5] = [Tier::T1k, Tier::T4k, Tier::T16k, Tier::T64k, Tier::T256k];

    /// Short label (`"1k"`, `"4k"`, `"16k"`, `"64k"`, `"256k"`).
    pub const fn label(self) -> &'static str {
        match self {
            Tier::T1k => "1k",
            Tier::T4k => "4k",
            Tier::T16k => "16k",
            Tier::T64k => "64k",
            Tier::T256k => "256k",
        }
    }

    /// Parse a tier label case-insensitively (`"1k"`..`"256k"`).
    pub fn parse(s: &str) -> Option<Tier> {
        match s.trim().to_ascii_lowercase().as_str() {
            "1k" => Some(Tier::T1k),
            "4k" => Some(Tier::T4k),
            "16k" => Some(Tier::T16k),
            "64k" => Some(Tier::T64k),
            "256k" => Some(Tier::T256k),
            _ => None,
        }
    }

    /// Raw AE2 `StorageTier.bytes()`.
    pub const fn raw_bytes(self) -> u64 {
        match self {
            Tier::T1k => 1_024,
            Tier::T4k => 4_096,
            Tier::T16k => 16_384,
            Tier::T64k => 65_536,
            Tier::T256k => 262_144,
        }
    }

    /// `BasicStorageCell` byte capacity (`(raw_bytes / 1024) * 1024 == raw_bytes`).
    pub const fn cell_bytes(self) -> u64 {
        (self.raw_bytes() / 1_024) * 1_024
    }

    /// `PortableCellItem.getBytes()` (`raw_bytes / 2`).
    pub const fn portable_bytes(self) -> u64 {
        self.raw_bytes() / 2
    }

    /// Bytes consumed per stored chemical type (`raw_bytes / 128`).
    pub const fn bytes_per_type(self) -> u64 {
        self.raw_bytes() / 128
    }

    /// `StorageTier.idleDrain()` (AE/t) for `ChemicalStorageCell`.
    pub const fn cell_idle_drain(self) -> f64 {
        match self {
            Tier::T1k => 0.5,
            Tier::T4k => 1.0,
            Tier::T16k => 1.5,
            Tier::T64k => 2.0,
            Tier::T256k => 2.5,
        }
    }

    /// Corresponding `appmek:chemical_storage_cell_<tier>` id.
    pub const fn storage_cell_id(self) -> &'static str {
        match self {
            Tier::T1k => "appmek:chemical_storage_cell_1k",
            Tier::T4k => "appmek:chemical_storage_cell_4k",
            Tier::T16k => "appmek:chemical_storage_cell_16k",
            Tier::T64k => "appmek:chemical_storage_cell_64k",
            Tier::T256k => "appmek:chemical_storage_cell_256k",
        }
    }

    /// Corresponding `appmek:portable_chemical_cell_<tier>` id.
    pub const fn portable_cell_id(self) -> &'static str {
        match self {
            Tier::T1k => "appmek:portable_chemical_cell_1k",
            Tier::T4k => "appmek:portable_chemical_cell_4k",
            Tier::T16k => "appmek:portable_chemical_cell_16k",
            Tier::T64k => "appmek:portable_chemical_cell_64k",
            Tier::T256k => "appmek:portable_chemical_cell_256k",
        }
    }

    /// Corresponding AE2 cell component id (`ae2:cell_component_<tier>`).
    pub const fn component_id(self) -> &'static str {
        match self {
            Tier::T1k => "ae2:cell_component_1k",
            Tier::T4k => "ae2:cell_component_4k",
            Tier::T16k => "ae2:cell_component_16k",
            Tier::T64k => "ae2:cell_component_64k",
            Tier::T256k => "ae2:cell_component_256k",
        }
    }
}

/// Identifies a chemical cell item's kind and tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellSpec {
    /// Storage tier.
    pub tier: Tier,
    /// `true` for portable chemical cells, `false` for ME drive storage cells.
    pub portable: bool,
}

impl CellSpec {
    /// Parse an item id into its `CellSpec`.
    pub fn from_item_id(item_id: &str) -> Option<Self> {
        for tier in Tier::ALL {
            if item_id == tier.storage_cell_id() {
                return Some(Self { tier, portable: false });
            }
            if item_id == tier.portable_cell_id() {
                return Some(Self { tier, portable: true });
            }
        }
        None
    }

    /// The canonical item id for this spec.
    pub const fn item_id(self) -> &'static str {
        if self.portable {
            self.tier.portable_cell_id()
        } else {
            self.tier.storage_cell_id()
        }
    }

    /// Total byte capacity (`cell_bytes` or `portable_bytes`).
    pub const fn total_bytes(self) -> u64 {
        if self.portable {
            self.tier.portable_bytes()
        } else {
            self.tier.cell_bytes()
        }
    }

    /// Bytes reserved per distinct chemical type.
    pub const fn bytes_per_type(self) -> u64 {
        self.tier.bytes_per_type()
    }

    /// Maximum distinct chemical types (`5` for drive cells, `18` for portable cells).
    pub const fn total_types(self) -> usize {
        if self.portable {
            PORTABLE_CELL_TOTAL_TYPES
        } else {
            STORAGE_CELL_TOTAL_TYPES
        }
    }

    /// Idle AE/t power drain.
    pub const fn idle_drain(self) -> f64 {
        if self.portable {
            PORTABLE_IDLE_DRAIN
        } else {
            self.tier.cell_idle_drain()
        }
    }

    /// Exact disassembly output items when this cell is empty (`ae2:storage_cell_disassembly`).
    pub fn disassembly_items(self) -> Vec<&'static str> {
        if self.portable {
            vec![
                "ae2:chest",
                "ae2:energy_cell",
                CHEMICAL_CELL_HOUSING,
                self.tier.component_id(),
            ]
        } else {
            vec![CHEMICAL_CELL_HOUSING, self.tier.component_id()]
        }
    }

    /// AE2 upgrade cards registered by `AppliedMekanistics.initializeUpgrades()`.
    pub fn supported_upgrades(self) -> &'static [(UpgradeCard, u32)] {
        if self.portable {
            &PORTABLE_CELL_UPGRADES
        } else {
            &STORAGE_CELL_UPGRADES
        }
    }

    /// Maximum total mB storable per distinct chemical type when an Equal Distribution Card
    /// is installed (`floor((total_bytes - total_types * bytes_per_type) * AMOUNT_PER_BYTE / total_types)`).
    pub fn equal_distribution_per_type_limit(self) -> u64 {
        let reserved = (self.total_types() as u64).saturating_mul(self.bytes_per_type());
        let data_bytes = self.total_bytes().saturating_sub(reserved);
        data_bytes.saturating_mul(AMOUNT_PER_BYTE) / (self.total_types() as u64)
    }
}

/// AE2 upgrade cards accepted by Applied Mekanistics cells (`AppliedMekanistics.initializeUpgrades`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeCard {
    /// `ae2:inverter_card` — inverts cell partition filter mode.
    Inverter,
    /// `ae2:equal_distribution_card` — limits each chemical type to an equal share of bytes.
    EqualDistribution,
    /// `ae2:void_card` — voids excess non-radioactive chemicals when cell is full.
    Void,
    /// `ae2:energy_card` — increases portable cell charge rate by +80 AE/t per card (max 2).
    Energy,
}

impl UpgradeCard {
    /// Human-readable upgrade label.
    pub const fn label(self) -> &'static str {
        match self {
            UpgradeCard::Inverter => "Inverter",
            UpgradeCard::EqualDistribution => "Equal Distribution",
            UpgradeCard::Void => "Void",
            UpgradeCard::Energy => "Energy",
        }
    }

    /// Registry id in AE2 (`ae2:*_card`).
    pub const fn item_id(self) -> &'static str {
        match self {
            UpgradeCard::Inverter => "ae2:inverter_card",
            UpgradeCard::EqualDistribution => "ae2:equal_distribution_card",
            UpgradeCard::Void => "ae2:void_card",
            UpgradeCard::Energy => "ae2:energy_card",
        }
    }
}

/// Upgrades registered for `ChemicalStorageCell` (1k–256k).
pub const STORAGE_CELL_UPGRADES: [(UpgradeCard, u32); 3] = [
    (UpgradeCard::Inverter, 1),
    (UpgradeCard::EqualDistribution, 1),
    (UpgradeCard::Void, 1),
];

/// Upgrades registered for `ChemicalPortableCellItem` (1k–256k).
pub const PORTABLE_CELL_UPGRADES: [(UpgradeCard, u32); 2] = [
    (UpgradeCard::Inverter, 1),
    (UpgradeCard::Energy, 2),
];

/// Visual fullness state mirroring AE2's `CellState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellStatus {
    /// Cell contains no chemicals.
    Empty,
    /// Cell has chemicals, with both type and byte capacity remaining.
    NotEmpty,
    /// Cell reached its maximum number of distinct types, but still has byte headroom.
    TypesFull,
    /// Cell reached byte capacity.
    Full,
}

impl CellStatus {
    /// AE2-style RGB status color (`0xRRGGBB`).
    pub const fn color_rgb(self) -> u32 {
        match self {
            CellStatus::Empty => 0x00AA00,
            CellStatus::NotEmpty => 0x00AAFF,
            CellStatus::TypesFull => 0xFFAA00,
            CellStatus::Full => 0xFF3333,
        }
    }
}

/// Known Mekanism radioactive chemical identifiers rejected by `ChemicalAttributeValidator.DEFAULT`.
const KNOWN_RADIOACTIVE_CHEMICALS: [&str; 6] = [
    "mekanism:polonium",
    "mekanism:plutonium",
    "mekanism:nuclear_waste",
    "mekanism:spent_nuclear_waste",
    "mekanism:uranium_hexafluoride",
    "mekanism:hydrofluoric_acid",
];

/// Mirrors `ChemicalAttributeValidator.DEFAULT.process(stack)`:
/// returns `true` if a chemical is allowed into ME cells, condensers, and overflow voiding.
/// Radioactive chemicals are blacklisted (matching `ChemicalStorageCell.isBlackListed`,
/// `CondenserMEStorageMixin`, and `MEInventoryHandlerMixin`).
pub fn is_chemical_allowed(chemical_id: &str, radioactive_flag: bool) -> bool {
    if radioactive_flag {
        return false;
    }
    let normalized = normalize_chemical_id(chemical_id);
    !KNOWN_RADIOACTIVE_CHEMICALS.contains(&normalized.as_str())
}

/// Returns `true` if `chemical_id` is blacklisted from ME storage cells / condensers / voiding.
pub fn is_chemical_blacklisted(chemical_id: &str, radioactive_flag: bool) -> bool {
    !is_chemical_allowed(chemical_id, radioactive_flag)
}

/// Whether `CondenserMEStorageMixin` accepts a chemical into an ME Matter Condenser.
pub fn condenser_accepts(chemical_id: &str, radioactive_flag: bool) -> bool {
    is_chemical_allowed(chemical_id, radioactive_flag)
}

/// Whether `MEInventoryHandlerMixin` permits voiding overflow of a chemical.
pub fn can_void_overflow(requested_void: bool, chemical_id: &str, radioactive_flag: bool) -> bool {
    if is_chemical_blacklisted(chemical_id, radioactive_flag) {
        return false;
    }
    requested_void
}

/// Reason an insertion inserted fewer mB than requested.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertResult {
    /// Amount actually inserted (mB).
    Inserted(u64),
    /// Rejected because the chemical fails `ChemicalAttributeValidator.DEFAULT`.
    Blacklisted,
    /// Rejected because `chemical_id` is invalid.
    InvalidId,
}

/// Error returned when upgrading a chemical cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeError {
    /// Target tier must be strictly higher than current tier (matches `ae2:storage_cell_upgrade`).
    NotAnUpgrade,
}

/// Error returned when disassembling a chemical cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisassembleError {
    /// Cells containing chemicals cannot be disassembled.
    NotEmpty,
}

/// Pure-Rust state of a chemical storage cell or portable chemical cell.
/// Uses `BTreeMap` for strictly deterministic ordering and encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChemicalCellState {
    /// Cell specification (tier + portable flag).
    pub spec: CellSpec,
    /// Stored chemical amounts in mB, keyed by chemical id.
    entries: BTreeMap<String, u64>,
}

impl ChemicalCellState {
    /// Create a new empty chemical cell.
    pub fn new(spec: CellSpec) -> Self {
        Self {
            spec,
            entries: BTreeMap::new(),
        }
    }

    /// Number of distinct chemical types currently stored.
    pub fn used_types(&self) -> usize {
        self.entries.len()
    }

    /// Total mB stored across all chemicals.
    pub fn total_amount(&self) -> u64 {
        self.entries.values().copied().fold(0u64, u64::saturating_add)
    }

    /// Bytes consumed by stored chemicals (exact AE2 `BasicCellInventory` formula):
    /// `used_types * bytes_per_type + ceil(total_amount / AMOUNT_PER_BYTE)`.
    pub fn used_bytes(&self) -> u64 {
        let type_bytes = (self.used_types() as u64).saturating_mul(self.spec.bytes_per_type());
        let data_bytes = self.total_amount().div_ceil(AMOUNT_PER_BYTE);
        type_bytes.saturating_add(data_bytes)
    }

    /// Bytes remaining before the cell reaches capacity.
    pub fn remaining_bytes(&self) -> u64 {
        self.spec.total_bytes().saturating_sub(self.used_bytes())
    }

    /// Returns `true` if no chemicals are stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Remaining mB that can be inserted for `chemical_id` right now.
    pub fn available_space_for(&self, chemical_id: &str) -> u64 {
        let normalized = normalize_chemical_id(chemical_id);
        let has_key = self.entries.contains_key(&normalized);
        let free_amount = if has_key {
            let max_total_bytes = self
                .spec
                .total_bytes()
                .saturating_sub((self.used_types() as u64).saturating_mul(self.spec.bytes_per_type()));
            let max_amount = max_total_bytes.saturating_mul(AMOUNT_PER_BYTE);
            max_amount.saturating_sub(self.total_amount())
        } else {
            if self.used_types() >= self.spec.total_types() {
                return 0;
            }
            let next_type_bytes =
                ((self.used_types() + 1) as u64).saturating_mul(self.spec.bytes_per_type());
            if next_type_bytes >= self.spec.total_bytes() {
                return 0;
            }
            let max_total_bytes = self.spec.total_bytes() - next_type_bytes;
            let max_amount = max_total_bytes.saturating_mul(AMOUNT_PER_BYTE);
            max_amount.saturating_sub(self.total_amount())
        };
        free_amount
    }

    /// Insert `amount` mB of `chemical_id`. Returns `InsertResult::Inserted(actual_mb)`.
    pub fn insert(
        &mut self,
        chemical_id: &str,
        amount: u64,
        radioactive_flag: bool,
        simulate: bool,
    ) -> InsertResult {
        let normalized = normalize_chemical_id(chemical_id);
        if !is_valid_id(&normalized) {
            return InsertResult::InvalidId;
        }
        if is_chemical_blacklisted(&normalized, radioactive_flag) {
            return InsertResult::Blacklisted;
        }
        if amount == 0 {
            return InsertResult::Inserted(0);
        }
        let room = self.available_space_for(&normalized);
        let accepted = amount.min(room);
        if !simulate && accepted > 0 {
            *self.entries.entry(normalized).or_insert(0) += accepted;
        }
        InsertResult::Inserted(accepted)
    }

    /// Extract up to `amount` mB of `chemical_id`. Returns amount actually extracted.
    pub fn extract(&mut self, chemical_id: &str, amount: u64, simulate: bool) -> u64 {
        let normalized = normalize_chemical_id(chemical_id);
        let Some(&stored) = self.entries.get(&normalized) else {
            return 0;
        };
        let taken = amount.min(stored);
        if !simulate && taken > 0 {
            let left = stored - taken;
            if left == 0 {
                self.entries.remove(&normalized);
            } else {
                self.entries.insert(normalized, left);
            }
        }
        taken
    }

    /// Amount of a specific chemical stored (mB).
    pub fn amount_of(&self, chemical_id: &str) -> u64 {
        let normalized = normalize_chemical_id(chemical_id);
        self.entries.get(&normalized).copied().unwrap_or(0)
    }

    /// Sorted snapshot of all stored chemicals.
    pub fn entries(&self) -> Vec<(&str, u64)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), *v)).collect()
    }

    /// Current fullness status.
    pub fn status(&self) -> CellStatus {
        if self.is_empty() {
            CellStatus::Empty
        } else if self.used_bytes() >= self.spec.total_bytes() {
            CellStatus::Full
        } else if self.used_types() >= self.spec.total_types() {
            CellStatus::TypesFull
        } else {
            CellStatus::NotEmpty
        }
    }

    /// Item durability-style bar `(width 0..=13, color rgb)` when non-empty.
    pub fn item_bar(&self) -> Option<(i32, u32)> {
        if self.is_empty() {
            return None;
        }
        let total = self.spec.total_bytes().max(1);
        let used = self.used_bytes().min(total);
        let width = ((used * 13) / total).clamp(1, 13) as i32;
        Some((width, self.status().color_rgb()))
    }

    /// Upgrade this cell to `target` tier, preserving all stored chemicals.
    /// Returns the old AE2 cell component refunded by the upgrade recipe.
    pub fn upgrade_to(&mut self, target: Tier) -> Result<&'static str, UpgradeError> {
        if target <= self.spec.tier {
            return Err(UpgradeError::NotAnUpgrade);
        }
        let refunded = self.spec.tier.component_id();
        self.spec.tier = target;
        Ok(refunded)
    }

    /// Disassemble this cell into its component items (fails if non-empty).
    pub fn disassemble(&self) -> Result<Vec<&'static str>, DisassembleError> {
        if !self.is_empty() {
            return Err(DisassembleError::NotEmpty);
        }
        Ok(self.spec.disassembly_items())
    }

    /// Deterministic serialization for storing inside `minecraft:custom_data`.
    /// Format: `"chem_id=amount;chem_id2=amount2"` (empty string when empty).
    pub fn encode(&self) -> String {
        self.entries
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(";")
    }

    /// Decode entries from `encode()` format, skipping invalid/zero entries.
    pub fn decode(spec: CellSpec, raw: &str) -> Self {
        let mut cell = Self::new(spec);
        for part in raw.split(';') {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=')
                && let Ok(amount) = v.trim().parse::<u64>()
                && amount > 0
                && is_valid_id(k.trim())
            {
                cell.entries.insert(k.trim().to_string(), amount);
            }
        }
        cell
    }
}

/// Ensure chemical IDs without a namespace default to `mekanism:`.
pub fn normalize_chemical_id(chemical_id: &str) -> String {
    let trimmed = chemical_id.trim().to_ascii_lowercase();
    if trimmed.contains(':') {
        trimmed
    } else {
        format!("mekanism:{trimmed}")
    }
}

/// Format a chemical amount in mB as `B` (>= 1000 mB) or `mB` (< 1000 mB).
pub fn format_amount(mb: u64) -> String {
    if mb >= AMOUNT_PER_UNIT && mb % AMOUNT_PER_UNIT == 0 {
        format!("{} {}", mb / AMOUNT_PER_UNIT, UNIT_SYMBOL)
    } else if mb >= AMOUNT_PER_UNIT {
        let whole = mb / AMOUNT_PER_UNIT;
        let frac = mb % AMOUNT_PER_UNIT;
        let trimmed = format!("{frac:03}").trim_end_matches('0').to_string();
        format!("{whole}.{trimmed} {UNIT_SYMBOL}")
    } else {
        format!("{mb} mB")
    }
}

/// Compute `PortableCellItem.getChargeRate()` given installed AE2 energy cards.
pub fn portable_charge_rate(energy_cards: u32) -> f64 {
    BASE_CHARGE_RATE + BASE_CHARGE_RATE * f64::from(energy_cards)
}

/// Returns `true` if `item_id` is in `appmek:p2p_attunements/chemical_p2p_tunnel`.
pub fn is_p2p_attunement_item(item_id: &str) -> bool {
    P2P_ATTUNEMENTS.contains(&item_id)
}

/// Result of simulating `ChemicalP2PTunnelPart.InputChemicalHandler.insertChemical`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct P2PTransferResult {
    /// Amount inserted into each output handler in order.
    pub delivered: Vec<u64>,
    /// Total amount inserted across all outputs.
    pub total_inserted: u64,
    /// Unaccepted remainder returned to caller.
    pub remainder: u64,
}

/// Exact distribution algorithm from `ChemicalP2PTunnelPart.InputChemicalHandler.insertChemical`:
/// - If `output_capacities` is empty or `amount == 0`: inserts 0, returns full `amount`.
/// - `each = amount / n`
/// - `overflow = if each == 0 { amount } else { amount % each }`
/// - For each output: `attempt = each + overflow`, `rem = attempt.saturating_sub(cap)`,
///   `overflow = rem`, `inserted += attempt - rem`.
pub fn distribute_p2p_chemical(amount: u64, output_capacities: &[u64]) -> P2PTransferResult {
    let n = output_capacities.len() as u64;
    if n == 0 || amount == 0 {
        return P2PTransferResult {
            delivered: vec![0; output_capacities.len()],
            total_inserted: 0,
            remainder: amount,
        };
    }
    let each = amount / n;
    let mut overflow = if each == 0 { amount } else { amount % each };
    let mut total_inserted = 0u64;
    let mut delivered = Vec::with_capacity(output_capacities.len());

    for &cap in output_capacities {
        let attempt = each.saturating_add(overflow);
        let accepted = attempt.min(cap);
        let rem = attempt - accepted;
        overflow = rem;
        total_inserted = total_inserted.saturating_add(accepted);
        delivered.push(accepted);
    }

    P2PTransferResult {
        delivered,
        total_inserted,
        remainder: amount.saturating_sub(total_inserted),
    }
}

/// Security mode mirroring Mekanism's QIO frequency visibility used by `QioStorageAdapter`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QioAccess {
    /// Accessible by any adjacent ME network.
    Public,
    /// Accessible only when the ME grid node owner matches `owner_uuid`.
    Private { owner_uuid: u128 },
}

/// Pure-Rust model of `QioStorageAdapter` (bridges Mekanism QIO dashboard to AE2 MEStorage).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QioAdapterState {
    /// Frequency display name.
    pub frequency_name: String,
    /// Visibility/security rule.
    pub access: QioAccess,
    /// Maximum total item count stored by the frequency.
    pub max_items: u64,
    /// Stored item stacks keyed by item id.
    items: BTreeMap<String, u64>,
}

impl QioAdapterState {
    /// Create a new QIO adapter state.
    pub fn new(frequency_name: impl Into<String>, access: QioAccess, max_items: u64) -> Self {
        Self {
            frequency_name: frequency_name.into(),
            access,
            max_items,
            items: BTreeMap::new(),
        }
    }

    /// Check whether an ME grid node owned by `requester` may access this QIO frequency.
    pub fn can_access(&self, requester: Option<u128>) -> bool {
        match self.access {
            QioAccess::Public => true,
            QioAccess::Private { owner_uuid } => requester == Some(owner_uuid),
        }
    }

    /// Total stored item count.
    pub fn total_items(&self) -> u64 {
        self.items.values().copied().fold(0u64, u64::saturating_add)
    }

    /// Insert items via the adapter, returning the amount actually stored.
    pub fn insert(&mut self, requester: Option<u128>, item_id: &str, count: u64) -> u64 {
        if !self.can_access(requester) || count == 0 || !is_valid_id(item_id) {
            return 0;
        }
        let room = self.max_items.saturating_sub(self.total_items());
        let accepted = count.min(room);
        if accepted > 0 {
            *self.items.entry(item_id.to_string()).or_insert(0) += accepted;
        }
        accepted
    }

    /// Extract items via the adapter, returning the amount actually extracted.
    pub fn extract(&mut self, requester: Option<u128>, item_id: &str, count: u64) -> u64 {
        if !self.can_access(requester) || count == 0 {
            return 0;
        }
        let Some(&have) = self.items.get(item_id) else {
            return 0;
        };
        let taken = count.min(have);
        let left = have - taken;
        if left == 0 {
            self.items.remove(item_id);
        } else {
            self.items.insert(item_id.to_string(), left);
        }
        taken
    }
}

/// Format the upstream `text.appmek.qio_frequency` label (`"QIO Frequency (%s)"`).
pub fn format_qio_frequency(frequency_name: &str) -> String {
    format!("QIO Frequency ({frequency_name})")
}

/// Parse a comma-separated list of non-negative integer capacities for `/appmek p2p`.
pub fn parse_capacities(raw: &str) -> Option<Vec<u64>> {
    let mut caps = Vec::new();
    for part in raw.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            return None;
        }
        caps.push(trimmed.parse::<u64>().ok()?);
    }
    if caps.is_empty() { None } else { Some(caps) }
}
