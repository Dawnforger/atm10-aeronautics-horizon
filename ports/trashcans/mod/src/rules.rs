//! Pure domain rules for Trash Cans (zero Horizon types; unit-tested in `tests/logic`).
//!
//! Matches SuperMartijn642's Trash Cans 1.1.2 semantics:
//! - 4 trash can variants: Item, Liquid (Fluid), Energy, and Ultimate (all three).
//! - 9-slot item filter and 9-slot fluid filter, each defaulting to Blacklist mode.
//! - Deleted-item history capped at 6 entries; inserting a stack matching the head entry
//!   (same item id and components key) merges into it up to `max_stack` before pushing a new head.
//! - Energy transfer limit defaults to 10,000 FE/t, unlimited by default (`use_energy_limit = false`),
//!   clamped to `1..=10_000_000` FE/t, with step adjustments validated to `1..=100_000` FE/t.
//! - Config defaults: `retrieve_deleted_items = true`, `allow_voiding_nuclear_waste = false`.

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "trashcans";

/// Block / block-entity identifiers.
pub const BLOCK_ITEM: &str = "trashcans:item_trash_can";
pub const BLOCK_LIQUID: &str = "trashcans:liquid_trash_can";
pub const BLOCK_ENERGY: &str = "trashcans:energy_trash_can";
pub const BLOCK_ULTIMATE: &str = "trashcans:ultimate_trash_can";

pub const ALL_BLOCKS: [&str; 4] = [BLOCK_ITEM, BLOCK_LIQUID, BLOCK_ENERGY, BLOCK_ULTIMATE];

/// Number of slots in both the item filter and fluid filter.
pub const FILTER_SLOTS: usize = 9;

/// Maximum number of deleted item entries kept in history.
pub const MAX_DELETED_ITEMS: usize = 6;

/// Energy transfer limit bounds matching `TrashCanBlockEntity`.
pub const DEFAULT_ENERGY_LIMIT: u32 = 10_000;
pub const MIN_ENERGY_LIMIT: u32 = 1;
pub const MAX_ENERGY_LIMIT: u32 = 10_000_000;

/// Unlimited energy insertion cap matching `Integer.MAX_VALUE` in Java.
pub const UNLIMITED_ENERGY_INSERTION: u32 = i32::MAX as u32;

/// Maximum magnitude of a single energy limit step adjustment (`PacketChangeEnergyLimit.verify`).
pub const MAX_ENERGY_STEP_DELTA: u32 = 100_000;

/// Block physical properties matching `TrashCanBlock`.
pub const BLOCK_HARDNESS: f32 = 1.5;
pub const BLOCK_EXPLOSION_RESISTANCE: f32 = 6.0;

/// Three-box trash can silhouette in block units (`base`, `lid`, `upper_lid`).
pub const SHAPE_BOXES: [[f64; 6]; 3] = [
    [0.1875, 0.0, 0.1875, 0.8125, 0.75, 0.8125],
    [0.125, 0.75, 0.125, 0.875, 0.8125, 0.875],
    [0.1875, 0.78125, 0.1875, 0.8125, 0.84375, 0.8125],
];

/// NBT compound keys (matching original Trash Cans where applicable).
pub const NBT_ITEM_FILTER: &str = "itemFilter";
pub const NBT_ITEM_WHITELIST: &str = "itemFilterWhitelist";
pub const NBT_DELETED_ITEMS: &str = "deletedItems";
pub const NBT_FLUID_FILTER: &str = "liquidFilter";
pub const NBT_FLUID_WHITELIST: &str = "liquidFilterWhitelist";
pub const NBT_ENERGY_LIMIT: &str = "energyLimit";
pub const NBT_USE_ENERGY_LIMIT: &str = "useEnergyLimit";
pub const NBT_ITEMS_VOIDED: &str = "itemsVoided";
pub const NBT_FLUIDS_VOIDED_MB: &str = "fluidsVoidedMb";
pub const NBT_ENERGY_VOIDED_FE: &str = "energyVoidedFe";

