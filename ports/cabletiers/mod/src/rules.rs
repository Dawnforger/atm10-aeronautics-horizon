//! Pure domain rules for Cable Tiers (zero Horizon types; unit-tested in `tests/logic`).
//!
//! All numeric defaults match `com.ultramega.cabletiers.common.DefaultConfig`,
//! `CableTiers`, `TieredAutocrafterBlockEntity`, `TieredInterfaceBlockEntity`,
//! and `AbstractTieredDiskInterfaceBlockEntity` from Cable Tiers `1.21.1-0.6.15`.

use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "cabletiers";

/// Total number of blocks declared by Cable Tiers (6 colorable types * 4 tiers * 16 colors + 4 interfaces).
pub const TOTAL_BLOCKS: usize = 388;

/// Number of storage disk slots in every tiered Disk Interface (`AMOUNT_OF_DISKS`).
pub const DISK_INTERFACE_SLOTS: usize = 6;

/// Base Refined Storage interface transfer limit per resource key (1 stack of items).
pub const BASE_INTERFACE_ITEM_QUOTA: u64 = 64;

/// Maximum number of speed upgrades accepted in a standard RS/CT upgrade container.
pub const MAX_SPEED_UPGRADES: u32 = 4;

/// Cable Tiers progression levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tier {
    Elite,
    Ultra,
    Mega,
    Creative,
}

impl Tier {
    pub const ALL: [Tier; 4] = [Tier::Elite, Tier::Ultra, Tier::Mega, Tier::Creative];

    pub fn as_str(self) -> &'static str {
        match self {
            Tier::Elite => "elite",
            Tier::Ultra => "ultra",
            Tier::Mega => "mega",
            Tier::Creative => "creative",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "elite" => Some(Tier::Elite),
            "ultra" => Some(Tier::Ultra),
            "mega" => Some(Tier::Mega),
            "creative" => Some(Tier::Creative),
            _ => None,
        }
    }

    /// Number of filter/pattern slots (`CableTiers.filterSlotsCount`).
    pub const fn filter_slots_count(self) -> usize {
        match self {
            Tier::Elite => 18,
            Tier::Ultra => 36,
            Tier::Mega | Tier::Creative => 54,
        }
    }

    /// Number of input/output slots for Interface (`CableTiers.interfaceSlotsCount`).
    pub const fn interface_slots_count(self) -> usize {
        match self {
            Tier::Elite => 18,
            Tier::Ultra | Tier::Mega | Tier::Creative => 27,
        }
    }

    /// Player inventory Y offset in the upstream GUI (`CableTiers.playerInventoryY`).
    pub const fn player_inventory_y(self) -> i32 {
        match self {
            Tier::Elite => 73,
            Tier::Ultra => 109,
            Tier::Mega | Tier::Creative => 145,
        }
    }
}

/// The 7 cable/machine families added by Cable Tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CableType {
    Importer,
    Exporter,
    Destructor,
    Constructor,
    DiskInterface,
    Autocrafter,
    Interface,
}

impl CableType {
    pub const ALL: [CableType; 7] = [
        CableType::Importer,
        CableType::Exporter,
        CableType::Destructor,
        CableType::Constructor,
        CableType::DiskInterface,
        CableType::Autocrafter,
        CableType::Interface,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            CableType::Importer => "importer",
            CableType::Exporter => "exporter",
            CableType::Destructor => "destructor",
            CableType::Constructor => "constructor",
            CableType::DiskInterface => "disk_interface",
            CableType::Autocrafter => "autocrafter",
            CableType::Interface => "interface",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "importer" => Some(CableType::Importer),
            "exporter" => Some(CableType::Exporter),
            "destructor" => Some(CableType::Destructor),
            "constructor" => Some(CableType::Constructor),
            "disk_interface" | "disk-interface" | "diskinterface" => Some(CableType::DiskInterface),
            "autocrafter" => Some(CableType::Autocrafter),
            "interface" => Some(CableType::Interface),
            _ => None,
        }
    }

    /// Default dye color (which omits the `<color>_` prefix in registry IDs), or `None` if uncolorable.
    pub const fn default_color(self) -> Option<Color> {
        match self {
            CableType::Importer
            | CableType::Exporter
            | CableType::Destructor
            | CableType::Constructor => Some(Color::Gray),
            CableType::DiskInterface | CableType::Autocrafter => Some(Color::LightBlue),
            CableType::Interface => None,
        }
    }

    pub const fn supports_color(self) -> bool {
        self.default_color().is_some()
    }

    pub const fn has_active_property(self) -> bool {
        matches!(
            self,
            CableType::Autocrafter
                | CableType::Constructor
                | CableType::Destructor
                | CableType::Interface
        )
    }

    pub const fn has_direction_property(self) -> bool {
        matches!(
            self,
            CableType::Autocrafter
                | CableType::Constructor
                | CableType::Destructor
                | CableType::Importer
                | CableType::Exporter
        )
    }
}

