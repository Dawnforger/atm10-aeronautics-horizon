//! Pure domain rules for AE2 Import Export Card (zero Horizon types; unit-tested in `tests/logic`).
//!
//! All constants and rules mirror `com.ultramega.ae2importexportcard` 1.21.1-1.9.1 (MIT).

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ae2importexportcard";

/// Upstream required mod ID used to gate cross-mod recipes at runtime.
pub const AE2_MOD_ID: &str = "ae2";

/// Item registry IDs (all stack size 1).
pub const IMPORT_CARD_ID: &str = "ae2importexportcard:import_card";
pub const EXPORT_CARD_ID: &str = "ae2importexportcard:export_card";
pub const BLOCK_PICKER_CARD_ID: &str = "ae2importexportcard:block_picker_card";

/// All item IDs added by this mod.
pub const ALL_CARD_IDS: [&str; 3] = [IMPORT_CARD_ID, EXPORT_CARD_ID, BLOCK_PICKER_CARD_ID];

/// Data component IDs matching `ModDataComponents`.
pub const COMP_FILTER_CONFIG: &str = "ae2importexportcard:filter_config";
pub const COMP_SELECTED_INVENTORY_SLOTS: &str = "ae2importexportcard:selected_inventory_slots";
pub const COMP_SELECTED_CURIO_SLOTS: &str = "ae2importexportcard:selected_curio_slots";
pub const COMP_BLOCK_PICKER_AMOUNT: &str = "ae2importexportcard:block_picker_amount";

/// `UpgradeHost` constants.
pub const SELECTED_INVENTORY_SLOT_COUNT: usize = 40;
pub const PLAYER_MAIN_SLOT_COUNT: usize = 36;
pub const PLAYER_HOTBAR_SLOT_COUNT: usize = 9;
pub const BASE_FILTER_SLOT_COUNT: usize = 18;
pub const FILTER_SLOTS_PER_CAPACITY_CARD: usize = 9;
pub const MAX_CAPACITY_CARD_COUNT: usize = 3;
pub const MAX_FILTER_SLOT_COUNT: usize = BASE_FILTER_SLOT_COUNT + FILTER_SLOTS_PER_CAPACITY_CARD * MAX_CAPACITY_CARD_COUNT;
pub const IMPORT_UPGRADE_SLOT_COUNT: usize = 4;
pub const EXPORT_UPGRADE_SLOT_COUNT: usize = 5;

/// `BlockPickerCardConfig` and `BlockPickerAmountScreen` constants.
pub const BLOCK_PICKER_DEFAULT_AMOUNT: i32 = 1;
pub const BLOCK_PICKER_MAX_AMOUNT: i32 = 64;
pub const BLOCK_PICKER_AMOUNT_STEPS: [i32; 3] = [1, 16, 32];

/// `selected_curio_slots` value range from `ModDataComponents`.
pub const CURIO_FILTER_MIN: i32 = 1;
pub const CURIO_FILTER_MAX: i32 = 45;

/// `WirelessTerminalItemMixin` transfer constants.
pub const MAX_ITEM_EXPORT_STACK: u32 = 64;
pub const FLUID_BASE_EXPORT_MB: u64 = 1_000;
pub const FLUID_MAX_EXPORT_MB: u64 = 64_000;

/// Interval (in server ticks) between automatic card transfer sweeps.
pub const AUTO_TICK_INTERVAL: u64 = 20;

/// Validate a Horizon/Minecraft lowercase identifier or namespaced id.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/'))
}

/// Validate a strict `namespace:path` resource identifier (`ServerConfig.isIdentifier`).
pub fn is_namespaced_id(id: &str) -> bool {
    let Some((ns, path)) = id.split_once(':') else {
        return false;
    };
    !ns.is_empty()
        && !path.is_empty()
        && !path.contains(':')
        && ns.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.'))
        && path
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b'/'))
}

/// Clamp a block picker amount to `1..=64`.
pub fn clamp_block_picker_amount(amount: i32) -> i32 {
    amount.clamp(BLOCK_PICKER_DEFAULT_AMOUNT, BLOCK_PICKER_MAX_AMOUNT)
}

/// Apply one button delta from `BlockPickerAmountScreen` (`±1`, `±16`, `±32`).
pub fn step_block_picker_amount(current: i32, delta: i32) -> i32 {
    clamp_block_picker_amount(current.saturating_add(delta))
}

/// Clamp an export slot target count to `0..=64` (`0` means disabled/cleared).
pub fn clamp_export_slot_count(count: i32) -> i32 {
    count.clamp(0, BLOCK_PICKER_MAX_AMOUNT)
}

