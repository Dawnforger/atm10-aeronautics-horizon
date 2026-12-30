//! Pure-Rust domain rules and deterministic simulation state for LogisticsNetworks.
//!
//! Zero Horizon types live here so every rule, math formula, filter predicate,
//! distribution mode, backoff curve, server-rack bridge, and transfer planner can
//! be unit-tested standalone in `tests/logic/`.

use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "logisticsnetworks";

/// Number of configurable channels per logistics node (`LogisticsNodeEntity`).
pub const CHANNELS_PER_NODE: usize = 9;
/// Number of upgrade slots per logistics node (`LogisticsNodeEntity`).
pub const UPGRADE_SLOTS_PER_NODE: usize = 4;
/// Number of filter slots per channel (`ChannelData.FILTER_SIZE`).
pub const FILTER_SLOTS_PER_CHANNEL: usize = 6;
/// Number of linkable rows per server rack (`ServerRackConfig.ROWS`).
pub const SERVER_RACK_ROWS: usize = 3;
/// Slot count inside each `BaseFilterItem` (`small_filter`, `medium_filter`, `big_filter`).
pub const BASE_FILTER_SLOT_COUNT: usize = 45;

/// Minimum/maximum channel priority (`ChannelData.setPriority`).
pub const PRIORITY_MIN: i32 = -99;
pub const PRIORITY_MAX: i32 = 99;

/// Default channel settings (`ChannelData` constructor).
pub const DEFAULT_TICK_DELAY: i32 = 20;
pub const DEFAULT_ITEM_BATCH: i32 = 8;
pub const DEFAULT_FLUID_BATCH: i32 = 500;
pub const DEFAULT_ENERGY_BATCH: i32 = 2_000;
pub const DEFAULT_CHEMICAL_BATCH: i32 = 500;
pub const DEFAULT_SOURCE_BATCH: i32 = 500;

/// Exponential backoff constants (`TransferEngine.updateBackoff` & `Config`).
pub const BACKOFF_MULTIPLIER: f32 = 1.3;
pub const BACKOFF_DECAY_DIVISOR: f32 = 3.0;
pub const BACKOFF_MAX_TICKS_DEFAULT: i32 = 40;
pub const BACKOFF_MAX_TICKS_MIN: i32 = 1;
pub const BACKOFF_MAX_TICKS_MAX: i32 = 200;
pub const BACKOFF_MAX_TICKS_ENERGY: f32 = 5.0;

/// Default network color (cyan-blue, `NetworkColors.DEFAULT`).
pub const DEFAULT_NETWORK_COLOR: u32 = 0x33B5E5;

/// All registered block IDs.
pub const BLOCK_IDS: &[&str] = &[
    "logisticsnetworks:computer",
    "logisticsnetworks:server_rack",
];

/// All registered item IDs (2 block items + 21 standalone items = 23 total).
pub const ITEM_IDS: &[&str] = &[
    "logisticsnetworks:computer",
    "logisticsnetworks:server_rack",
    "logisticsnetworks:logistics_node",
    "logisticsnetworks:wrench",
    "logisticsnetworks:pattern_setter",
    "logisticsnetworks:small_filter",
    "logisticsnetworks:medium_filter",
    "logisticsnetworks:big_filter",
    "logisticsnetworks:tag_filter",
    "logisticsnetworks:amount_filter",
    "logisticsnetworks:durability_filter",
    "logisticsnetworks:nbt_filter",
    "logisticsnetworks:mod_filter",
    "logisticsnetworks:slot_filter",
    "logisticsnetworks:name_filter",
    "logisticsnetworks:iron_upgrade",
    "logisticsnetworks:gold_upgrade",
    "logisticsnetworks:diamond_upgrade",
    "logisticsnetworks:netherite_upgrade",
    "logisticsnetworks:dimensional_upgrade",
    "logisticsnetworks:mekanism_chemical_upgrade",
    "logisticsnetworks:ars_source_upgrade",
    "logisticsnetworks:network_upgrade",
];

/// Filter item IDs.
pub const FILTER_IDS: &[&str] = &[
    "logisticsnetworks:small_filter",
    "logisticsnetworks:medium_filter",
    "logisticsnetworks:big_filter",
    "logisticsnetworks:tag_filter",
    "logisticsnetworks:amount_filter",
    "logisticsnetworks:durability_filter",
    "logisticsnetworks:nbt_filter",
    "logisticsnetworks:mod_filter",
    "logisticsnetworks:slot_filter",
    "logisticsnetworks:name_filter",
];

/// Upgrade item IDs.
pub const UPGRADE_IDS: &[&str] = &[
    "logisticsnetworks:iron_upgrade",
    "logisticsnetworks:gold_upgrade",
    "logisticsnetworks:diamond_upgrade",
    "logisticsnetworks:netherite_upgrade",
    "logisticsnetworks:dimensional_upgrade",
    "logisticsnetworks:mekanism_chemical_upgrade",
    "logisticsnetworks:ars_source_upgrade",
    "logisticsnetworks:network_upgrade",
];

/// Validate a Horizon/Minecraft namespace or identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Validate a user-chosen network name (non-empty, safe printable ASCII, no whitespace).
pub fn is_valid_network_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 48
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Strip leading `logisticsnetworks:` namespace if present for user-facing display/lookup.
pub fn short_id(id: &str) -> &str {
    id.strip_prefix("logisticsnetworks:").unwrap_or(id)
}

/// Cardinal block side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    Down,
    Up,
    North,
    South,
    West,
    East,
}

impl Side {
    pub fn offset(self) -> [i32; 3] {
        match self {
            Side::Down => [0, -1, 0],
            Side::Up => [0, 1, 0],
            Side::North => [0, 0, -1],
            Side::South => [0, 0, 1],
            Side::West => [-1, 0, 0],
            Side::East => [1, 0, 0],
        }
    }

    pub fn opposite(self) -> Side {
        match self {
            Side::Down => Side::Up,
            Side::Up => Side::Down,
            Side::North => Side::South,
            Side::South => Side::North,
            Side::West => Side::East,
            Side::East => Side::West,
        }
    }