/// The 16 Minecraft dye colors supported by colorable Cable Tiers blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Color {
    White,
    Orange,
    Magenta,
    LightBlue,
    Yellow,
    Lime,
    Pink,
    Gray,
    LightGray,
    Cyan,
    Purple,
    Blue,
    Brown,
    Green,
    Red,
    Black,
}

impl Color {
    pub const ALL: [Color; 16] = [
        Color::White,
        Color::Orange,
        Color::Magenta,
        Color::LightBlue,
        Color::Yellow,
        Color::Lime,
        Color::Pink,
        Color::Gray,
        Color::LightGray,
        Color::Cyan,
        Color::Purple,
        Color::Blue,
        Color::Brown,
        Color::Green,
        Color::Red,
        Color::Black,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Color::White => "white",
            Color::Orange => "orange",
            Color::Magenta => "magenta",
            Color::LightBlue => "light_blue",
            Color::Yellow => "yellow",
            Color::Lime => "lime",
            Color::Pink => "pink",
            Color::Gray => "gray",
            Color::LightGray => "light_gray",
            Color::Cyan => "cyan",
            Color::Purple => "purple",
            Color::Blue => "blue",
            Color::Brown => "brown",
            Color::Green => "green",
            Color::Red => "red",
            Color::Black => "black",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        let low = s.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|c| c.as_str() == low)
    }

    /// Map a vanilla dye item ID (e.g. `"minecraft:red_dye"`) to its [`Color`].
    pub fn from_dye_item(item_id: &str) -> Option<Self> {
        let path = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
        let color_name = path.strip_suffix("_dye")?;
        Self::parse(color_name)
    }
}

/// Cardinal block facing directions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Direction {
    North,
    South,
    East,
    West,
    Up,
    Down,
}

impl Direction {
    pub const ALL: [Direction; 6] = [
        Direction::North,
        Direction::South,
        Direction::East,
        Direction::West,
        Direction::Up,
        Direction::Down,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Direction::North => "north",
            Direction::South => "south",
            Direction::East => "east",
            Direction::West => "west",
            Direction::Up => "up",
            Direction::Down => "down",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "north" => Some(Direction::North),
            "south" => Some(Direction::South),
            "east" => Some(Direction::East),
            "west" => Some(Direction::West),
            "up" => Some(Direction::Up),
            "down" => Some(Direction::Down),
            _ => None,
        }
    }

    pub const fn offset(self) -> [i32; 3] {
        match self {
            Direction::North => [0, 0, -1],
            Direction::South => [0, 0, 1],
            Direction::East => [1, 0, 0],
            Direction::West => [-1, 0, 0],
            Direction::Up => [0, 1, 0],
            Direction::Down => [0, -1, 0],
        }
    }

    pub const fn opposite(self) -> Self {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
        }
    }

    pub fn step(self, pos: [i32; 3]) -> [i32; 3] {
        let [dx, dy, dz] = self.offset();
        [pos[0] + dx, pos[1] + dy, pos[2] + dz]
    }
}

/// Autocrafter import behavior (`com.ultramega.cabletiers.common.autocrafting.autocrafter.ImportMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImportMode {
    DontImport,
    ImportEverything,
    ImportPatternOutputs,
    ImportRequestedResources,
    ImportRequestedResourcesDeep,
}