/// Map an upstream `UpgradeHost` selected inventory index (`0..40`) to a legacy MC 1.21.1 player inventory slot.
///
/// Upstream indices `0..9` are hotbar, `9..36` are main inventory, and `36..40` are armor
/// (`feet=100`, `legs=101`, `chest=102`, `head=103` in MC 1.21.1; Horizon 26.4.1 `inventory_slots`
/// uses `36..=39` directly).
pub fn card_slot_to_inventory_slot(card_slot: usize) -> Option<i32> {
    if card_slot < PLAYER_MAIN_SLOT_COUNT {
        Some(card_slot as i32)
    } else if card_slot < SELECTED_INVENTORY_SLOT_COUNT {
        Some(100 + (card_slot - PLAYER_MAIN_SLOT_COUNT) as i32)
    } else {
        None
    }
}

/// Map a card item ID to its [`CardKind`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CardKind {
    Import,
    Export,
    BlockPicker,
}

impl CardKind {
    pub fn from_item_id(id: &str) -> Option<Self> {
        match id {
            IMPORT_CARD_ID => Some(Self::Import),
            EXPORT_CARD_ID => Some(Self::Export),
            BLOCK_PICKER_CARD_ID => Some(Self::BlockPicker),
            _ => None,
        }
    }

    pub fn item_id(self) -> &'static str {
        match self {
            Self::Import => IMPORT_CARD_ID,
            Self::Export => EXPORT_CARD_ID,
            Self::BlockPicker => BLOCK_PICKER_CARD_ID,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Import => "Import Card",
            Self::Export => "Export Card",
            Self::BlockPicker => "Block Picker Card",
        }
    }
}

/// Mirrors `com.ultramega.ae2importexportcard.util.UpgradeType`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpgradeType {
    Import = 0,
    Export = 1,
}

impl UpgradeType {
    pub fn id(self) -> i32 {
        self as i32
    }

    pub fn from_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::Import),
            1 => Some(Self::Export),
            _ => None,
        }
    }

    pub fn upgrade_slot_count(self) -> usize {
        match self {
            Self::Import => IMPORT_UPGRADE_SLOT_COUNT,
            Self::Export => EXPORT_UPGRADE_SLOT_COUNT,
        }
    }
}

/// Mirrors AE2's `FuzzyMode` used in `AEKeyFilterUtil.passesFilter`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FuzzyMode {
    #[default]
    IgnoreAll,
    Percent99,
    Percent75,
    Percent50,
    Percent25,
}

impl FuzzyMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::IgnoreAll => "ignore_all",
            Self::Percent99 => "percent_99",
            Self::Percent75 => "percent_75",
            Self::Percent50 => "percent_50",
            Self::Percent25 => "percent_25",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "ignore_all" | "all" => Some(Self::IgnoreAll),
            "percent_99" | "99" => Some(Self::Percent99),
            "percent_75" | "75" => Some(Self::Percent75),
            "percent_50" | "50" => Some(Self::Percent50),
            "percent_25" | "25" => Some(Self::Percent25),
            _ => None,
        }
    }
}

/// AE2 upgrade cards supported by Import/Export Cards.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpgradeKind {
    Capacity,
    Fuzzy,
    Inverter,
    Crafting,
    Speed,
}

impl UpgradeKind {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "capacity" | "capacity_card" => Some(Self::Capacity),
            "fuzzy" | "fuzzy_card" => Some(Self::Fuzzy),
            "inverter" | "inverter_card" => Some(Self::Inverter),
            "crafting" | "crafting_card" => Some(Self::Crafting),
            "speed" | "speed_card" => Some(Self::Speed),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Capacity => "capacity",
            Self::Fuzzy => "fuzzy",
            Self::Inverter => "inverter",
            Self::Crafting => "crafting",
            Self::Speed => "speed",
        }
    }

    /// Upstream `Upgrades.add(...)` max count per card type.
    pub fn max_for(self, card: UpgradeType) -> u8 {
        match (card, self) {
            (UpgradeType::Import, Self::Capacity) => 3,
            (UpgradeType::Import, Self::Fuzzy) => 1,
            (UpgradeType::Import, Self::Inverter) => 1,
            (UpgradeType::Import, Self::Crafting | Self::Speed) => 0,
            (UpgradeType::Export, Self::Capacity) => 3,
            (UpgradeType::Export, Self::Fuzzy) => 1,
            (UpgradeType::Export, Self::Crafting) => 1,
            (UpgradeType::Export, Self::Speed) => 1,
            (UpgradeType::Export, Self::Inverter) => 0,
        }
    }
}