    /// Counter-clockwise horizontal rotation (`Direction.getCounterClockWise()`).
    pub fn counter_clockwise(self) -> Side {
        match self {
            Side::North => Side::West,
            Side::West => Side::South,
            Side::South => Side::East,
            Side::East => Side::North,
            other => other,
        }
    }

    pub fn from_name(name: &str) -> Option<Side> {
        match short_id(name).to_ascii_lowercase().as_str() {
            "down" => Some(Side::Down),
            "up" => Some(Side::Up),
            "north" => Some(Side::North),
            "south" => Some(Side::South),
            "west" => Some(Side::West),
            "east" => Some(Side::East),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Side::Down => "down",
            Side::Up => "up",
            Side::North => "north",
            Side::South => "south",
            Side::West => "west",
            Side::East => "east",
        }
    }
}

/// Compute the partner cell position for a two-cell block (`TwoCellBlock.partnerPos`).
///
/// `computer` extends counter-clockwise from `facing`; `server_rack` extends upward.
pub fn two_cell_partner_pos(
    pos: [i32; 3],
    facing: Side,
    main: bool,
    vertical: bool,
) -> [i32; 3] {
    let ext = if vertical {
        Side::Up
    } else {
        facing.counter_clockwise()
    };
    let dir = if main { ext } else { ext.opposite() };
    let off = dir.offset();
    [pos[0] + off[0], pos[1] + off[1], pos[2] + off[2]]
}

/// Channel direction (`ChannelMode.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChannelMode {
    Import,
    Export,
}

impl ChannelMode {
    pub fn from_name(s: &str) -> Option<Self> {
        match short_id(s).to_ascii_lowercase().as_str() {
            "import" | "in" | "pull" => Some(Self::Import),
            "export" | "out" | "push" => Some(Self::Export),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Export => "export",
        }
    }
}

/// Resource kind moved by a channel (`ChannelType.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChannelType {
    Item,
    Fluid,
    Energy,
    Chemical,
    Source,
}

impl ChannelType {
    pub fn from_name(s: &str) -> Option<Self> {
        match short_id(s).to_ascii_lowercase().as_str() {
            "item" | "items" => Some(Self::Item),
            "fluid" | "fluids" => Some(Self::Fluid),
            "energy" | "fe" | "power" => Some(Self::Energy),
            "chemical" | "chem" => Some(Self::Chemical),
            "source" | "ars" => Some(Self::Source),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Item => "item",
            Self::Fluid => "fluid",
            Self::Energy => "energy",
            Self::Chemical => "chemical",
            Self::Source => "source",
        }
    }
}

/// Target ordering strategy (`DistributionMode.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DistributionMode {
    Priority,
    NearestFirst,
    FarthestFirst,
    RoundRobin,
    PriorityRobin,
}

impl DistributionMode {
    pub fn from_name(s: &str) -> Option<Self> {
        match short_id(s).to_ascii_lowercase().as_str() {
            "priority" => Some(Self::Priority),
            "nearest" | "nearest_first" => Some(Self::NearestFirst),
            "farthest" | "farthest_first" => Some(Self::FarthestFirst),
            "round_robin" | "rr" => Some(Self::RoundRobin),
            "priority_robin" | "pr" => Some(Self::PriorityRobin),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Priority => "priority",
            Self::NearestFirst => "nearest_first",
            Self::FarthestFirst => "farthest_first",
            Self::RoundRobin => "round_robin",
            Self::PriorityRobin => "priority_robin",
        }
    }
}

/// Redstone gating mode (`RedstoneMode.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RedstoneMode {
    Ignored,
    High,
    Low,
}

impl RedstoneMode {
    pub fn allows(self, signal: i32) -> bool {
        match self {
            Self::Ignored => true,
            Self::High => signal > 0,
            Self::Low => signal <= 0,
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match short_id(s).to_ascii_lowercase().as_str() {
            "ignored" | "ignore" => Some(Self::Ignored),
            "high" | "on" => Some(Self::High),
            "low" | "off" => Some(Self::Low),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ignored => "ignored",
            Self::High => "high",
            Self::Low => "low",
        }
    }
}

/// How multiple filters on a channel combine (`FilterMode.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterMode {
    MatchAny,
    MatchAll,
}

impl FilterMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MatchAny => "match_any",
            Self::MatchAll => "match_all",
        }
    }
}

/// Wrench interaction mode (`WrenchItem.Mode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WrenchMode {
    Wrench,
    CopyPaste,
    MassPlacement,
}

impl WrenchMode {
    pub fn next(self) -> Self {
        match self {
            Self::Wrench => Self::CopyPaste,
            Self::CopyPaste => Self::MassPlacement,
            Self::MassPlacement => Self::Wrench,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Wrench => Self::MassPlacement,
            Self::CopyPaste => Self::Wrench,
            Self::MassPlacement => Self::CopyPaste,
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match short_id(s).to_ascii_lowercase().as_str() {
            "wrench" => Some(Self::Wrench),
            "copy_paste" | "copypaste" | "copy" => Some(Self::CopyPaste),
            "mass_placement" | "mass" | "massplacement" => Some(Self::MassPlacement),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wrench => "wrench",
            Self::CopyPaste => "copy_paste",
            Self::MassPlacement => "mass_placement",
        }
    }
}

/// Who can access nodes and networks (`NodeAccessMode.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeAccessMode {
    Teams,
    All,
    Allies,
}

impl NodeAccessMode {
    pub fn allows(self, same_team: bool, is_ally: bool) -> bool {
        match self {
            Self::All => true,
            Self::Teams => same_team,
            Self::Allies => same_team || is_ally,
        }
    }
}

/// Upgrade speed/batch tier matching `data/logisticsnetworks/upgrade-limits.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UpgradeTier {
    None,
    Iron,
    Gold,
    Diamond,
    Netherite,
}