impl ImportMode {
    pub const ALL: [ImportMode; 5] = [
        ImportMode::DontImport,
        ImportMode::ImportEverything,
        ImportMode::ImportPatternOutputs,
        ImportMode::ImportRequestedResources,
        ImportMode::ImportRequestedResourcesDeep,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ImportMode::DontImport => "dont_import",
            ImportMode::ImportEverything => "import_everything",
            ImportMode::ImportPatternOutputs => "import_pattern_outputs",
            ImportMode::ImportRequestedResources => "import_requested_resources",
            ImportMode::ImportRequestedResourcesDeep => "import_requested_resources_deep",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dont_import" => Some(ImportMode::DontImport),
            "import_everything" => Some(ImportMode::ImportEverything),
            "import_pattern_outputs" => Some(ImportMode::ImportPatternOutputs),
            "import_requested_resources" => Some(ImportMode::ImportRequestedResources),
            "import_requested_resources_deep" => Some(ImportMode::ImportRequestedResourcesDeep),
            _ => None,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            ImportMode::DontImport => ImportMode::ImportEverything,
            ImportMode::ImportEverything => ImportMode::ImportPatternOutputs,
            ImportMode::ImportPatternOutputs => ImportMode::ImportRequestedResources,
            ImportMode::ImportRequestedResources => ImportMode::ImportRequestedResourcesDeep,
            ImportMode::ImportRequestedResourcesDeep => ImportMode::DontImport,
        }
    }

    /// Evaluate whether an output resource should be imported back into the network.
    pub fn should_import(
        self,
        is_pattern_output: bool,
        is_requested_direct: bool,
        is_requested_subingredient: bool,
    ) -> bool {
        match self {
            ImportMode::DontImport => false,
            ImportMode::ImportEverything => true,
            ImportMode::ImportPatternOutputs => is_pattern_output,
            ImportMode::ImportRequestedResources => is_requested_direct,
            ImportMode::ImportRequestedResourcesDeep => {
                is_requested_direct || is_requested_subingredient
            }
        }
    }
}

/// Filter list mode (matches Refined Storage `FilterMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FilterMode {
    Blocklist,
    Allowlist,
}

impl FilterMode {
    pub fn as_str(self) -> &'static str {
        match self {
            FilterMode::Blocklist => "blocklist",
            FilterMode::Allowlist => "allowlist",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "blocklist" | "blacklist" | "block" => Some(FilterMode::Blocklist),
            "allowlist" | "whitelist" | "allow" => Some(FilterMode::Allowlist),
            _ => None,
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            FilterMode::Blocklist => FilterMode::Allowlist,
            FilterMode::Allowlist => FilterMode::Blocklist,
        }
    }
}

/// Export scheduling mode (matches Refined Storage `SchedulingModeType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SchedulingMode {
    Default,
    RoundRobin,
    Random,
}

impl SchedulingMode {
    pub fn as_str(self) -> &'static str {
        match self {
            SchedulingMode::Default => "default",
            SchedulingMode::RoundRobin => "round_robin",
            SchedulingMode::Random => "random",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "default" => Some(SchedulingMode::Default),
            "round_robin" | "roundrobin" => Some(SchedulingMode::RoundRobin),
            "random" => Some(SchedulingMode::Random),
            _ => None,
        }
    }

    pub const fn next(self) -> Self {
        match self {
            SchedulingMode::Default => SchedulingMode::RoundRobin,
            SchedulingMode::RoundRobin => SchedulingMode::Random,
            SchedulingMode::Random => SchedulingMode::Default,
        }
    }
}

/// Exact `DefaultConfig.USAGE_MAP` energy usage (FE/tick).
pub const fn energy_usage(tier: Tier, cable_type: CableType) -> u64 {
    match tier {
        Tier::Creative => 0,
        Tier::Elite => match cable_type {
            CableType::Importer | CableType::Exporter => 4,
            CableType::Destructor
            | CableType::Constructor
            | CableType::Autocrafter
            | CableType::Interface => 5,
            CableType::DiskInterface => 7,
        },
        Tier::Ultra => match cable_type {
            CableType::Importer | CableType::Exporter => 8,
            CableType::Destructor
            | CableType::Constructor
            | CableType::Autocrafter
            | CableType::Interface => 9,
            CableType::DiskInterface => 11,
        },
        Tier::Mega => match cable_type {
            CableType::Importer | CableType::Exporter => 16,
            CableType::Destructor
            | CableType::Constructor
            | CableType::Autocrafter
            | CableType::Interface => 17,
            CableType::DiskInterface => 19,
        },
    }
}