/// Installed upgrades on an Import or Export card.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CardUpgrades {
    pub capacity: u8,
    pub fuzzy: bool,
    pub inverter: bool,
    pub crafting: bool,
    pub speed: bool,
}

impl CardUpgrades {
    /// Set an upgrade count, clamping to upstream compatibility rules.
    /// Returns `Err` if that upgrade is not allowed on `card`.
    pub fn set(&mut self, card: UpgradeType, kind: UpgradeKind, count: u8) -> Result<u8, String> {
        let max = kind.max_for(card);
        if max == 0 {
            return Err(format!(
                "{} card is not compatible with {} card",
                kind.as_str(),
                match card {
                    UpgradeType::Import => "import",
                    UpgradeType::Export => "export",
                }
            ));
        }
        let clamped = count.min(max);
        match kind {
            UpgradeKind::Capacity => self.capacity = clamped,
            UpgradeKind::Fuzzy => self.fuzzy = clamped > 0,
            UpgradeKind::Inverter => self.inverter = clamped > 0,
            UpgradeKind::Crafting => self.crafting = clamped > 0,
            UpgradeKind::Speed => self.speed = clamped > 0,
        }
        Ok(clamped)
    }

    /// Number of active filter slots (`18 + 9 * min(capacity, 3)`).
    pub fn active_filter_slots(self) -> usize {
        let caps = (self.capacity as usize).min(MAX_CAPACITY_CARD_COUNT);
        BASE_FILTER_SLOT_COUNT + caps * FILTER_SLOTS_PER_CAPACITY_CARD
    }

    /// Maximum items transferred per export action (`1` without speed card, up to `64` with speed card).
    pub fn item_export_rate(self) -> u32 {
        if self.speed { MAX_ITEM_EXPORT_STACK } else { 1 }
    }

    /// Maximum fluid transferred per export action (`1000 mB` without speed card, `64000 mB` with speed card).
    pub fn fluid_export_rate_mb(self) -> u64 {
        if self.speed { FLUID_MAX_EXPORT_MB } else { FLUID_BASE_EXPORT_MB }
    }

    /// Whether the inverter card flips whitelist to blacklist (Import Card only).
    pub fn is_blacklist(self) -> bool {
        self.inverter
    }

    /// Compact wire/NBT string representation.
    pub fn encode(self) -> String {
        format!(
            "c={};f={};i={};r={};s={}",
            self.capacity.min(MAX_CAPACITY_CARD_COUNT as u8),
            u8::from(self.fuzzy),
            u8::from(self.inverter),
            u8::from(self.crafting),
            u8::from(self.speed),
        )
    }

    /// Parse compact representation produced by [`Self::encode`].
    pub fn decode(raw: &str) -> Self {
        let mut out = Self::default();
        for part in raw.split(';') {
            let Some((k, v)) = part.split_once('=') else {
                continue;
            };
            match k {
                "c" => {
                    if let Ok(n) = v.parse::<u8>() {
                        out.capacity = n.min(MAX_CAPACITY_CARD_COUNT as u8);
                    }
                }
                "f" => out.fuzzy = v == "1" || v.eq_ignore_ascii_case("true"),
                "i" => out.inverter = v == "1" || v.eq_ignore_ascii_case("true"),
                "r" => out.crafting = v == "1" || v.eq_ignore_ascii_case("true"),
                "s" => out.speed = v == "1" || v.eq_ignore_ascii_case("true"),
                _ => {}
            }
        }
        out
    }
}

/// Key describing an item stack for filter matching (`AEKeyFilterUtil`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FilterKey {
    pub item_id: String,
    pub damage: i32,
    pub max_damage: i32,
    pub components_sig: String,
}