impl UpgradeTier {
    pub fn from_item_id(id: &str) -> Option<Self> {
        match short_id(id) {
            "none" | "base" => Some(Self::None),
            "iron_upgrade" | "iron" => Some(Self::Iron),
            "gold_upgrade" | "gold" => Some(Self::Gold),
            "diamond_upgrade" | "diamond" => Some(Self::Diamond),
            "netherite_upgrade" | "netherite" => Some(Self::Netherite),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Iron => "iron",
            Self::Gold => "gold",
            Self::Diamond => "diamond",
            Self::Netherite => "netherite",
        }
    }

    /// Minimum allowed ticks between transfers for this tier (`upgrade-limits.json`).
    pub fn min_ticks(self) -> i32 {
        match self {
            Self::None => 20,
            Self::Iron => 10,
            Self::Gold => 5,
            Self::Diamond => 1,
            Self::Netherite => 1,
        }
    }

    /// Maximum batch size per operation for `kind` (`upgrade-limits.json`).
    pub fn batch_limit(self, kind: ChannelType) -> i32 {
        match (self, kind) {
            (Self::None, ChannelType::Item) => DEFAULT_ITEM_BATCH,
            (Self::None, ChannelType::Fluid) => DEFAULT_FLUID_BATCH,
            (Self::None, ChannelType::Energy) => DEFAULT_ENERGY_BATCH,
            (Self::None, ChannelType::Chemical) => DEFAULT_CHEMICAL_BATCH,
            (Self::None, ChannelType::Source) => DEFAULT_SOURCE_BATCH,

            (Self::Iron, ChannelType::Item) => 16,
            (Self::Iron, ChannelType::Fluid) => 1_000,
            (Self::Iron, ChannelType::Energy) => 10_000,
            (Self::Iron, ChannelType::Chemical) => 1_000,
            (Self::Iron, ChannelType::Source) => 1_000,

            (Self::Gold, ChannelType::Item) => 32,
            (Self::Gold, ChannelType::Fluid) => 5_000,
            (Self::Gold, ChannelType::Energy) => 50_000,
            (Self::Gold, ChannelType::Chemical) => 5_000,
            (Self::Gold, ChannelType::Source) => 5_000,

            (Self::Diamond, ChannelType::Item) => 64,
            (Self::Diamond, ChannelType::Fluid) => 20_000,
            (Self::Diamond, ChannelType::Energy) => 250_000,
            (Self::Diamond, ChannelType::Chemical) => 20_000,
            (Self::Diamond, ChannelType::Source) => 20_000,

            (Self::Netherite, ChannelType::Item) => 10_000,
            (Self::Netherite, ChannelType::Fluid) => 1_000_000,
            (Self::Netherite, ChannelType::Energy) => i32::MAX,
            (Self::Netherite, ChannelType::Chemical) => 1_000_000,
            (Self::Netherite, ChannelType::Source) => 1_000_000,
        }
    }
}

/// Installed upgrades on a node (up to `UPGRADE_SLOTS_PER_NODE`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpgradeLoadout {
    pub slots: [Option<String>; UPGRADE_SLOTS_PER_NODE],
}

impl UpgradeLoadout {
    /// Install an upgrade item ID into the first free slot (or replace a lower speed tier).
    pub fn install(&mut self, item_id: &str) -> Result<usize, &'static str> {
        if !UPGRADE_IDS.contains(&item_id) && !UPGRADE_IDS.iter().any(|u| short_id(u) == short_id(item_id)) {
            return Err("not a valid upgrade item");
        }
        let canonical = if item_id.contains(':') {
            item_id.to_owned()
        } else {
            format!("{MOD_ID}:{item_id}")
        };
        if let Some(new_tier) = UpgradeTier::from_item_id(&canonical) {
            if let Some(pos) = self
                .slots
                .iter()
                .position(|s| s.as_deref().and_then(UpgradeTier::from_item_id).is_some())
            {
                let old_tier = self.slots[pos]
                    .as_deref()
                    .and_then(UpgradeTier::from_item_id)
                    .unwrap_or(UpgradeTier::None);
                if new_tier > old_tier {
                    self.slots[pos] = Some(canonical);
                    return Ok(pos);
                }
                return Err("node already has an equal or higher speed upgrade");
            }
        }
        if self.slots.iter().any(|s| s.as_deref() == Some(canonical.as_str())) {
            return Err("upgrade already installed");
        }
        if let Some(pos) = self.slots.iter().position(Option::is_none) {
            self.slots[pos] = Some(canonical);
            return Ok(pos);
        }
        Err("all 4 upgrade slots are full")
    }

    /// Highest speed tier installed on this node.
    pub fn tier(&self) -> UpgradeTier {
        self.slots
            .iter()
            .filter_map(|s| s.as_deref())
            .filter_map(UpgradeTier::from_item_id)
            .max()
            .unwrap_or(UpgradeTier::None)
    }

    pub fn has_dimensional(&self) -> bool {
        self.slots
            .iter()
            .any(|s| s.as_deref().map(short_id) == Some("dimensional_upgrade"))
    }

    pub fn has_chemical(&self) -> bool {
        self.slots
            .iter()
            .any(|s| s.as_deref().map(short_id) == Some("mekanism_chemical_upgrade"))
    }

    pub fn has_source(&self) -> bool {
        self.slots
            .iter()
            .any(|s| s.as_deref().map(short_id) == Some("ars_source_upgrade"))
    }

    pub fn has_network_bridge(&self) -> bool {
        self.slots
            .iter()
            .any(|s| s.as_deref().map(short_id) == Some("network_upgrade"))
    }
}

/// Candidate resource metadata checked by filters.
#[derive(Clone, Debug, PartialEq)]
pub struct FilterCandidate<'a> {
    pub id: &'a str,
    pub display_name: &'a str,
    pub tags: &'a [&'a str],
    pub durability_ratio: Option<f32>,
    pub source_slot: Option<usize>,
    pub nbt_pairs: &'a [(&'a str, &'a str)],
}