/// Radioactive Mekanism fluids/chemicals blocked when `allow_voiding_nuclear_waste` is false.
pub const RADIOACTIVE_FLUID_IDS: [&str; 4] = [
    "mekanism:nuclear_waste",
    "mekanism:spent_nuclear_waste",
    "mekanism:plutonium",
    "mekanism:polonium",
];

/// Check whether a string is a valid namespaced/bare lowercase Horizon identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Normalize a resource id: returns `None` if empty or invalid, otherwise trims whitespace.
pub fn normalize_id(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if is_valid_id(trimmed) {
        Some(trimmed.to_owned())
    } else {
        None
    }
}

/// Variant of trash can block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrashCanKind {
    Item,
    Liquid,
    Energy,
    Ultimate,
}

impl TrashCanKind {
    pub const ALL: [TrashCanKind; 4] = [Self::Item, Self::Liquid, Self::Energy, Self::Ultimate];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Item => BLOCK_ITEM,
            Self::Liquid => BLOCK_LIQUID,
            Self::Energy => BLOCK_ENERGY,
            Self::Ultimate => BLOCK_ULTIMATE,
        }
    }

    pub const fn short_id(self) -> &'static str {
        match self {
            Self::Item => "item_trash_can",
            Self::Liquid => "liquid_trash_can",
            Self::Energy => "energy_trash_can",
            Self::Ultimate => "ultimate_trash_can",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Item => "Item Trash Can",
            Self::Liquid => "Fluid Trash Can",
            Self::Energy => "Energy Trash Can",
            Self::Ultimate => "Ultimate Trash Can",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            BLOCK_ITEM | "item_trash_can" => Some(Self::Item),
            BLOCK_LIQUID | "liquid_trash_can" => Some(Self::Liquid),
            BLOCK_ENERGY | "energy_trash_can" => Some(Self::Energy),
            BLOCK_ULTIMATE | "ultimate_trash_can" => Some(Self::Ultimate),
            _ => None,
        }
    }

    pub const fn handles_items(self) -> bool {
        matches!(self, Self::Item | Self::Ultimate)
    }

    pub const fn handles_fluids(self) -> bool {
        matches!(self, Self::Liquid | Self::Ultimate)
    }

    pub const fn handles_energy(self) -> bool {
        matches!(self, Self::Energy | Self::Ultimate)
    }

    /// True if this block ticks on the server to drain held fluid/energy items.
    pub const fn ticks_server(self) -> bool {
        self.handles_fluids() || self.handles_energy()
    }
}

/// 9-slot whitelist/blacklist filter list matching `TrashCanBlockEntity`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterList {
    slots: [Option<String>; FILTER_SLOTS],
    pub whitelist: bool,
}

impl Default for FilterList {
    fn default() -> Self {
        Self {
            slots: std::array::from_fn(|_| None),
            whitelist: false,
        }
    }
}