impl FilterKey {
    pub fn plain(item_id: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            damage: 0,
            max_damage: 0,
            components_sig: String::new(),
        }
    }

    /// Remaining durability ratio in `0.0..=1.0` (`1.0` when undamaged or undamageable).
    pub fn durability_ratio(&self) -> f64 {
        if self.max_damage <= 0 {
            return 1.0;
        }
        let rem = (self.max_damage - self.damage).clamp(0, self.max_damage);
        rem as f64 / self.max_damage as f64
    }

    /// Mirrors AE2's `AEKey.fuzzyEquals(other, mode)`.
    pub fn fuzzy_equals(&self, other: &Self, mode: FuzzyMode) -> bool {
        if self.item_id != other.item_id {
            return false;
        }
        match mode {
            FuzzyMode::IgnoreAll => true,
            FuzzyMode::Percent99 => self.is_above_threshold(0.99) == other.is_above_threshold(0.99),
            FuzzyMode::Percent75 => self.is_above_threshold(0.75) == other.is_above_threshold(0.75),
            FuzzyMode::Percent50 => self.is_above_threshold(0.50) == other.is_above_threshold(0.50),
            FuzzyMode::Percent25 => self.is_above_threshold(0.25) == other.is_above_threshold(0.25),
        }
    }

    fn is_above_threshold(&self, threshold: f64) -> bool {
        self.durability_ratio() >= threshold
    }
}

/// Mirrors `AEKeyFilterUtil.passesFilter(key, config, fuzzyMode, fuzzy, inverted)`.
///
/// Exact formula from upstream bytecode:
/// `let matched = filter.any(|f| if fuzzy { key.fuzzyEquals(f, fuzzy_mode) } else { key == f });`
/// `inverted != matched` (XOR).
pub fn passes_filter(
    candidate: &FilterKey,
    filters: &[FilterKey],
    fuzzy_mode: FuzzyMode,
    fuzzy: bool,
    inverted: bool,
) -> bool {
    let matched = filters.iter().any(|f| {
        if fuzzy {
            candidate.fuzzy_equals(f, fuzzy_mode)
        } else {
            candidate.item_id == f.item_id && candidate.damage == f.damage && candidate.components_sig == f.components_sig
        }
    });
    inverted != matched
}

/// Mirrors `com.ultramega.ae2importexportcard.config.ServerConfig`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ServerConfig {
    pub allow_energy_export: bool,
    pub blocked_items: Vec<String>,
    pub blocked_fluids: Vec<String>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            allow_energy_export: true,
            blocked_items: Vec::new(),
            blocked_fluids: Vec::new(),
        }
    }
}

impl ServerConfig {
    pub fn allows_export_item(&self, item_id: &str) -> bool {
        !self.blocked_items.iter().any(|b| b == item_id)
    }

    pub fn allows_export_fluid(&self, fluid_id: &str) -> bool {
        !self.blocked_fluids.iter().any(|b| b == fluid_id)
    }

    pub fn allows_export_energy(&self) -> bool {
        self.allow_energy_export
    }

    pub fn block_item(&mut self, item_id: &str) -> Result<bool, String> {
        if !is_namespaced_id(item_id) {
            return Err(format!("invalid namespaced id: {item_id}"));
        }
        if self.blocked_items.iter().any(|b| b == item_id) {
            return Ok(false);
        }
        self.blocked_items.push(item_id.to_string());
        self.blocked_items.sort();
        Ok(true)
    }

    pub fn unblock_item(&mut self, item_id: &str) -> bool {
        let before = self.blocked_items.len();
        self.blocked_items.retain(|b| b != item_id);
        self.blocked_items.len() != before
    }

    pub fn block_fluid(&mut self, fluid_id: &str) -> Result<bool, String> {
        if !is_namespaced_id(fluid_id) {
            return Err(format!("invalid namespaced id: {fluid_id}"));
        }
        if self.blocked_fluids.iter().any(|b| b == fluid_id) {
            return Ok(false);
        }
        self.blocked_fluids.push(fluid_id.to_string());
        self.blocked_fluids.sort();
        Ok(true)
    }

    pub fn unblock_fluid(&mut self, fluid_id: &str) -> bool {
        let before = self.blocked_fluids.len();
        self.blocked_fluids.retain(|b| b != fluid_id);
        self.blocked_fluids.len() != before
    }

    /// Render this config as TOML using the upstream `ServerConfig` key names.
    pub fn to_toml(&self) -> String {
        let fmt_list = |items: &[String]| -> String {
            let inner = items
                .iter()
                .map(|s| format!("\"{s}\""))
                .collect::<Vec<_>>()
                .join(", ");
            format!("[{inner}]")
        };
        format!(
            "# AE2 Import Export Card server config\n\
             # Allow (Applied Flux) energy exports, including terminal charging.\n\
             allowEnergyExport = {}\n\
             # Item registry IDs that cards may not export, regardless of components.\n\
             blockedItems = {}\n\
             # Fluid registry IDs that cards may not export, regardless of components.\n\
             blockedFluids = {}\n",
            self.allow_energy_export,
            fmt_list(&self.blocked_items),
            fmt_list(&self.blocked_fluids),
        )
    }