impl<'a> FilterCandidate<'a> {
    pub fn simple(id: &'a str) -> Self {
        Self {
            id,
            display_name: id,
            tags: &[],
            durability_ratio: None,
            source_slot: None,
            nbt_pairs: &[],
        }
    }
}

/// Scope for `Name` filter matching (`NameMatchScope.java`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameMatchScope {
    Name,
    Tooltip,
    Both,
}

/// Clean-room filter rules matching the 10 LogisticsNetworks filter items.
#[derive(Clone, Debug, PartialEq)]
pub enum FilterRule {
    ItemList { blacklist: bool, items: Vec<String> },
    Mod { blacklist: bool, namespaces: Vec<String> },
    Tag { blacklist: bool, tags: Vec<String> },
    Name { blacklist: bool, substring: String, scope: NameMatchScope },
    Amount { min_batch: Option<i32>, max_batch: Option<i32>, stock_target: Option<i32> },
    Durability { blacklist: bool, min_ratio: f32, max_ratio: f32 },
    Slot { slots: Vec<usize> },
    Nbt { blacklist: bool, match_all: bool, rules: Vec<(String, String)> },
}

impl FilterRule {
    pub fn matches(&self, candidate: &FilterCandidate<'_>) -> bool {
        match self {
            FilterRule::ItemList { blacklist, items } => {
                let hit = items.iter().any(|i| i == candidate.id);
                if *blacklist { !hit } else { hit }
            }
            FilterRule::Mod { blacklist, namespaces } => {
                let ns = candidate.id.split(':').next().unwrap_or("minecraft");
                let hit = namespaces.iter().any(|n| n == ns);
                if *blacklist { !hit } else { hit }
            }
            FilterRule::Tag { blacklist, tags } => {
                let hit = tags.iter().any(|t| {
                    let t = t.strip_prefix('#').unwrap_or(t);
                    candidate
                        .tags
                        .iter()
                        .any(|ct| ct.strip_prefix('#').unwrap_or(ct) == t)
                });
                if *blacklist { !hit } else { hit }
            }
            FilterRule::Name { blacklist, substring, .. } => {
                let needle = substring.to_ascii_lowercase();
                let hit = candidate.display_name.to_ascii_lowercase().contains(&needle)
                    || candidate.id.to_ascii_lowercase().contains(&needle);
                if *blacklist { !hit } else { hit }
            }
            FilterRule::Amount { .. } => true,
            FilterRule::Durability { blacklist, min_ratio, max_ratio } => {
                let hit = candidate
                    .durability_ratio
                    .is_some_and(|r| r >= *min_ratio && r <= *max_ratio);
                if *blacklist { !hit } else { hit }
            }
            FilterRule::Slot { slots } => {
                candidate.source_slot.is_some_and(|s| slots.contains(&s))
            }
            FilterRule::Nbt { blacklist, match_all, rules } => {
                let hit = if *match_all {
                    rules
                        .iter()
                        .all(|(k, v)| candidate.nbt_pairs.iter().any(|(ck, cv)| ck == k && cv == v))
                } else {
                    rules
                        .iter()
                        .any(|(k, v)| candidate.nbt_pairs.iter().any(|(ck, cv)| ck == k && cv == v))
                };
                if *blacklist { !hit } else { hit }
            }
        }
    }

    /// Optional batch cap imposed by an `Amount` filter rule.
    pub fn batch_cap(&self) -> Option<i32> {
        match self {
            FilterRule::Amount { max_batch, .. } => *max_batch,
            _ => None,
        }
    }
}

/// Evaluate a channel's filter list against a candidate resource.
pub fn filters_match(mode: FilterMode, filters: &[FilterRule], candidate: &FilterCandidate<'_>) -> bool {
    if filters.is_empty() {
        return true;
    }
    match mode {
        FilterMode::MatchAny => filters.iter().any(|f| f.matches(candidate)),
        FilterMode::MatchAll => filters.iter().all(|f| f.matches(candidate)),
    }
}

/// Compute allowed transfer amount given a target stock level (`TransferAmountRules`).
pub fn compute_stock_allowed(current_target: i32, stock_target: i32, requested: i32) -> i32 {
    if stock_target <= 0 || requested <= 0 {
        return requested.max(0);
    }
    let deficit = (stock_target - current_target).max(0);
    requested.min(deficit)
}

/// Network color helpers matching `NetworkColors.java`.
pub fn mask_color(rgb: u32) -> u32 {
    rgb & 0x00FF_FFFF
}

pub fn format_hex_color(rgb: u32) -> String {
    format!("#{:06X}", mask_color(rgb))
}

pub fn parse_hex_color(text: &str, fallback: u32) -> u32 {
    let trimmed = text.trim().trim_start_matches('#');
    if trimmed.len() == 6 {
        u32::from_str_radix(trimmed, 16)
            .map(mask_color)
            .unwrap_or_else(|_| mask_color(fallback))
    } else {
        mask_color(fallback)
    }
}

/// Per-channel exponential backoff state matching `TransferEngine.updateBackoff`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BackoffState {
    pub last_execution: u64,
    pub backoff_ticks: f32,
}

impl BackoffState {
    /// True if enough ticks have elapsed since `last_execution` for the channel to attempt work.
    pub fn is_ready(&self, tick: u64, base_delay: i32) -> bool {
        let required = self.backoff_ticks.max(base_delay as f32).ceil() as u64;
        tick >= self.last_execution.saturating_add(required)
    }