/// Exact `DefaultConfig.SPEED_MAP` speed multiplier.
pub const fn speed(tier: Tier, cable_type: CableType) -> u32 {
    match (tier, cable_type) {
        (_, CableType::DiskInterface | CableType::Interface) => 0,
        (Tier::Elite, _) => 2,
        (Tier::Ultra, _) => 5,
        (Tier::Mega, _) => 8,
        (Tier::Creative, CableType::Autocrafter) => 100,
        (Tier::Creative, _) => 15_000,
    }
}

/// Exact `DefaultConfig.STACK_UPGRADE_MAP` flag.
///
/// Note: upstream omits `CREATIVE` from `STACK_UPGRADE_MAP` because its 15,000 speed already moves
/// full stacks instantaneously; we expose `true` for creative transfer cables as effective behavior.
pub const fn has_stack_upgrade_integrated(tier: Tier, cable_type: CableType) -> bool {
    matches!(
        (tier, cable_type),
        (
            Tier::Ultra | Tier::Mega | Tier::Creative,
            CableType::Importer
                | CableType::Exporter
                | CableType::Constructor
                | CableType::DiskInterface
        )
    )
}

/// Exact `DefaultConfig.TRANSFER_QUOTA_MULTIPLIER_MAP` multiplier for tiered Interfaces.
pub const fn transfer_quota_multiplier(tier: Tier) -> u64 {
    match tier {
        Tier::Elite => 50,
        Tier::Ultra => 100,
        Tier::Mega => 200,
        Tier::Creative => i64::MAX as u64,
    }
}

/// Exact `TieredInterfaceBlockEntity.getTransferQuota` calculation.
pub const fn interface_transfer_quota(tier: Tier, base_export_limit: u64) -> u64 {
    let mult = transfer_quota_multiplier(tier);
    if mult == i64::MAX as u64 {
        return i64::MAX as u64;
    }
    base_export_limit.saturating_mul(mult)
}

/// Exact `TieredAutocrafterBlockEntity.getTickRate(speedUpgrades, tier)`.
pub fn autocrafter_tick_rate(speed_upgrades: u32, tier: Tier) -> u32 {
    let base = match speed_upgrades {
        0 => 10,
        1 => 8,
        2 => 6,
        3 => 4,
        4 => 2,
        _ => 0,
    };
    let s = speed(tier, CableType::Autocrafter).max(1);
    base / s
}

/// Effective items moved per transfer operation cycle for Importer/Exporter/Interface.
pub fn effective_items_per_cycle(
    tier: Tier,
    cable_type: CableType,
    speed_upgrades: u32,
    stack_upgrade_installed: bool,
) -> u64 {
    match cable_type {
        CableType::Interface => interface_transfer_quota(tier, BASE_INTERFACE_ITEM_QUOTA),
        CableType::Autocrafter => 1,
        CableType::DiskInterface => {
            let stack = if has_stack_upgrade_integrated(tier, cable_type) || stack_upgrade_installed {
                64
            } else {
                1
            };
            stack * (1 + speed_upgrades.min(MAX_SPEED_UPGRADES) as u64)
        }
        _ => {
            let s = speed(tier, cable_type) as u64;
            let has_stack =
                has_stack_upgrade_integrated(tier, cable_type) || stack_upgrade_installed;
            let base: u64 = if has_stack { 64 } else { 1 };
            let upgrade_mult = 1 + speed_upgrades.min(MAX_SPEED_UPGRADES) as u64;
            base.saturating_mul(s).saturating_mul(upgrade_mult)
        }
    }
}

/// Effective server ticks between operations for a node.
pub fn effective_tick_interval(tier: Tier, cable_type: CableType, speed_upgrades: u32) -> u32 {
    match cable_type {
        CableType::Autocrafter => autocrafter_tick_rate(speed_upgrades, tier).max(1),
        _ => {
            let base = 10u32.saturating_sub(speed_upgrades.min(MAX_SPEED_UPGRADES) * 2).max(2);
            match tier {
                Tier::Creative => 1,
                Tier::Mega => (base / 2).max(1),
                Tier::Ultra => (base * 2 / 3).max(1),
                Tier::Elite => base,
            }
        }
    }
}