    /// Default TOML config text registered with Horizon `ConfigKind::Server`.
    pub fn default_toml() -> String {
        Self::default().to_toml()
    }

    /// Parse TOML config text matching upstream `ServerConfig` keys.
    /// Returns `(config, warning_count)` without failing on unknown comments or blank lines.
    pub fn parse_toml(raw: &str) -> (Self, usize) {
        let mut cfg = Self::default();
        let mut warnings = 0usize;
        let parse_string_array = |val: &str, warnings: &mut usize| -> Vec<String> {
            let trimmed = val.trim();
            if !(trimmed.starts_with('[') && trimmed.ends_with(']')) {
                *warnings += 1;
                return Vec::new();
            }
            let inner = &trimmed[1..trimmed.len() - 1];
            let mut out = Vec::new();
            for entry in inner.split(',') {
                let e = entry.trim();
                if e.is_empty() {
                    continue;
                }
                let unquoted = e
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .or_else(|| e.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')));
                match unquoted {
                    Some(id) if is_namespaced_id(id) => {
                        if !out.iter().any(|x| x == id) {
                            out.push(id.to_string());
                        }
                    }
                    _ => *warnings += 1,
                }
            }
            out.sort();
            out
        };

        for line in raw.lines() {
            let code = line.split('#').next().unwrap_or("").trim();
            if code.is_empty() || code.starts_with('[') {
                continue;
            }
            let Some((k, v)) = code.split_once('=') else {
                warnings += 1;
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            match key {
                "allowEnergyExport" => match val {
                    "true" => cfg.allow_energy_export = true,
                    "false" => cfg.allow_energy_export = false,
                    _ => warnings += 1,
                },
                "blockedItems" => {
                    cfg.blocked_items = parse_string_array(val, &mut warnings);
                }
                "blockedFluids" => {
                    cfg.blocked_fluids = parse_string_array(val, &mut warnings);
                }
                _ => warnings += 1,
            }
        }
        (cfg, warnings)
    }
}

/// Complete configuration persisted on an Import, Export, or Block Picker Card item stack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CardConfig {
    pub filters: Vec<String>,
    pub selected_inventory_slots: [i32; SELECTED_INVENTORY_SLOT_COUNT],
    pub selected_curio_slots: BTreeMap<String, i32>,
    pub fuzzy_mode: FuzzyMode,
    pub upgrades: CardUpgrades,
    pub block_picker_amount: i32,
}

impl Default for CardConfig {
    fn default() -> Self {
        Self {
            filters: Vec::new(),
            selected_inventory_slots: [0; SELECTED_INVENTORY_SLOT_COUNT],
            selected_curio_slots: BTreeMap::new(),
            fuzzy_mode: FuzzyMode::IgnoreAll,
            upgrades: CardUpgrades::default(),
            block_picker_amount: BLOCK_PICKER_DEFAULT_AMOUNT,
        }
    }
}

impl CardConfig {
    /// Add an item ID to the filter list if within active capacity slots and not already present.
    pub fn add_filter(&mut self, item_id: &str) -> Result<bool, String> {
        if !is_namespaced_id(item_id) {
            return Err(format!("invalid item id: {item_id}"));
        }
        if self.filters.iter().any(|f| f == item_id) {
            return Ok(false);
        }
        let max_slots = self.upgrades.active_filter_slots();
        if self.filters.len() >= max_slots {
            return Err(format!(
                "filter full ({max_slots} slots; add a capacity card for +9 slots each, up to {MAX_FILTER_SLOT_COUNT})"
            ));
        }
        self.filters.push(item_id.to_string());
        Ok(true)
    }

    pub fn remove_filter(&mut self, item_id: &str) -> bool {
        let before = self.filters.len();
        self.filters.retain(|f| f != item_id);
        self.filters.len() != before
    }

    pub fn clear_filters(&mut self) {
        self.filters.clear();
    }

    /// Only filters within the currently unlocked capacity slot count are active.
    pub fn active_filters(&self) -> &[String] {
        let limit = self.upgrades.active_filter_slots().min(self.filters.len());
        &self.filters[..limit]
    }

    /// Set import enabled state on slot `0..40` (`0` = off, `1` = on).
    pub fn set_import_slot(&mut self, slot: usize, enabled: bool) -> Result<(), String> {
        if slot >= SELECTED_INVENTORY_SLOT_COUNT {
            return Err(format!("slot {slot} out of range (0..{SELECTED_INVENTORY_SLOT_COUNT})"));
        }
        self.selected_inventory_slots[slot] = i32::from(enabled);
        Ok(())
    }