impl FilterList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_slot(&self, slot: usize) -> Option<&str> {
        self.slots.get(slot)?.as_deref()
    }

    pub fn set_slot(&mut self, slot: usize, id: Option<String>) -> Result<(), &'static str> {
        if slot >= FILTER_SLOTS {
            return Err("filter slot must be in 0..=8");
        }
        let cleaned = match id {
            Some(raw) => {
                let norm = normalize_id(&raw).ok_or("invalid identifier")?;
                Some(norm)
            }
            None => None,
        };
        self.slots[slot] = cleaned;
        Ok(())
    }

    pub fn clear_slot(&mut self, slot: usize) -> Result<(), &'static str> {
        self.set_slot(slot, None)
    }

    pub fn clear_all(&mut self) {
        for slot in &mut self.slots {
            *slot = None;
        }
    }

    pub fn toggle_whitelist(&mut self) -> bool {
        self.whitelist = !self.whitelist;
        self.whitelist
    }

    pub fn mode_label(&self) -> &'static str {
        if self.whitelist {
            "Whitelist"
        } else {
            "Blacklist"
        }
    }

    pub fn filled_entries(&self) -> Vec<(usize, &str)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.as_deref().map(|id| (i, id)))
            .collect()
    }

    /// Returns `true` when `id` is accepted by the filter.
    /// Empty ids are rejected.
    /// Matches original Java:
    /// - If any non-empty slot equals `id`: return `self.whitelist`.
    /// - Otherwise: return `!self.whitelist`.
    pub fn matches(&self, id: &str) -> bool {
        if id.is_empty() {
            return false;
        }
        for slot in self.slots.iter().flatten() {
            if slot == id {
                return self.whitelist;
            }
        }
        !self.whitelist
    }

    /// Encode all 9 slots into a deterministic line-delimited string for NBT storage.
    pub fn encode(&self) -> String {
        self.slots
            .iter()
            .map(|s| s.as_deref().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Decode a line-delimited slot list produced by [`Self::encode`].
    pub fn decode(raw: &str, whitelist: bool) -> Self {
        let mut list = Self::new();
        list.whitelist = whitelist;
        if !raw.is_empty() {
            for (i, line) in raw.split('\n').take(FILTER_SLOTS).enumerate() {
                if let Some(norm) = normalize_id(line) {
                    list.slots[i] = Some(norm);
                }
            }
        }
        list
    }
}

/// One entry in the deleted-items history (capped at [`MAX_DELETED_ITEMS`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeletedEntry {
    pub item_id: String,
    pub count: u32,
    pub max_stack: u32,
    /// Deterministic string key identifying item components/NBT for merge compatibility.
    pub components_key: String,
}

impl DeletedEntry {
    pub fn new(item_id: impl Into<String>, count: u32, max_stack: u32, components_key: impl Into<String>) -> Self {
        Self {
            item_id: item_id.into(),
            count,
            max_stack: max_stack.max(1),
            components_key: components_key.into(),
        }
    }

    pub fn same_item_same_components(&self, other: &Self) -> bool {
        self.item_id == other.item_id && self.components_key == other.components_key
    }
}

/// Push a voided item stack into `history` using Trash Cans' exact head-merge & 6-entry FIFO cap.
pub fn push_deleted_item(history: &mut Vec<DeletedEntry>, mut entry: DeletedEntry) {
    if entry.count == 0 || entry.item_id.is_empty() {
        return;
    }
    if let Some(first) = history.first_mut()
        && first.same_item_same_components(&entry)
        && first.count < first.max_stack
    {
        let transfer = entry.count.min(first.max_stack - first.count);
        if transfer > 0 {
            first.count += transfer;
            entry.count -= transfer;
            if entry.count == 0 {
                return;
            }
        }
    }
    history.insert(0, entry);
    if history.len() > MAX_DELETED_ITEMS {
        history.truncate(MAX_DELETED_ITEMS);
    }
}

/// Remove and return the deleted item at `index` (0 = most recent).
pub fn take_deleted_item(history: &mut Vec<DeletedEntry>, index: usize) -> Option<DeletedEntry> {
    if index < history.len() {
        Some(history.remove(index))
    } else {
        None
    }
}