/// Returns true if `id` is a valid Horizon resource identifier segment (no `/`).
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Returns true if `id` is a valid Minecraft resource location (allows `/` in the path, e.g. `c:ingots/iron`).
pub fn is_valid_resource_id(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    let (ns, path) = match id.split_once(':') {
        Some((ns, p)) => (ns, p),
        None => ("minecraft", id),
    };
    !ns.is_empty()
        && !path.is_empty()
        && !path.starts_with('/')
        && !path.ends_with('/')
        && !path.contains("//")
        && !path.contains(':')
        && ns.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.')
        })
        && path.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b'/')
        })
}

/// Build the registry path (without `cabletiers:` namespace) for `(tier, cable_type, color)`.
pub fn block_path(tier: Tier, cable_type: CableType, color: Option<Color>) -> String {
    match cable_type.default_color() {
        None => format!("{}_{}", tier.as_str(), cable_type.as_str()),
        Some(default) => match color {
            Some(c) if c != default => {
                format!("{}_{}_{}", c.as_str(), tier.as_str(), cable_type.as_str())
            }
            _ => format!("{}_{}", tier.as_str(), cable_type.as_str()),
        },
    }
}

/// Build the full namespaced block ID (`cabletiers:<path>`).
pub fn block_id(tier: Tier, cable_type: CableType, color: Option<Color>) -> String {
    format!("{MOD_ID}:{}", block_path(tier, cable_type, color))
}

/// Parse a full (`cabletiers:...`) or bare block ID back into `(Tier, CableType, Option<Color>)`.
pub fn parse_block_id(id: &str) -> Option<(Tier, CableType, Option<Color>)> {
    let path = match id.split_once(':') {
        Some((ns, p)) if ns == MOD_ID => p,
        Some(_) => return None,
        None => id,
    };

    // Match longest CableType suffix first so `disk_interface` beats `interface`.
    let mut matched_type = None;
    let mut prefix = "";
    for ctype in [
        CableType::DiskInterface,
        CableType::Autocrafter,
        CableType::Constructor,
        CableType::Destructor,
        CableType::Importer,
        CableType::Exporter,
        CableType::Interface,
    ] {
        let suffix = format!("_{}", ctype.as_str());
        if let Some(p) = path.strip_suffix(&suffix) {
            matched_type = Some(ctype);
            prefix = p;
            break;
        }
    }
    let ctype = matched_type?;

    // Uncolored form: `<tier>`
    if let Some(tier) = Tier::parse(prefix) {
        return Some((tier, ctype, ctype.default_color()));
    }

    // Colored form: `<color>_<tier>` (only allowed for colorable types and non-default color)
    let default = ctype.default_color()?;
    for tier in Tier::ALL {
        let suffix = format!("_{}", tier.as_str());
        if let Some(color_str) = prefix.strip_suffix(&suffix)
            && let Some(color) = Color::parse(color_str)
            && color != default
        {
            return Some((tier, ctype, Some(color)));
        }
    }
    None
}

/// Compute the recolored full block ID when dye `dye_item_id` is applied to `current_block_id`.
///
/// Returns `None` if the block isn't colorable, the item isn't a dye, or it's already that color.
pub fn recolored_block_id(current_block_id: &str, dye_item_id: &str) -> Option<String> {
    let (tier, ctype, current_color) = parse_block_id(current_block_id)?;
    if !ctype.supports_color() {
        return None;
    }
    let target_color = Color::from_dye_item(dye_item_id)?;
    if current_color == Some(target_color) {
        return None;
    }
    Some(block_id(tier, ctype, Some(target_color)))
}

/// Enumerate all 388 Cable Tiers block paths.
pub fn all_block_paths() -> Vec<String> {
    let mut out = Vec::with_capacity(TOTAL_BLOCKS);
    for ctype in CableType::ALL {
        for tier in Tier::ALL {
            match ctype.default_color() {
                None => out.push(block_path(tier, ctype, None)),
                Some(default) => {
                    out.push(block_path(tier, ctype, Some(default)));
                    for color in Color::ALL {
                        if color != default {
                            out.push(block_path(tier, ctype, Some(color)));
                        }
                    }
                }
            }
        }
    }
    out
}

/// An entry in Cable Tiers' `AdvancedFilter` (item ID or `#namespace:tag`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FilterEntry {
    Item(String),
    Tag(String),
}