    /// Set export target stack count on slot `0..40` (`0` = off, `1..=64` = target count).
    pub fn set_export_slot(&mut self, slot: usize, count: i32) -> Result<i32, String> {
        if slot >= SELECTED_INVENTORY_SLOT_COUNT {
            return Err(format!("slot {slot} out of range (0..{SELECTED_INVENTORY_SLOT_COUNT})"));
        }
        let clamped = clamp_export_slot_count(count);
        self.selected_inventory_slots[slot] = clamped;
        Ok(clamped)
    }

    /// Set a curio slot filter (`1..=45`), or remove it when `filter <= 0`.
    pub fn set_curio_slot(&mut self, key: impl Into<String>, filter: i32) {
        let key = key.into();
        if filter <= 0 {
            self.selected_curio_slots.remove(&key);
        } else {
            self.selected_curio_slots
                .insert(key, filter.clamp(CURIO_FILTER_MIN, CURIO_FILTER_MAX));
        }
    }

    pub fn set_block_picker_amount(&mut self, amount: i32) -> i32 {
        let clamped = clamp_block_picker_amount(amount);
        self.block_picker_amount = clamped;
        clamped
    }

    /// Count of enabled slots (`> 0`).
    pub fn enabled_slot_count(&self) -> usize {
        self.selected_inventory_slots.iter().filter(|&&v| v > 0).count()
    }

    /// Mirrors `UpgradeHost.onUpgradesChanged`: drop curio slot references whose filter index
    /// exceeds the currently unlocked `active_filter_slots()`. Returns how many entries were pruned.
    pub fn prune_curio_slots_for_capacity(&mut self) -> usize {
        let limit = self.upgrades.active_filter_slots() as i32;
        let before = self.selected_curio_slots.len();
        self.selected_curio_slots.retain(|_, v| *v <= limit);
        before - self.selected_curio_slots.len()
    }

    /// Check whether `candidate` passes this card's active filters.
    pub fn matches_item(&self, candidate: &FilterKey) -> bool {
        let keys: Vec<FilterKey> = self.active_filters().iter().map(FilterKey::plain).collect();
        passes_filter(
            candidate,
            &keys,
            self.fuzzy_mode,
            self.upgrades.fuzzy,
            self.upgrades.is_blacklist(),
        )
    }

    /// Encode filter list into comma-separated string for `ae2importexportcard:filter_config`.
    pub fn encode_filters(&self) -> String {
        self.filters.join(",")
    }

    pub fn decode_filters(raw: &str) -> Vec<String> {
        raw.split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .take(MAX_FILTER_SLOT_COUNT)
            .map(ToString::to_string)
            .collect()
    }