    /// Update backoff state after an execution attempt (exact `TransferEngine.updateBackoff` formula).
    pub fn record_attempt(
        &mut self,
        tick: u64,
        channel_type: ChannelType,
        configured_delay: i32,
        tier: UpgradeTier,
        succeeded: bool,
        backoff_enabled: bool,
        max_backoff_ticks: i32,
    ) {
        self.last_execution = tick;
        let is_energy = channel_type == ChannelType::Energy;
        let effective_delay = if is_energy {
            1
        } else {
            configured_delay.max(tier.min_ticks())
        };
        if succeeded {
            if self.backoff_ticks > effective_delay as f32 {
                self.backoff_ticks =
                    (effective_delay as f32).max(self.backoff_ticks / BACKOFF_DECAY_DIVISOR);
            }
            return;
        }
        if !backoff_enabled {
            return;
        }
        let max_ticks = if is_energy {
            BACKOFF_MAX_TICKS_ENERGY
        } else {
            max_backoff_ticks.clamp(BACKOFF_MAX_TICKS_MIN, BACKOFF_MAX_TICKS_MAX) as f32
        };
        let current = self.backoff_ticks.max(effective_delay as f32);
        if current <= effective_delay as f32 {
            let ramp = ((effective_delay as f32) + 1.05) / BACKOFF_MULTIPLIER;
            let next = ((effective_delay as f32) + 0.1).max(ramp);
            self.backoff_ticks = max_ticks.min(next);
        } else {
            self.backoff_ticks = max_ticks.min(current * BACKOFF_MULTIPLIER);
        }
    }
}

/// Telemetry counters for one channel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChannelTelemetry {
    pub moved_total: u64,
    pub last_moved: u64,
    pub attempts: u64,
    pub successes: u64,
}

/// Configuration for one channel slot (`ChannelData.java`).
#[derive(Clone, Debug, PartialEq)]
pub struct ChannelConfig {
    pub enabled: bool,
    pub mode: ChannelMode,
    pub kind: ChannelType,
    pub batch_size: i32,
    pub tick_delay: i32,
    pub io_side: Side,
    pub redstone: RedstoneMode,
    pub distribution: DistributionMode,
    pub filter_mode: FilterMode,
    pub priority: i32,
    pub name: String,
    pub resource_round_robin: bool,
    pub filters: Vec<FilterRule>,
    pub robin_index: usize,
    pub backoff: BackoffState,
    pub telemetry: ChannelTelemetry,
}

impl Default for ChannelConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: ChannelMode::Import,
            kind: ChannelType::Item,
            batch_size: DEFAULT_ITEM_BATCH,
            tick_delay: DEFAULT_TICK_DELAY,
            io_side: Side::Up,
            redstone: RedstoneMode::Ignored,
            distribution: DistributionMode::Priority,
            filter_mode: FilterMode::MatchAny,
            priority: 0,
            name: String::new(),
            resource_round_robin: false,
            filters: Vec::new(),
            robin_index: 0,
            backoff: BackoffState::default(),
            telemetry: ChannelTelemetry::default(),
        }
    }
}

impl ChannelConfig {
    pub fn set_priority(&mut self, priority: i32) {
        self.priority = priority.clamp(PRIORITY_MIN, PRIORITY_MAX);
    }

    pub fn effective_delay(&self, tier: UpgradeTier) -> i32 {
        if self.kind == ChannelType::Energy {
            1
        } else {
            self.tick_delay.max(tier.min_ticks()).max(1)
        }
    }

    pub fn effective_batch(&self, tier: UpgradeTier) -> i32 {
        let mut cap = self.batch_size.clamp(1, tier.batch_limit(self.kind));
        for f in &self.filters {
            if let Some(fcap) = f.batch_cap() {
                cap = cap.min(fcap.max(1));
            }
        }
        cap
    }
}

/// Global world-space node position key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodePos {
    pub dimension: String,
    pub pos: [i32; 3],
}

impl NodePos {
    pub fn new(dimension: impl Into<String>, pos: [i32; 3]) -> Self {
        Self {
            dimension: dimension.into(),
            pos,
        }
    }
}

/// Persistent state of a single logistics node.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeState {
    pub id: u64,
    pub key: NodePos,
    pub face: Side,
    pub network_id: Option<u64>,
    pub label: String,
    pub visible: bool,
    pub owner: Option<u128>,
    pub channels: [ChannelConfig; CHANNELS_PER_NODE],
    pub upgrades: UpgradeLoadout,
}

impl NodeState {
    pub fn new(id: u64, key: NodePos, face: Side, owner: Option<u128>) -> Self {
        Self {
            id,
            key,
            face,
            network_id: None,
            label: String::new(),
            visible: true,
            owner,
            channels: std::array::from_fn(|_| ChannelConfig::default()),
            upgrades: UpgradeLoadout::default(),
        }
    }

    /// Position of the attached container block relative to the node face.
    pub fn attached_pos(&self) -> [i32; 3] {
        self.key.pos
    }
}

/// Clipboard snapshot for wrench `COPY_PASTE` mode (`NodeClipboardConfig`).
#[derive(Clone, Debug, PartialEq)]
pub struct NodeClipboard {
    pub channels: [ChannelConfig; CHANNELS_PER_NODE],
}

/// One row of a server rack (`ServerRackConfig.Row`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RackRow {
    pub left_channel: usize,
    pub right_channel: usize,
    pub linked: bool,
}

impl Default for RackRow {
    fn default() -> Self {
        Self {
            left_channel: 0,
            right_channel: 0,
            linked: false,
        }
    }
}

/// Server rack bridge linking two networks across up to 3 rows (`ServerRackConfig`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerRackLink {
    pub key: NodePos,
    pub left_network: Option<u64>,
    pub right_network: Option<u64>,
    pub rows: [RackRow; SERVER_RACK_ROWS],
}

impl ServerRackLink {
    pub fn new(key: NodePos) -> Self {
        Self {
            key,
            left_network: None,
            right_network: None,
            rows: [
                RackRow { left_channel: 0, right_channel: 0, linked: false },
                RackRow { left_channel: 1, right_channel: 1, linked: false },
                RackRow { left_channel: 2, right_channel: 2, linked: false },
            ],
        }
    }

    pub fn bridges(&self) -> bool {
        self.left_network.is_some()
            && self.right_network.is_some()
            && self.left_network != self.right_network
            && self.rows.iter().any(|r| r.linked)
    }