impl FilterEntry {
    pub fn parse(raw: &str) -> Option<Self> {
        let s = raw.trim();
        if s.is_empty() {
            return None;
        }
        if let Some(tag) = s.strip_prefix('#') {
            if is_valid_resource_id(tag) {
                Some(FilterEntry::Tag(tag.to_owned()))
            } else {
                None
            }
        } else if is_valid_resource_id(s) {
            Some(FilterEntry::Item(s.to_owned()))
        } else {
            None
        }
    }

    pub fn display(&self) -> String {
        match self {
            FilterEntry::Item(id) => id.clone(),
            FilterEntry::Tag(tag) => format!("#{tag}"),
        }
    }
}

/// Advanced tag-capable filter supporting allowlist/blocklist and fuzzy matching.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdvancedFilter {
    pub max_slots: usize,
    pub mode: FilterMode,
    pub fuzzy: bool,
    pub entries: Vec<FilterEntry>,
}

impl AdvancedFilter {
    pub fn new(tier: Tier) -> Self {
        Self {
            max_slots: tier.filter_slots_count(),
            mode: FilterMode::Allowlist,
            fuzzy: false,
            entries: Vec::new(),
        }
    }

    /// Add an entry if capacity permits and not already present.
    pub fn add(&mut self, entry: FilterEntry) -> bool {
        if self.entries.contains(&entry) {
            return false;
        }
        if self.entries.len() >= self.max_slots {
            return false;
        }
        self.entries.push(entry);
        true
    }

    pub fn remove(&mut self, entry: &FilterEntry) -> bool {
        if let Some(idx) = self.entries.iter().position(|e| e == entry) {
            self.entries.remove(idx);
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Check if `item_id` (carrying `item_tags`) passes this filter.
    pub fn matches(&self, item_id: &str, item_tags: &BTreeSet<String>) -> bool {
        let hit = self.entries.iter().any(|entry| match entry {
            FilterEntry::Item(id) => {
                if self.fuzzy {
                    id == item_id || item_id.ends_with(&format!(":{id}"))
                } else {
                    id == item_id
                }
            }
            FilterEntry::Tag(tag) => item_tags.contains(tag),
        });
        match self.mode {
            FilterMode::Allowlist => self.entries.is_empty() || hit,
            FilterMode::Blocklist => !hit,
        }
    }

    /// Select the next index from a non-empty slot list using `scheduling`.
    pub fn pick_index(&self, len: usize, scheduling: SchedulingMode, cursor: &mut usize, seed: &mut u64) -> Option<usize> {
        if len == 0 {
            return None;
        }
        match scheduling {
            SchedulingMode::Default => Some(0),
            SchedulingMode::RoundRobin => {
                let idx = *cursor % len;
                *cursor = (*cursor + 1) % len;
                Some(idx)
            }
            SchedulingMode::Random => {
                // Deterministic xorshift64*
                let mut x = if *seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { *seed };
                x ^= x >> 12;
                x ^= x << 25;
                x ^= x >> 27;
                *seed = x;
                Some((x.wrapping_mul(0x2545_F491_4F6C_DD1D) as usize) % len)
            }
        }
    }
}

/// Per-slot sided input direction override for processing patterns (`sidedinput` package).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SidedInputConfig {
    pub overrides: BTreeMap<usize, Direction>,
}

impl SidedInputConfig {
    pub fn set(&mut self, slot: usize, dir: Option<Direction>) {
        match dir {
            Some(d) => {
                self.overrides.insert(slot, d);
            }
            None => {
                self.overrides.remove(&slot);
            }
        }
    }

    pub fn resolve(&self, slot: usize, default_dir: Direction) -> Direction {
        self.overrides.get(&slot).copied().unwrap_or(default_dir)
    }
}

/// Runtime state of a placed Cable Tiers block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeState {
    pub tier: Tier,
    pub cable_type: CableType,
    pub color: Option<Color>,
    pub facing: Direction,
    pub active: bool,
    pub filter: AdvancedFilter,
    pub scheduling_mode: SchedulingMode,
    pub import_mode: ImportMode,
    pub locked: bool,
    pub speed_upgrades: u32,
    pub stack_upgrade_installed: bool,
    pub sided_inputs: SidedInputConfig,
    pub tick_counter: u32,
    pub rr_cursor: usize,
    pub rng_seed: u64,
    pub total_transferred: u64,
}