    /// Encode `selected_curio_slots` deterministically as `key=val,key=val`.
    pub fn encode_curio_slots(&self) -> String {
        self.selected_curio_slots
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn decode_curio_slots(raw: &str) -> BTreeMap<String, i32> {
        let mut map = BTreeMap::new();
        for entry in raw.split(',') {
            let Some((k, v)) = entry.split_once('=') else {
                continue;
            };
            let k = k.trim();
            if k.is_empty() {
                continue;
            }
            if let Ok(n) = v.trim().parse::<i32>() {
                if n > 0 {
                    map.insert(k.to_string(), n.clamp(CURIO_FILTER_MIN, CURIO_FILTER_MAX));
                }
            }
        }
        map
    }

    /// Produce a concise single-line summary for player chat/command feedback.
    pub fn summarize(&self, kind: CardKind) -> String {
        match kind {
            CardKind::Import => {
                let mode = if self.upgrades.is_blacklist() { "Blacklist" } else { "Whitelist" };
                format!(
                    "Import Card | mode={mode} | slots={}/{} | filters={}/{} | fuzzy={}",
                    self.enabled_slot_count(),
                    SELECTED_INVENTORY_SLOT_COUNT,
                    self.active_filters().len(),
                    self.upgrades.active_filter_slots(),
                    if self.upgrades.fuzzy { self.fuzzy_mode.as_str() } else { "off" }
                )
            }
            CardKind::Export => {
                format!(
                    "Export Card | rate={}/tick | slots={}/{} | filters={}/{} | fuzzy={} | crafting={}",
                    self.upgrades.item_export_rate(),
                    self.enabled_slot_count(),
                    SELECTED_INVENTORY_SLOT_COUNT,
                    self.active_filters().len(),
                    self.upgrades.active_filter_slots(),
                    if self.upgrades.fuzzy { self.fuzzy_mode.as_str() } else { "off" },
                    if self.upgrades.crafting { "on" } else { "off" }
                )
            }
            CardKind::BlockPicker => {
                format!(
                    "Block Picker Card | amount={} (1..={})",
                    clamp_block_picker_amount(self.block_picker_amount),
                    BLOCK_PICKER_MAX_AMOUNT
                )
            }
        }
    }
}

/// Pure, deterministic, strictly item-conserving storage buffer backing card operations
/// in Horizon when no external AE2 grid provider is loaded.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NetworkBuffer {
    items: BTreeMap<String, u64>,
}

impl NetworkBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, item_id: &str, count: u64) -> u64 {
        if count == 0 {
            return 0;
        }
        let entry = self.items.entry(item_id.to_string()).or_insert(0);
        *entry = entry.saturating_add(count);
        count
    }

    pub fn extract(&mut self, item_id: &str, requested: u64) -> u64 {
        if requested == 0 {
            return 0;
        }
        let Some(entry) = self.items.get_mut(item_id) else {
            return 0;
        };
        let taken = (*entry).min(requested);
        *entry -= taken;
        if *entry == 0 {
            self.items.remove(item_id);
        }
        taken
    }

    pub fn amount(&self, item_id: &str) -> u64 {
        self.items.get(item_id).copied().unwrap_or(0)
    }

    pub fn total_items(&self) -> u64 {
        self.items.values().copied().sum()
    }

    pub fn entries(&self) -> impl Iterator<Item = (&str, u64)> {
        self.items.iter().map(|(k, v)| (k.as_str(), *v))
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Cards should never self-import into the storage buffer (prevents blacklist mode from consuming
/// the player's own active Import/Export/Block Picker Card).
pub fn is_protected_from_import(item_id: &str) -> bool {
    CardKind::from_item_id(item_id).is_some()
}

/// Plan importing from a single selected player slot.
/// Returns the number of items to move from that slot into storage (`0` if skipped).
pub fn plan_import_slot(
    card_slot_value: i32,
    stack_key: &FilterKey,
    stack_count: u32,
    card: &CardConfig,
) -> u32 {
    if card_slot_value <= 0 || stack_count == 0 || is_protected_from_import(&stack_key.item_id) {
        return 0;
    }
    if card.matches_item(stack_key) {
        stack_count
    } else {
        0
    }
}

/// Plan exporting into a single selected player slot, optionally matching fuzzy keys present in storage.
/// Mirrors `WirelessTerminalItemMixin.resolveExportKey` + `ServerConfig.allowsExport`.
/// Returns `(item_id, count)` to extract from storage into the slot.
pub fn plan_export_slot_with_keys(
    target_count: i32,
    existing_item_id: Option<&str>,
    existing_count: u32,
    max_stack_size: u32,
    card: &CardConfig,
    server_config: &ServerConfig,
    available: impl Fn(&str) -> u64,
    buffer_keys: &[FilterKey],
) -> Option<(String, u32)> {
    if target_count <= 0 {
        return None;
    }
    let desired = (target_count as u32).min(max_stack_size.max(1));
    if existing_count >= desired {
        return None;
    }
    let deficit = desired - existing_count;
    let rate = card.upgrades.item_export_rate();
    let max_move = deficit.min(rate);
    if max_move == 0 {
        return None;
    }

    for filter_id in card.active_filters() {
        if !server_config.allows_export_item(filter_id) {
            continue;
        }
        let filter_key = FilterKey::plain(filter_id);
        let resolved_id: Option<&str> = if card.upgrades.fuzzy && !buffer_keys.is_empty() {
            buffer_keys
                .iter()
                .find(|candidate| {
                    server_config.allows_export_item(&candidate.item_id)
                        && existing_item_id.is_none_or(|e| e == candidate.item_id)
                        && candidate.fuzzy_equals(&filter_key, card.fuzzy_mode)
                        && available(&candidate.item_id) > 0
                })
                .map(|k| k.item_id.as_str())
        } else {
            if existing_item_id.is_some_and(|e| e != filter_id) {
                continue;
            }
            if available(filter_id) > 0 {
                Some(filter_id.as_str())
            } else {
                None
            }
        };

        let Some(item_id) = resolved_id else {
            continue;
        };
        let avail = available(item_id);
        let move_count = (avail.min(u64::from(max_move))) as u32;
        if move_count > 0 {
            return Some((item_id.to_string(), move_count));
        }
    }
    None
}

/// Plan exporting into a single selected player slot (exact filter match convenience wrapper).
/// Returns `(item_id, count)` to extract from storage into the slot.
pub fn plan_export_slot(
    target_count: i32,
    existing_item_id: Option<&str>,
    existing_count: u32,
    max_stack_size: u32,
    card: &CardConfig,
    server_config: &ServerConfig,
    available: impl Fn(&str) -> u64,
) -> Option<(String, u32)> {
    plan_export_slot_with_keys(
        target_count,
        existing_item_id,
        existing_count,
        max_stack_size,
        card,
        server_config,
        available,
        &[],
    )
}

/// Pure decision mirroring `com.ultramega.ae2importexportcard.util.BlockPickerHandler.handle`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BlockPickDecision {
    Ignore,
    Extract { item_id: String, count: u32 },
}

pub fn plan_block_pick(
    is_survival: bool,
    target_item_id: &str,
    already_in_inventory: bool,
    has_free_slot: bool,
    picker_amount: i32,
    max_stack_size: u32,
    server_config: &ServerConfig,
    available: u64,
) -> BlockPickDecision {
    if !is_survival || target_item_id.is_empty() || already_in_inventory || !has_free_slot {
        return BlockPickDecision::Ignore;
    }
    if !server_config.allows_export_item(target_item_id) || available == 0 {
        return BlockPickDecision::Ignore;
    }
    let wanted = (clamp_block_picker_amount(picker_amount) as u32).min(max_stack_size.max(1));
    let count = available.min(u64::from(wanted)) as u32;
    if count == 0 {
        BlockPickDecision::Ignore
    } else {
        BlockPickDecision::Extract {
            item_id: target_item_id.to_string(),
            count,
        }
    }
}

/// MC 26.4.1 shaped recipe JSON for one card (pattern `ERE`/`XRA`/`CRC`).
fn card_recipe_json(result_id: &str, center_left_item: &str) -> String {
    format!(
        r#"{{
  "type": "minecraft:crafting_shaped",
  "category": "misc",
  "key": {{
    "A": "ae2:advanced_card",
    "C": "ae2:calculation_processor",
    "E": "ae2:engineering_processor",
    "R": "minecraft:redstone_block",
    "X": "{center_left_item}"
  }},
  "pattern": [
    "ERE",
    "XRA",
    "CRC"
  ],
  "result": {{
    "count": 1,
    "id": "{result_id}"
  }}
}}
"#
    )
}