/// Encode deleted history cleanly using tab-separated fields per newline record.
/// Tabs/newlines in `components_key` are escaped so encoding is lossless.
pub fn encode_deleted_items(history: &[DeletedEntry]) -> String {
    history
        .iter()
        .take(MAX_DELETED_ITEMS)
        .map(|e| {
            let escaped = e
                .components_key
                .replace('\\', "\\\\")
                .replace('\t', "\\t")
                .replace('\n', "\\n");
            format!("{}\t{}\t{}\t{}", e.item_id, e.count, e.max_stack, escaped)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Decode deleted history produced by [`encode_deleted_items`].
pub fn decode_deleted_items(raw: &str) -> Vec<DeletedEntry> {
    let mut out = Vec::new();
    if raw.is_empty() {
        return out;
    }
    for line in raw.split('\n') {
        if out.len() >= MAX_DELETED_ITEMS {
            break;
        }
        let mut parts = line.splitn(4, '\t');
        let (Some(item_id), Some(count_s), Some(max_s)) =
            (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let Some(norm) = normalize_id(item_id) else {
            continue;
        };
        let Ok(count) = count_s.parse::<u32>() else {
            continue;
        };
        let Ok(max_stack) = max_s.parse::<u32>() else {
            continue;
        };
        if count == 0 {
            continue;
        }
        let raw_key = parts.next().unwrap_or("");
        let components_key = unescape_key(raw_key);
        out.push(DeletedEntry::new(norm, count, max_stack, components_key));
    }
    out
}

fn unescape_key(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Energy transfer limit state matching `TrashCanBlockEntity`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnergyLimitState {
    pub limit: u32,
    pub limited: bool,
}

impl Default for EnergyLimitState {
    fn default() -> Self {
        Self {
            limit: DEFAULT_ENERGY_LIMIT,
            limited: false,
        }
    }
}

impl EnergyLimitState {
    pub fn clamp_limit(value: i64) -> u32 {
        value.clamp(i64::from(MIN_ENERGY_LIMIT), i64::from(MAX_ENERGY_LIMIT)) as u32
    }

    pub fn set_limit(&mut self, value: i64) -> u32 {
        self.limit = Self::clamp_limit(value);
        self.limit
    }

    /// Validate and apply a relative adjustment (`PacketChangeEnergyLimit.verify`).
    pub fn adjust_limit(&mut self, delta: i32) -> Result<u32, &'static str> {
        let mag = delta.unsigned_abs();
        if !(1..=MAX_ENERGY_STEP_DELTA).contains(&mag) {
            return Err("energy limit delta magnitude must be in 1..=100000");
        }
        let next = i64::from(self.limit) + i64::from(delta);
        Ok(self.set_limit(next))
    }

    pub fn toggle_limited(&mut self) -> bool {
        self.limited = !self.limited;
        self.limited
    }

    pub fn max_insertion(&self) -> u32 {
        if self.limited {
            self.limit
        } else {
            UNLIMITED_ENERGY_INSERTION
        }
    }

    pub fn receive_energy(&self, offered: u32) -> u32 {
        offered.min(self.max_insertion())
    }
}

/// Config options matching `TrashCansConfig`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrashCanConfig {
    pub retrieve_deleted_items: bool,
    pub allow_voiding_nuclear_waste: bool,
}

impl Default for TrashCanConfig {
    fn default() -> Self {
        Self {
            retrieve_deleted_items: true,
            allow_voiding_nuclear_waste: false,
        }
    }
}

/// Returns `true` if `fluid_id` is a radioactive waste fluid blocked by default config.
pub fn is_radioactive_fluid(fluid_id: &str) -> bool {
    RADIOACTIVE_FLUID_IDS.contains(&fluid_id)
}

/// Complete domain state for one trash can block entity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrashCanState {
    pub kind: TrashCanKind,
    pub item_filter: FilterList,
    pub fluid_filter: FilterList,
    pub deleted_items: Vec<DeletedEntry>,
    pub energy: EnergyLimitState,
    pub config: TrashCanConfig,
    pub items_voided: u64,
    pub fluids_voided_mb: u64,
    pub energy_voided_fe: u64,
}

impl TrashCanState {
    pub fn new(kind: TrashCanKind) -> Self {
        Self {
            kind,
            item_filter: FilterList::new(),
            fluid_filter: FilterList::new(),
            deleted_items: Vec::new(),
            energy: EnergyLimitState::default(),
            config: TrashCanConfig::default(),
            items_voided: 0,
            fluids_voided_mb: 0,
            energy_voided_fe: 0,
        }
    }

    pub fn can_accept_item(&self, item_id: &str) -> bool {
        self.kind.handles_items() && self.item_filter.matches(item_id)
    }

    /// Attempt to void an item stack. Returns the number of items voided (all or 0).
    pub fn void_item(
        &mut self,
        item_id: &str,
        count: u32,
        max_stack: u32,
        components_key: &str,
    ) -> u32 {
        if count == 0 || !self.can_accept_item(item_id) {
            return 0;
        }
        push_deleted_item(
            &mut self.deleted_items,
            DeletedEntry::new(item_id, count, max_stack, components_key),
        );
        self.items_voided = self.items_voided.saturating_add(u64::from(count));
        count
    }

    pub fn can_accept_fluid(&self, fluid_id: &str) -> bool {
        if !self.kind.handles_fluids() {
            return false;
        }
        if !self.config.allow_voiding_nuclear_waste && is_radioactive_fluid(fluid_id) {
            return false;
        }
        self.fluid_filter.matches(fluid_id)
    }

    /// Attempt to void a fluid amount (mB). Returns the amount voided (all or 0).
    pub fn void_fluid(&mut self, fluid_id: &str, amount_mb: u32) -> u32 {
        if amount_mb == 0 || !self.can_accept_fluid(fluid_id) {
            return 0;
        }
        self.fluids_voided_mb = self.fluids_voided_mb.saturating_add(u64::from(amount_mb));
        amount_mb
    }

    /// Attempt to void energy (FE). Returns the amount accepted (capped when limited).
    pub fn void_energy(&mut self, amount_fe: u32) -> u32 {
        if !self.kind.handles_energy() || amount_fe == 0 {
            return 0;
        }
        let accepted = self.energy.receive_energy(amount_fe);
        self.energy_voided_fe = self.energy_voided_fe.saturating_add(u64::from(accepted));
        accepted
    }

    /// Retrieve a deleted item by index when config permits.
    pub fn restore_deleted(&mut self, index: usize) -> Result<DeletedEntry, &'static str> {
        if !self.kind.handles_items() {
            return Err("this trash can does not handle items");
        }
        if !self.config.retrieve_deleted_items {
            return Err("retrieving deleted items is disabled");
        }
        take_deleted_item(&mut self.deleted_items, index).ok_or("no deleted item at that index")
    }

    /// Human-readable one-line/compact status summary for chat feedback.
    pub fn format_status(&self, pos: [i32; 3]) -> String {
        let mut parts = vec![format!(
            "{} at [{}, {}, {}]",
            self.kind.display_name(),
            pos[0],
            pos[1],
            pos[2]
        )];
        if self.kind.handles_items() {
            let filters = self.item_filter.filled_entries().len();
            parts.push(format!(
                "items={} (filter: {} {}, history: {}/{})",
                self.items_voided,
                self.item_filter.mode_label(),
                filters,
                self.deleted_items.len(),
                MAX_DELETED_ITEMS
            ));
        }
        if self.kind.handles_fluids() {
            let filters = self.fluid_filter.filled_entries().len();
            parts.push(format!(
                "fluids={}mB (filter: {} {})",
                self.fluids_voided_mb,
                self.fluid_filter.mode_label(),
                filters
            ));
        }
        if self.kind.handles_energy() {
            let cap = if self.energy.limited {
                format!("max {} FE/t", self.energy.limit)
            } else {
                "unlimited".to_owned()
            };
            parts.push(format!("energy={}FE ({})", self.energy_voided_fe, cap));
        }
        parts.join(" | ")
    }

    /// Format the deleted-items list for `/trashcans deleted`.
    pub fn format_deleted_list(&self) -> String {
        if !self.kind.handles_items() {
            return format!("{} does not handle items.", self.kind.display_name());
        }
        if self.deleted_items.is_empty() {
            return "Deleted items: (empty)".to_owned();
        }
        let entries: Vec<String> = self
            .deleted_items
            .iter()
            .enumerate()
            .map(|(i, e)| format!("[{}] {}x {}", i, e.count, e.item_id))
            .collect();
        format!("Deleted items: {}", entries.join(", "))
    }
}