impl NodeState {
    pub fn new(tier: Tier, cable_type: CableType, color: Option<Color>, facing: Direction) -> Self {
        let mut filter = AdvancedFilter::new(tier);
        // Upstream importers & destructors default to Blocklist (import/break everything unless filtered)
        if matches!(cable_type, CableType::Importer | CableType::Destructor) {
            filter.mode = FilterMode::Blocklist;
        }
        Self {
            tier,
            cable_type,
            color,
            facing,
            active: true,
            filter,
            scheduling_mode: SchedulingMode::Default,
            import_mode: ImportMode::ImportEverything,
            locked: false,
            speed_upgrades: 0,
            stack_upgrade_installed: false,
            sided_inputs: SidedInputConfig::default(),
            tick_counter: 0,
            rr_cursor: 0,
            rng_seed: 0xCABE_1E25_0615,
            total_transferred: 0,
        }
    }

    pub fn block_id(&self) -> String {
        block_id(self.tier, self.cable_type, self.color)
    }

    pub fn items_per_cycle(&self) -> u64 {
        effective_items_per_cycle(
            self.tier,
            self.cable_type,
            self.speed_upgrades,
            self.stack_upgrade_installed,
        )
    }

    pub fn tick_interval(&self) -> u32 {
        effective_tick_interval(self.tier, self.cable_type, self.speed_upgrades)
    }

    /// Advance the node's tick counter; returns `true` when it should execute a cycle.
    pub fn step_tick(&mut self) -> bool {
        if !self.active || self.locked {
            return false;
        }
        let interval = self.tick_interval();
        self.tick_counter += 1;
        if self.tick_counter >= interval {
            self.tick_counter = 0;
            true
        } else {
            false
        }
    }

    /// Cycle the primary mode of this cable type (used on sneak + right-click).
    pub fn cycle_mode(&mut self) -> String {
        match self.cable_type {
            CableType::Autocrafter => {
                self.import_mode = self.import_mode.next();
                format!("import_mode={}", self.import_mode.as_str())
            }
            CableType::Exporter => {
                self.scheduling_mode = self.scheduling_mode.next();
                format!("scheduling_mode={}", self.scheduling_mode.as_str())
            }
            CableType::Importer | CableType::Destructor => {
                self.filter.mode = self.filter.mode.toggle();
                format!("filter_mode={}", self.filter.mode.as_str())
            }
            CableType::Constructor | CableType::DiskInterface | CableType::Interface => {
                self.active = !self.active;
                format!("active={}", self.active)
            }
        }
    }

    /// Human-readable status readout for right-click inspect and `/cabletiers`.
    pub fn summary(&self, pos: [i32; 3]) -> String {
        let energy = energy_usage(self.tier, self.cable_type);
        let stack = has_stack_upgrade_integrated(self.tier, self.cable_type)
            || self.stack_upgrade_installed;
        let extra = match self.cable_type {
            CableType::Autocrafter => format!(
                "patterns={} rate={}t import_mode={}",
                self.tier.filter_slots_count(),
                autocrafter_tick_rate(self.speed_upgrades, self.tier),
                self.import_mode.as_str(),
            ),
            CableType::Interface => format!(
                "slots={} quota={}x ({})",
                self.tier.interface_slots_count(),
                transfer_quota_multiplier(self.tier),
                interface_transfer_quota(self.tier, BASE_INTERFACE_ITEM_QUOTA),
            ),
            CableType::DiskInterface => {
                format!("disks={} filters={}", DISK_INTERFACE_SLOTS, self.tier.filter_slots_count())
            }
            CableType::Exporter => format!(
                "filters={} speed={}x sched={} mode={}",
                self.tier.filter_slots_count(),
                speed(self.tier, self.cable_type),
                self.scheduling_mode.as_str(),
                self.filter.mode.as_str(),
            ),
            _ => format!(
                "filters={} speed={}x mode={}",
                self.tier.filter_slots_count(),
                speed(self.tier, self.cable_type),
                self.filter.mode.as_str(),
            ),
        };
        format!(
            "[Cable Tiers] {} @ ({},{},{}) active={} dir={} {}FE/t stack={} upg={} moved={} | {}",
            self.block_id(),
            pos[0],
            pos[1],
            pos[2],
            self.active,
            self.facing.as_str(),
            energy,
            stack,
            self.speed_upgrades,
            self.total_transferred,
            extra,
        )
    }
}