/// MC 26.4.1 recipe-unlock advancement JSON for one card.
fn card_advancement_json(result_id: &str) -> String {
    format!(
        r#"{{
  "parent": "minecraft:recipes/root",
  "criteria": {{
    "has_redstone_block": {{
      "conditions": {{
        "items": [
          {{
            "items": "minecraft:redstone_block"
          }}
        ]
      }},
      "trigger": "minecraft:inventory_changed"
    }},
    "has_the_recipe": {{
      "conditions": {{
        "recipe": "{result_id}"
      }},
      "trigger": "minecraft:recipe_unlocked"
    }}
  }},
  "requirements": [
    [
      "has_the_recipe",
      "has_redstone_block"
    ]
  ],
  "rewards": {{
    "recipes": [
      "{result_id}"
    ]
  }}
}}
"#
    )
}

/// Conditional `Hooks::data_pack_files` overlay emitting the 3 AE2-dependent shaped recipes and
/// matching recipe advancements only when `ae2` is loaded.
///
/// Keys omit `.json` per Horizon's `DataPackFilesEvent` contract (`<kind>/<namespace>:<path>`).
pub fn conditional_data_pack_files(ae2_available: bool) -> Vec<(String, Vec<u8>)> {
    if !ae2_available {
        return Vec::new();
    }
    let defs = [
        ("import_card", IMPORT_CARD_ID, "ae2:import_bus"),
        ("export_card", EXPORT_CARD_ID, "ae2:export_bus"),
        (
            "block_picker_card",
            BLOCK_PICKER_CARD_ID,
            "minecraft:diamond_pickaxe",
        ),
    ];
    let mut out = Vec::with_capacity(defs.len() * 2);
    for (name, result_id, x_item) in defs {
        out.push((
            format!("recipe/{MOD_ID}:{name}"),
            card_recipe_json(result_id, x_item).into_bytes(),
        ));
        out.push((
            format!("advancement/{MOD_ID}:recipes/misc/{name}"),
            card_advancement_json(result_id).into_bytes(),
        ));
    }
    out
}