    pub fn bridges_pair(&self, a: u64, b: u64) -> bool {
        if !self.bridges() {
            return false;
        }
        matches!(
            (self.left_network, self.right_network),
            (Some(l), Some(r)) if (l == a && r == b) || (l == b && r == a)
        )
    }
}

/// Logical logistics network container (`LogisticsNetwork.java`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogisticsNetwork {
    pub id: u64,
    pub name: String,
    pub color: u32,
    pub owner: Option<u128>,
    pub node_positions: BTreeSet<NodePos>,
    pub total_items_moved: u64,
    pub total_fluids_moved: u64,
    pub total_energy_moved: u64,
}

/// Candidate target used for deterministic `DistributionMode` sorting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetCandidate {
    pub node_id: u64,
    pub pos: [i32; 3],
    pub dimension: String,
    pub priority: i32,
    pub io_side: Side,
    pub channel_index: usize,
}

/// Order import targets according to `DistributionMode` (`TransferEngine.orderTargets` + `PriorityRobin`).
pub fn order_targets(
    mut targets: Vec<TargetCandidate>,
    origin: [i32; 3],
    mode: DistributionMode,
    robin_index: usize,
) -> Vec<TargetCandidate> {
    if targets.len() <= 1 {
        return targets;
    }
    let dist_sq = |p: [i32; 3]| -> i64 {
        let dx = i64::from(p[0] - origin[0]);
        let dy = i64::from(p[1] - origin[1]);
        let dz = i64::from(p[2] - origin[2]);
        dx * dx + dy * dy + dz * dz
    };
    match mode {
        DistributionMode::Priority => {
            targets.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.node_id.cmp(&b.node_id)));
        }
        DistributionMode::NearestFirst => {
            targets.sort_by(|a, b| {
                dist_sq(a.pos)
                    .cmp(&dist_sq(b.pos))
                    .then_with(|| b.priority.cmp(&a.priority))
                    .then_with(|| a.node_id.cmp(&b.node_id))
            });
        }
        DistributionMode::FarthestFirst => {
            targets.sort_by(|a, b| {
                dist_sq(b.pos)
                    .cmp(&dist_sq(a.pos))
                    .then_with(|| b.priority.cmp(&a.priority))
                    .then_with(|| a.node_id.cmp(&b.node_id))
            });
        }
        DistributionMode::RoundRobin => {
            targets.sort_by_key(|t| t.node_id);
            let rot = robin_index % targets.len();
            targets.rotate_left(rot);
        }
        DistributionMode::PriorityRobin => {
            targets.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.node_id.cmp(&b.node_id)));
            let mut out = Vec::with_capacity(targets.len());
            let mut i = 0;
            while i < targets.len() {
                let prio = targets[i].priority;
                let start = i;
                while i < targets.len() && targets[i].priority == prio {
                    i += 1;
                }
                let group_len = i - start;
                let rot = robin_index % group_len;
                for off in 0..group_len {
                    out.push(targets[start + (off + rot) % group_len].clone());
                }
            }
            return out;
        }
    }
    targets
}

/// Planned transfer job emitted by `LogisticsWorld::plan_transfers` for the Horizon host to execute.
#[derive(Clone, Debug, PartialEq)]
pub struct TransferJob {
    pub network_id: u64,
    pub src_key: NodePos,
    pub src_channel: usize,
    pub src_side: Side,
    pub kind: ChannelType,
    pub batch: i32,
    pub filters: Vec<FilterRule>,
    pub filter_mode: FilterMode,
    pub targets: Vec<TargetCandidate>,
}

/// Deterministic, self-contained world state for all LogisticsNetworks.
#[derive(Clone, Debug, Default)]
pub struct LogisticsWorld {
    next_network_id: u64,
    next_node_id: u64,
    pub networks: BTreeMap<u64, LogisticsNetwork>,
    pub network_names: BTreeMap<String, u64>,
    pub nodes: BTreeMap<NodePos, NodeState>,
    pub racks: BTreeMap<NodePos, ServerRackLink>,
    pub wrench_modes: BTreeMap<u128, WrenchMode>,
    pub clipboards: BTreeMap<u128, NodeClipboard>,
    pub admin_players: BTreeSet<u128>,
    pub drop_node_item: bool,
    pub backoff_enabled: bool,
    pub backoff_max_ticks: i32,
}

impl LogisticsWorld {
    pub fn new() -> Self {
        Self {
            next_network_id: 1,
            next_node_id: 1,
            networks: BTreeMap::new(),
            network_names: BTreeMap::new(),
            nodes: BTreeMap::new(),
            racks: BTreeMap::new(),
            wrench_modes: BTreeMap::new(),
            clipboards: BTreeMap::new(),
            admin_players: BTreeSet::new(),
            drop_node_item: true,
            backoff_enabled: true,
            backoff_max_ticks: BACKOFF_MAX_TICKS_DEFAULT,
        }
    }

    pub fn create_network(&mut self, name: &str, owner: Option<u128>) -> Result<u64, &'static str> {
        if !is_valid_network_name(name) {
            return Err("invalid network name");
        }
        if self.network_names.contains_key(name) {
            return Err("network already exists");
        }
        let id = self.next_network_id;
        self.next_network_id += 1;
        // Deterministic pleasant color spread per network ID
        let palette = [0x33B5E5, 0x99CC00, 0xFFBB33, 0xFF4444, 0xAA66CC, 0x00C851, 0xFF8800];
        let color = palette[(id as usize) % palette.len()];
        let net = LogisticsNetwork {
            id,
            name: name.to_owned(),
            color,
            owner,
            node_positions: BTreeSet::new(),
            total_items_moved: 0,
            total_fluids_moved: 0,
            total_energy_moved: 0,
        };
        self.network_names.insert(name.to_owned(), id);
        self.networks.insert(id, net);
        Ok(id)
    }

    pub fn ensure_network(&mut self, name: &str, owner: Option<u128>) -> Result<u64, &'static str> {
        if let Some(&id) = self.network_names.get(name) {
            return Ok(id);
        }
        self.create_network(name, owner)
    }

    pub fn cull_network(&mut self, name: &str) -> Option<usize> {
        let id = self.network_names.remove(name)?;
        let net = self.networks.remove(&id)?;
        let count = net.node_positions.len();
        for pos in net.node_positions {
            if let Some(node) = self.nodes.get_mut(&pos) {
                node.network_id = None;
            }
        }
        for rack in self.racks.values_mut() {
            if rack.left_network == Some(id) {
                rack.left_network = None;
            }
            if rack.right_network == Some(id) {
                rack.right_network = None;
            }
        }
        Some(count)
    }

    pub fn attach_node(
        &mut self,
        network_name: &str,
        key: NodePos,
        face: Side,
        owner: Option<u128>,
    ) -> Result<u64, &'static str> {
        let net_id = self.ensure_network(network_name, owner)?;
        let node_id = if let Some(existing) = self.nodes.get_mut(&key) {
            if let Some(old_net) = existing.network_id.replace(net_id) {
                if old_net != net_id {
                    if let Some(old) = self.networks.get_mut(&old_net) {
                        old.node_positions.remove(&key);
                    }
                }
            }
            existing.face = face;
            existing.id
        } else {
            let id = self.next_node_id;
            self.next_node_id += 1;
            let mut node = NodeState::new(id, key.clone(), face, owner);
            node.network_id = Some(net_id);
            self.nodes.insert(key.clone(), node);
            id
        };
        if let Some(net) = self.networks.get_mut(&net_id) {
            net.node_positions.insert(key);
        }
        Ok(node_id)
    }

    pub fn remove_node(&mut self, key: &NodePos) -> Option<NodeState> {
        let node = self.nodes.remove(key)?;
        if let Some(net_id) = node.network_id {
            if let Some(net) = self.networks.get_mut(&net_id) {
                net.node_positions.remove(key);
            }
        }
        Some(node)
    }

    pub fn remove_all_nodes(&mut self) -> usize {
        let count = self.nodes.len();
        self.nodes.clear();
        for net in self.networks.values_mut() {
            net.node_positions.clear();
        }
        count
    }

    pub fn configure_channel(
        &mut self,
        key: &NodePos,
        slot: usize,
        mode: ChannelMode,
        kind: ChannelType,
        priority: i32,
        batch: i32,
        delay: i32,
    ) -> Result<(), &'static str> {
        if slot >= CHANNELS_PER_NODE {
            return Err("channel slot must be 0..=8");
        }
        let node = self.nodes.get_mut(key).ok_or("no node at that position")?;
        let ch = &mut node.channels[slot];
        ch.enabled = true;
        ch.mode = mode;
        ch.kind = kind;
        ch.set_priority(priority);
        ch.batch_size = batch.max(1);
        ch.tick_delay = delay.max(1);
        Ok(())
    }

    pub fn install_upgrade(&mut self, key: &NodePos, upgrade_id: &str) -> Result<UpgradeTier, &'static str> {
        let node = self.nodes.get_mut(key).ok_or("no node at that position")?;
        node.upgrades.install(upgrade_id)?;
        Ok(node.upgrades.tier())
    }

    pub fn set_rack_bridge(
        &mut self,
        key: NodePos,
        left_name: &str,
        right_name: &str,
    ) -> Result<(), &'static str> {
        let left_id = *self
            .network_names
            .get(left_name)
            .ok_or("left network does not exist")?;
        let right_id = *self
            .network_names
            .get(right_name)
            .ok_or("right network does not exist")?;
        if left_id == right_id {
            return Err("left and right networks must differ");
        }
        let rack = self
            .racks
            .entry(key.clone())
            .or_insert_with(|| ServerRackLink::new(key));
        rack.left_network = Some(left_id);
        rack.right_network = Some(right_id);
        for row in &mut rack.rows {
            row.linked = true;
        }
        Ok(())
    }

    pub fn set_wrench_mode(&mut self, player: u128, mode: WrenchMode) {
        self.wrench_modes.insert(player, mode);
    }

    pub fn wrench_mode(&self, player: u128) -> WrenchMode {
        self.wrench_modes
            .get(&player)
            .copied()
            .unwrap_or(WrenchMode::Wrench)
    }

    pub fn cycle_wrench_mode(&mut self, player: u128) -> WrenchMode {
        let next = self.wrench_mode(player).next();
        self.wrench_modes.insert(player, next);
        next
    }

    pub fn copy_node_config(&mut self, player: u128, key: &NodePos) -> Result<(), &'static str> {
        let node = self.nodes.get(key).ok_or("no node at that position")?;
        self.clipboards.insert(
            player,
            NodeClipboard {
                channels: node.channels.clone(),
            },
        );
        Ok(())
    }

    pub fn paste_node_config(&mut self, player: u128, key: &NodePos) -> Result<(), &'static str> {
        let clip = self
            .clipboards
            .get(&player)
            .cloned()
            .ok_or("wrench clipboard is empty")?;
        let node = self.nodes.get_mut(key).ok_or("no node at that position")?;
        node.channels = clip.channels;
        Ok(())
    }

    pub fn toggle_admin(&mut self, player: u128) -> bool {
        if !self.admin_players.remove(&player) {
            self.admin_players.insert(player);
            true
        } else {
            false
        }
    }

    /// True if networks `a` and `b` are the same or linked via a server rack bridge.
    pub fn networks_connected(&self, a: u64, b: u64) -> bool {
        a == b || self.racks.values().any(|r| r.bridges_pair(a, b))
    }

    /// Plan all ready transfer jobs for `tick` across all networks.
    /// `signals` maps node position -> neighbor redstone signal strength (defaults to 0).
    pub fn plan_transfers(
        &self,
        tick: u64,
        signals: &BTreeMap<NodePos, i32>,
    ) -> Vec<TransferJob> {
        let mut jobs = Vec::new();
        for node in self.nodes.values() {
            let Some(src_net) = node.network_id else { continue };
            let src_tier = node.upgrades.tier();
            let src_dim = node.upgrades.has_dimensional();
            let signal = signals.get(&node.key).copied().unwrap_or(0);

            for (ch_idx, ch) in node.channels.iter().enumerate() {
                if !ch.enabled || ch.mode != ChannelMode::Export {
                    continue;
                }
                if !ch.redstone.allows(signal) {
                    continue;
                }
                if ch.kind == ChannelType::Chemical && !node.upgrades.has_chemical() {
                    continue;
                }
                if ch.kind == ChannelType::Source && !node.upgrades.has_source() {
                    continue;
                }
                if !ch.backoff.is_ready(tick, ch.effective_delay(src_tier)) {
                    continue;
                }

                let mut targets = Vec::new();
                for dst in self.nodes.values() {
                    if dst.id == node.id {
                        continue;
                    }
                    let Some(dst_net) = dst.network_id else { continue };
                    if !self.networks_connected(src_net, dst_net) {
                        continue;
                    }
                    // Cross-dimension requires dimensional upgrade on source or destination
                    if dst.key.dimension != node.key.dimension
                        && !src_dim
                        && !dst.upgrades.has_dimensional()
                    {
                        continue;
                    }
                    let dst_signal = signals.get(&dst.key).copied().unwrap_or(0);
                    for (dst_idx, dst_ch) in dst.channels.iter().enumerate() {
                        if !dst_ch.enabled
                            || dst_ch.mode != ChannelMode::Import
                            || dst_ch.kind != ch.kind
                        {
                            continue;
                        }
                        if !dst_ch.redstone.allows(dst_signal) {
                            continue;
                        }
                        targets.push(TargetCandidate {
                            node_id: dst.id,
                            pos: dst.key.pos,
                            dimension: dst.key.dimension.clone(),
                            priority: dst_ch.priority,
                            io_side: dst_ch.io_side,
                            channel_index: dst_idx,
                        });
                    }
                }
                if targets.is_empty() {
                    continue;
                }
                let ordered = order_targets(targets, node.key.pos, ch.distribution, ch.robin_index);
                jobs.push(TransferJob {
                    network_id: src_net,
                    src_key: node.key.clone(),
                    src_channel: ch_idx,
                    src_side: ch.io_side,
                    kind: ch.kind,
                    batch: ch.effective_batch(src_tier),
                    filters: ch.filters.clone(),
                    filter_mode: ch.filter_mode,
                    targets: ordered,
                });
            }
        }
        jobs
    }

    /// Record the outcome of an executed `TransferJob`, updating backoff, telemetry, and robin cursor.
    pub fn record_transfer_result(
        &mut self,
        tick: u64,
        network_id: u64,
        src_key: &NodePos,
        src_channel: usize,
        kind: ChannelType,
        moved: u64,
    ) {
        let succeeded = moved > 0;
        let backoff_enabled = self.backoff_enabled;
        let backoff_max = self.backoff_max_ticks;
        if let Some(node) = self.nodes.get_mut(src_key) {
            let tier = node.upgrades.tier();
            if let Some(ch) = node.channels.get_mut(src_channel) {
                ch.telemetry.attempts += 1;
                ch.telemetry.last_moved = moved;
                if succeeded {
                    ch.telemetry.successes += 1;
                    ch.telemetry.moved_total = ch.telemetry.moved_total.saturating_add(moved);
                    ch.robin_index = ch.robin_index.wrapping_add(1);
                }
                ch.backoff.record_attempt(
                    tick,
                    kind,
                    ch.tick_delay,
                    tier,
                    succeeded,
                    backoff_enabled,
                    backoff_max,
                );
            }
        }
        if succeeded {
            if let Some(net) = self.networks.get_mut(&network_id) {
                match kind {
                    ChannelType::Item => net.total_items_moved = net.total_items_moved.saturating_add(moved),
                    ChannelType::Fluid => net.total_fluids_moved = net.total_fluids_moved.saturating_add(moved),
                    ChannelType::Energy => net.total_energy_moved = net.total_energy_moved.saturating_add(moved),
                    _ => {}
                }
            }
        }
    }

    pub fn format_status(&self) -> String {
        let items: u64 = self.networks.values().map(|n| n.total_items_moved).sum();
        let fluids: u64 = self.networks.values().map(|n| n.total_fluids_moved).sum();
        let energy: u64 = self.networks.values().map(|n| n.total_energy_moved).sum();
        format!(
            "[LogisticsNetworks] networks={} nodes={} racks={} moved(items={}, fluids={}mB, energy={}FE)",
            self.networks.len(),
            self.nodes.len(),
            self.racks.len(),
            items,
            fluids,
            energy
        )
    }

    pub fn format_network_list(&self) -> String {
        if self.networks.is_empty() {
            return "[LogisticsNetworks] no networks yet".into();
        }
        let parts: Vec<String> = self
            .networks
            .values()
            .map(|n| {
                format!(
                    "{}({} nodes, {})",
                    n.name,
                    n.node_positions.len(),
                    format_hex_color(n.color)
                )
            })
            .collect();
        format!("[LogisticsNetworks] {}", parts.join(", "))
    }

    pub fn format_network_info(&self, name: &str) -> String {
        let Some(&id) = self.network_names.get(name) else {
            return format!("[LogisticsNetworks] unknown network: {name}");
        };
        let Some(net) = self.networks.get(&id) else {
            return format!("[LogisticsNetworks] unknown network: {name}");
        };
        let enabled_channels: usize = net
            .node_positions
            .iter()
            .filter_map(|p| self.nodes.get(p))
            .flat_map(|n| n.channels.iter())
            .filter(|c| c.enabled)
            .count();
        format!(
            "[LogisticsNetworks] {} id={} color={} nodes={} active_channels={} moved=({}/{}/{})",
            net.name,
            net.id,
            format_hex_color(net.color),
            net.node_positions.len(),
            enabled_channels,
            net.total_items_moved,
            net.total_fluids_moved,
            net.total_energy_moved
        )
    }
}
