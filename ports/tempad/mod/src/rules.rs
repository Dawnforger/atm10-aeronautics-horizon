//! Pure domain rules for Tempad (`tempad`) — zero Horizon types.
//!
//! All numeric defaults match `tempad-1.21.1-3.0.4-all.jar` (`CommonConfig*`,
//! `MetronomeBe`, `WorkstationBE`, `WalletInventory`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "tempad";

// --- Exact upstream constants (from CommonConfig* & block entities) ---

pub const TEMPAD_CAPACITY: i32 = 6_000;
pub const RUDIMENTARY_TEMPAD_CAPACITY: i32 = 4_000;
pub const CHRONON_BATTERY_CAPACITY: i32 = 4_000;
pub const CHRONON_CELL_CAPACITY: i32 = 2_000;
pub const TIME_TWISTER_CAPACITY: i32 = 3_000;
pub const TIME_TWISTER_BACKTRACK_COST: i32 = 500;

pub const CHRONOMETER_GEN_RATE: u64 = 36;
pub const CHRONOMETER_GEN_AMOUNT: i32 = 1;
pub const CHRONON_GENERATOR_GEN_RATE: u64 = 48;
pub const CHRONON_GENERATOR_GEN_AMOUNT: i32 = 1;

pub const METRONOME_CAPACITY: i32 = 6_000;
pub const METRONOME_GEN_RATE: u64 = 24;
pub const METRONOME_GEN_AMOUNT: i32 = 1;
pub const METRONOME_SCALE_GENERATION: bool = true;
pub const METRONOME_TRANSFER_RATE: i32 = 20;
pub const METRONOME_JUMP_START_AMOUNT: i32 = 2_000;
pub const METRONOME_BOOT_TIME: u32 = 100;

pub const TIMEDOOR_PLACEMENT_DISTANCE: f64 = 3.0;
pub const TIMEDOOR_COST_PER_DOOR: i32 = 1_000;
pub const TIMEDOOR_COST_TO_PERSIST: i32 = 10;
pub const TIMEDOOR_TIME_IN_WORLD: i32 = 200;
pub const TIMEDOOR_DEFAULT_COLOR: u32 = 0xFF8C1A;
pub const TIMEDOOR_PORTAL_HALF_WIDTH: f64 = 1.1;
pub const TIMEDOOR_PORTAL_HEIGHT: f64 = 2.6;
pub const TIMEDOOR_REENTRY_COOLDOWN_TICKS: u64 = 40;

pub const MAX_OFFSET_TEMPAD: i32 = 5;
pub const MAX_OFFSET_CHRONOMARK: i32 = 5;
pub const MAX_HISTORY_SIZE: usize = 512;

pub const UPGRADE_DOWNLOAD_TICKS: u32 = 80;
pub const WALLET_SLOTS: usize = 18;

pub const ALLOW_INTERDIMENSIONAL_TRAVEL: bool = true;
pub const ALLOW_INTRADIMENSIONAL_TRAVEL: bool = true;
pub const ALLOW_LOCATION_SAVING: bool = true;

// --- Block & Item IDs ---

pub const BLOCK_CHRONOMARK: &str = "tempad:chronomark";
pub const BLOCK_TIMEDOOR_MARKER: &str = "tempad:timedoor_marker";
pub const BLOCK_TIMEDOOR_PROJECTOR: &str = "tempad:timedoor_projector";
pub const BLOCK_WORKSTATION: &str = "tempad:workstation";
pub const BLOCK_WORKSTATION_CHILD: &str = "tempad:workstation_child";
pub const BLOCK_METRONOME: &str = "tempad:metronome";

pub const ITEM_TEMPAD: &str = "tempad:tempad";
pub const ITEM_CHRONON_CELL: &str = "tempad:chronon_cell";
pub const ITEM_CHRONON_BATTERY: &str = "tempad:chronon_battery";
pub const ITEM_CHRONON_GENERATOR: &str = "tempad:chronon_generator";
pub const ITEM_CHRONOMETER: &str = "tempad:chronometer";
pub const ITEM_CREATIVE_CHRONOMETER: &str = "tempad:creative_chronometer";
pub const ITEM_TIME_TWISTER: &str = "tempad:time_twister";
pub const ITEM_LOCATION_CARD: &str = "tempad:location_card";
pub const ITEM_CARD_WALLET: &str = "tempad:card_wallet";
pub const ITEM_LOCATION_BROADCASTER: &str = "tempad:location_broadcaster";
pub const ITEM_SCREENING_DEVICE: &str = "tempad:screening_device";
pub const ITEM_KNOWLEDGE_PROJECTOR: &str = "tempad:knowledge_projector";
pub const ITEM_TIME_STEEL: &str = "tempad:time_steel";
pub const ITEM_UPGRADE_KNOWLEDGE: &str = "tempad:knowledge_repository_upgrade";
pub const ITEM_UPGRADE_NEW_LOCATION: &str = "tempad:new_location_upgrade";
pub const ITEM_UPGRADE_PLAYER_TP: &str = "tempad:player_teleport_upgrade";

pub const AUTO_CHARGE_BLACKLIST: &[&str] = &[
    BLOCK_METRONOME,
    ITEM_CHRONOMETER,
    ITEM_CHRONON_GENERATOR,
];

/// Returns true if `id` is a valid lowercase resource identifier or namespaced id.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Returns true if `id` is in the `tempad:auto_charge_blacklist`.
pub fn is_auto_charge_blacklisted(id: &str) -> bool {
    AUTO_CHARGE_BLACKLIST.contains(&id)
}

/// Returns the chronon capacity for a known Tempad item id, if any.
pub fn item_chronon_capacity(item_id: &str) -> Option<i32> {
    match item_id {
        ITEM_TEMPAD => Some(TEMPAD_CAPACITY),
        ITEM_CHRONON_BATTERY => Some(CHRONON_BATTERY_CAPACITY),
        ITEM_CHRONON_CELL => Some(CHRONON_CELL_CAPACITY),
        ITEM_TIME_TWISTER => Some(TIME_TWISTER_CAPACITY),
        BLOCK_TIMEDOOR_PROJECTOR => Some(RUDIMENTARY_TEMPAD_CAPACITY),
        BLOCK_METRONOME => Some(METRONOME_CAPACITY),
        ITEM_CHRONOMETER | ITEM_CHRONON_GENERATOR => Some(0),
        _ => None,
    }
}

/// Bounded chronon tank supporting infinite creative mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChrononStore {
    pub current: i32,
    pub capacity: i32,
    pub infinite: bool,
}

impl ChrononStore {
    pub const fn new(capacity: i32) -> Self {
        Self {
            current: 0,
            capacity: if capacity < 0 { 0 } else { capacity },
            infinite: false,
        }
    }

    pub const fn with_amount(capacity: i32, current: i32) -> Self {
        let cap = if capacity < 0 { 0 } else { capacity };
        let cur = if current < 0 {
            0
        } else if current > cap {
            cap
        } else {
            current
        };
        Self {
            current: cur,
            capacity: cap,
            infinite: false,
        }
    }

    pub const fn infinite() -> Self {
        Self {
            current: i32::MAX,
            capacity: i32::MAX,
            infinite: true,
        }
    }

    /// Inserts up to `amount` chronons and returns the amount actually accepted.
    pub fn insert(&mut self, amount: i32) -> i32 {
        if amount <= 0 {
            return 0;
        }
        if self.infinite {
            return amount;
        }
        let space = self.capacity.saturating_sub(self.current);
        let accepted = space.min(amount);
        self.current += accepted;
        accepted
    }

    /// Extracts up to `amount` chronons and returns the amount actually extracted.
    pub fn extract(&mut self, amount: i32, simulate: bool) -> i32 {
        if amount <= 0 {
            return 0;
        }
        if self.infinite {
            return amount;
        }
        let taken = self.current.min(amount);
        if !simulate {
            self.current -= taken;
        }
        taken
    }

    /// Returns true if at least `cost` chronons are available.
    pub fn can_afford(&self, cost: i32) -> bool {
        self.infinite || self.current >= cost.max(0)
    }

    /// Attempts to consume `cost` atomically; returns false without mutating if insufficient.
    pub fn consume(&mut self, cost: i32) -> bool {
        if cost <= 0 {
            return true;
        }
        if !self.can_afford(cost) {
            return false;
        }
        if !self.infinite {
            self.current -= cost;
        }
        true
    }

    /// Normalized fill ratio in `[0.0, 1.0]`.
    pub fn fill_ratio(&self) -> f32 {
        if self.infinite {
            return 1.0;
        }
        if self.capacity <= 0 {
            return 0.0;
        }
        (self.current as f32 / self.capacity as f32).clamp(0.0, 1.0)
    }

    /// Transfers up to `max_transfer` chronons from `self` into `target`.
    pub fn transfer_to(&mut self, target: &mut ChrononStore, max_transfer: i32) -> i32 {
        if max_transfer <= 0 {
            return 0;
        }
        let available = self.extract(max_transfer, true);
        let accepted = target.insert(available);
        self.extract(accepted, false);
        accepted
    }
}

/// Formats a chronon reading for chat/tooltips.
pub fn format_chronons(store: &ChrononStore) -> String {
    if store.infinite {
        "Infinite".to_string()
    } else {
        format!("{}/{} Ch", store.current, store.capacity)
    }
}

/// Passive chronon generation accumulator matching upstream rates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratorSchedule {
    pub rate_ticks: u64,
    pub amount_per_cycle: i32,
    pub elapsed: u64,
}

impl GeneratorSchedule {
    pub const fn new(rate_ticks: u64, amount_per_cycle: i32) -> Self {
        Self {
            rate_ticks: if rate_ticks == 0 { 1 } else { rate_ticks },
            amount_per_cycle: if amount_per_cycle < 0 {
                0
            } else {
                amount_per_cycle
            },
            elapsed: 0,
        }
    }

    pub const fn chronometer() -> Self {
        Self::new(CHRONOMETER_GEN_RATE, CHRONOMETER_GEN_AMOUNT)
    }

    pub const fn chronon_generator() -> Self {
        Self::new(CHRONON_GENERATOR_GEN_RATE, CHRONON_GENERATOR_GEN_AMOUNT)
    }

    pub const fn metronome() -> Self {
        Self::new(METRONOME_GEN_RATE, METRONOME_GEN_AMOUNT)
    }

    /// Advances by `ticks` and returns total chronons generated (scaled by `multiplier`).
    pub fn advance(&mut self, ticks: u64, multiplier: i32) -> i32 {
        if ticks == 0 || multiplier <= 0 {
            return 0;
        }
        self.elapsed = self.elapsed.saturating_add(ticks);
        let cycles = self.elapsed / self.rate_ticks;
        self.elapsed %= self.rate_ticks;
        let per = self.amount_per_cycle.saturating_mul(multiplier);
        (cycles.min(i32::MAX as u64) as i32).saturating_mul(per)
    }
}

/// Multiversal Metronome block state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetronomeState {
    pub pos: [i32; 3],
    pub dimension: String,
    pub owner: u128,
    pub boot_ticks_left: u32,
    pub chronons: ChrononStore,
    pub schedule: GeneratorSchedule,
    pub locked: bool,
}

impl MetronomeState {
    pub fn new(dimension: impl Into<String>, pos: [i32; 3], owner: u128) -> Self {
        Self {
            pos,
            dimension: dimension.into(),
            owner,
            boot_ticks_left: METRONOME_BOOT_TIME,
            chronons: ChrononStore::new(METRONOME_CAPACITY),
            schedule: GeneratorSchedule::metronome(),
            locked: false,
        }
    }

    /// Returns true once the 100-tick boot sequence completes.
    pub fn is_active(&self) -> bool {
        self.boot_ticks_left == 0
    }

    /// Jump-starts the metronome using `METRONOME_JUMP_START_AMOUNT` (2000 Ch).
    /// Returns true if jump-started, false if already active or insufficient chronons.
    pub fn jump_start(&mut self, source: &mut ChrononStore) -> bool {
        if self.is_active() {
            return false;
        }
        if !source.consume(METRONOME_JUMP_START_AMOUNT) {
            return false;
        }
        self.boot_ticks_left = 0;
        self.chronons.insert(METRONOME_JUMP_START_AMOUNT);
        true
    }

    /// Ticks boot or generation. When `scale_generation` is true, scales output by `active_count`.
    pub fn tick(&mut self, active_count: usize, scale_generation: bool) -> i32 {
        if self.boot_ticks_left > 0 {
            self.boot_ticks_left -= 1;
            return 0;
        }
        let mult = if scale_generation {
            active_count.max(1) as i32
        } else {
            1
        };
        let generated = self.schedule.advance(1, mult);
        if generated > 0 {
            self.chronons.insert(generated)
        } else {
            0
        }
    }
}

/// Source type for a Tempad location entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LocationSource {
    Saved,
    Anchor,
    Player,
    Card,
}

impl LocationSource {
    /// Dynamic entries (player / anchor) cannot be permanently written onto location cards/projectors.
    pub fn is_dynamic(self) -> bool {
        matches!(self, Self::Player | Self::Anchor)
    }
}

/// Named position + dimension + orientation.
#[derive(Clone, Debug, PartialEq)]
pub struct LocationEntry {
    pub name: String,
    pub dimension: String,
    pub pos: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub color: u32,
    pub favorite: bool,
    pub source: LocationSource,
}

impl LocationEntry {
    pub fn new(
        name: impl Into<String>,
        dimension: impl Into<String>,
        pos: [f64; 3],
        yaw: f32,
        pitch: f32,
        source: LocationSource,
    ) -> Self {
        Self {
            name: name.into(),
            dimension: dimension.into(),
            pos,
            yaw,
            pitch,
            color: TIMEDOOR_DEFAULT_COLOR,
            favorite: false,
            source,
        }
    }

    pub fn format_short(&self) -> String {
        format!(
            "{} ({} @ {:.1}, {:.1}, {:.1})",
            self.name, self.dimension, self.pos[0], self.pos[1], self.pos[2]
        )
    }
}

/// Per-player saved locations and active pinned destination.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocationBook {
    pub entries: BTreeMap<String, LocationEntry>,
    pub pinned: Option<String>,
}

impl LocationBook {
    pub fn save(&mut self, entry: LocationEntry) -> Result<(), &'static str> {
        if !ALLOW_LOCATION_SAVING {
            return Err("Saving locations is disabled");
        }
        if entry.name.trim().is_empty() {
            return Err("Location name cannot be empty");
        }
        let key = entry.name.to_ascii_lowercase();
        self.entries.insert(key, entry);
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&LocationEntry> {
        self.entries.get(&name.to_ascii_lowercase())
    }

    pub fn remove(&mut self, name: &str) -> Option<LocationEntry> {
        let key = name.to_ascii_lowercase();
        if self.pinned.as_deref() == Some(key.as_str()) {
            self.pinned = None;
        }
        self.entries.remove(&key)
    }

    pub fn toggle_favorite(&mut self, name: &str) -> Option<bool> {
        let entry = self.entries.get_mut(&name.to_ascii_lowercase())?;
        entry.favorite = !entry.favorite;
        Some(entry.favorite)
    }

    pub fn pin(&mut self, name: &str) -> bool {
        let key = name.to_ascii_lowercase();
        if self.entries.contains_key(&key) {
            self.pinned = Some(key);
            true
        } else {
            false
        }
    }

    pub fn pinned_entry(&self) -> Option<&LocationEntry> {
        self.pinned
            .as_deref()
            .and_then(|k| self.entries.get(k))
    }

    /// Favorites first, then alphabetical by key.
    pub fn sorted(&self) -> Vec<&LocationEntry> {
        let mut out: Vec<&LocationEntry> = self.entries.values().collect();
        out.sort_by(|a, b| {
            b.favorite
                .cmp(&a.favorite)
                .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
        });
        out
    }
}

/// Bounded ring buffer tracking player teleport history (default max 512).
#[derive(Clone, Debug, PartialEq)]
pub struct TravelHistory {
    entries: VecDeque<LocationEntry>,
    max_size: usize,
}

impl Default for TravelHistory {
    fn default() -> Self {
        Self::new(MAX_HISTORY_SIZE)
    }
}

impl TravelHistory {
    pub fn new(max_size: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            max_size: max_size.max(1),
        }
    }

    pub fn push(&mut self, entry: LocationEntry) {
        if self.entries.len() >= self.max_size {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
    }

    pub fn pop_latest(&mut self) -> Option<LocationEntry> {
        self.entries.pop_back()
    }

    pub fn peek_latest(&self) -> Option<&LocationEntry> {
        self.entries.back()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Travel permission policy mirroring `CommonConfig`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TravelPolicy {
    pub allow_interdimensional: bool,
    pub allow_intradimensional: bool,
    pub blocked_enter: BTreeSet<String>,
    pub blocked_leave: BTreeSet<String>,
}

impl Default for TravelPolicy {
    fn default() -> Self {
        Self {
            allow_interdimensional: ALLOW_INTERDIMENSIONAL_TRAVEL,
            allow_intradimensional: ALLOW_INTRADIMENSIONAL_TRAVEL,
            blocked_enter: BTreeSet::new(),
            blocked_leave: BTreeSet::new(),
        }
    }
}

/// Reason a Timedoor cannot open or a device operation failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TravelError {
    PositionUninitialized,
    InterdimensionalDisallowed,
    IntradimensionalDisallowed,
    LeavingDimensionDisallowed,
    EnteringDimensionDisallowed,
    NotEnoughChronons,
    AlreadyOpen,
    DynamicLocationNotAllowed,
    WalletFull,
}

impl TravelError {
    pub fn message(self) -> &'static str {
        match self {
            Self::PositionUninitialized => "Error: Position is not initialized",
            Self::InterdimensionalDisallowed => {
                "Error: Travelling between dimensions is not allowed"
            }
            Self::IntradimensionalDisallowed => {
                "Error: Travelling within this dimension is not allowed"
            }
            Self::LeavingDimensionDisallowed => "Error: Leaving this dimension is not allowed",
            Self::EnteringDimensionDisallowed => "Error: Entering this dimension is not allowed",
            Self::NotEnoughChronons => "Error: Not enough chronons",
            Self::AlreadyOpen => "Timedoor already opened",
            Self::DynamicLocationNotAllowed => {
                "You may not add player, spatial anchor, or other dynamic locations to this device"
            }
            Self::WalletFull => "Error: Card Wallet is full (18/18)",
        }
    }
}

/// Validates whether a Timedoor can open from `from_dim` to `target` using `store`.
pub fn validate_travel(
    policy: &TravelPolicy,
    from_dim: &str,
    target: Option<&LocationEntry>,
    store: &ChrononStore,
    cost: i32,
) -> Result<(), TravelError> {
    let Some(dst) = target else {
        return Err(TravelError::PositionUninitialized);
    };
    if !dst.pos.iter().all(|v| v.is_finite()) {
        return Err(TravelError::PositionUninitialized);
    }
    let cross_dim = from_dim != dst.dimension;
    if cross_dim {
        if !policy.allow_interdimensional {
            return Err(TravelError::InterdimensionalDisallowed);
        }
        if policy.blocked_leave.contains(from_dim) {
            return Err(TravelError::LeavingDimensionDisallowed);
        }
        if policy.blocked_enter.contains(&dst.dimension) {
            return Err(TravelError::EnteringDimensionDisallowed);
        }
    } else if !policy.allow_intradimensional {
        return Err(TravelError::IntradimensionalDisallowed);
    }
    if !store.can_afford(cost) {
        return Err(TravelError::NotEnoughChronons);
    }
    Ok(())
}

/// Tempad upgrade tapes (`data/tempad/recipe/upgrades/*.json`, 80 ticks each).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum UpgradeId {
    KnowledgeRepository,
    NewLocation,
    PlayerTeleport,
}

impl UpgradeId {
    pub fn from_tape_item(item_id: &str) -> Option<Self> {
        match item_id {
            ITEM_UPGRADE_KNOWLEDGE => Some(Self::KnowledgeRepository),
            ITEM_UPGRADE_NEW_LOCATION => Some(Self::NewLocation),
            ITEM_UPGRADE_PLAYER_TP => Some(Self::PlayerTeleport),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::KnowledgeRepository => "tempad:knowledge_repository",
            Self::NewLocation => "tempad:new_location",
            Self::PlayerTeleport => "tempad:player_teleport",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::KnowledgeRepository => "Knowledge Repository",
            Self::NewLocation => "New Location",
            Self::PlayerTeleport => "Player Teleport",
        }
    }

    pub const fn download_ticks(self) -> u32 {
        UPGRADE_DOWNLOAD_TICKS
    }
}

/// Workstation docking + upgrade installation state machine.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkstationState {
    pub docked_tempad: bool,
    pub owner: Option<u128>,
    pub installing: Option<UpgradeId>,
    pub download_ticks_left: u32,
    pub max_download_ticks: u32,
    pub installed: BTreeSet<UpgradeId>,
}

impl WorkstationState {
    pub fn dock(&mut self, owner: u128, existing: BTreeSet<UpgradeId>) -> bool {
        if self.docked_tempad {
            return false;
        }
        self.docked_tempad = true;
        self.owner = Some(owner);
        self.installed = existing;
        true
    }

    pub fn undock(&mut self) -> Option<BTreeSet<UpgradeId>> {
        if !self.docked_tempad || self.installing.is_some() {
            return None;
        }
        self.docked_tempad = false;
        self.owner = None;
        Some(std::mem::take(&mut self.installed))
    }

    pub fn start_install(&mut self, upgrade: UpgradeId) -> Result<(), &'static str> {
        if !self.docked_tempad {
            return Err("No Tempad docked on Workstation");
        }
        if self.installing.is_some() {
            return Err("An upgrade is already installing");
        }
        if self.installed.contains(&upgrade) {
            return Err("Upgrade already installed on this Tempad");
        }
        let ticks = upgrade.download_ticks();
        self.installing = Some(upgrade);
        self.download_ticks_left = ticks;
        self.max_download_ticks = ticks;
        Ok(())
    }

    /// Advances installation by 1 tick. Returns `Some(upgrade)` when finished.
    pub fn tick(&mut self) -> Option<UpgradeId> {
        let upgrade = self.installing?;
        if self.download_ticks_left > 1 {
            self.download_ticks_left -= 1;
            return None;
        }
        self.download_ticks_left = 0;
        self.installing = None;
        self.installed.insert(upgrade);
        Some(upgrade)
    }

    pub fn progress_pct(&self) -> u32 {
        if self.max_download_ticks == 0 || self.installing.is_none() {
            return 0;
        }
        let done = self.max_download_ticks.saturating_sub(self.download_ticks_left);
        (done * 100) / self.max_download_ticks
    }
}

/// 18-slot Card Wallet backing state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WalletState {
    pub cards: Vec<LocationEntry>,
}

impl WalletState {
    pub fn is_full(&self) -> bool {
        self.cards.len() >= WALLET_SLOTS
    }

    pub fn insert(&mut self, entry: LocationEntry) -> Result<(), TravelError> {
        if entry.source.is_dynamic() {
            return Err(TravelError::DynamicLocationNotAllowed);
        }
        if self.is_full() {
            return Err(TravelError::WalletFull);
        }
        self.cards.push(entry);
        Ok(())
    }

    pub fn find(&self, name: &str) -> Option<&LocationEntry> {
        let needle = name.to_ascii_lowercase();
        self.cards.iter().find(|c| c.name.to_ascii_lowercase() == needle)
    }

    pub fn remove_by_name(&mut self, name: &str) -> Option<LocationEntry> {
        let needle = name.to_ascii_lowercase();
        let idx = self
            .cards
            .iter()
            .position(|c| c.name.to_ascii_lowercase() == needle)?;
        Some(self.cards.remove(idx))
    }
}

/// Screening Device access modes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScreeningMode {
    #[default]
    Off,
    Whitelist,
    Everyone,
}

impl ScreeningMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Whitelist,
            Self::Whitelist => Self::Everyone,
            Self::Everyone => Self::Off,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match short_id(s).to_ascii_lowercase().as_str() {
            "off" => Some(Self::Off),
            "whitelist" => Some(Self::Whitelist),
            "everyone" => Some(Self::Everyone),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Whitelist => "Whitelist",
            Self::Everyone => "Everyone",
        }
    }

    pub fn allows(self, owner: u128, visitor: u128, whitelist: &BTreeSet<u128>) -> bool {
        if owner == visitor {
            return true;
        }
        match self {
            Self::Off => false,
            Self::Whitelist => whitelist.contains(&visitor),
            Self::Everyone => true,
        }
    }
}

/// Clamps a timedoor placement offset component to `[-max_offset, max_offset]`.
pub fn clamp_offset(offset: [i32; 3], max_offset: i32) -> [i32; 3] {
    let m = max_offset.abs();
    [
        offset[0].clamp(-m, m),
        offset[1].clamp(-m, m),
        offset[2].clamp(-m, m),
    ]
}

/// Computes Timedoor spawn position in front of a player using Minecraft yaw degrees.
pub fn compute_door_placement(
    player_pos: [f64; 3],
    yaw_deg: f32,
    distance: f64,
    offset: [i32; 3],
) -> [f64; 3] {
    let rad = f64::from(yaw_deg).to_radians();
    let dx = -rad.sin() * distance;
    let dz = rad.cos() * distance;
    let clamped = clamp_offset(offset, MAX_OFFSET_TEMPAD);
    [
        player_pos[0] + dx + f64::from(clamped[0]),
        player_pos[1] + f64::from(clamped[1]),
        player_pos[2] + dz + f64::from(clamped[2]),
    ]
}

/// An active paired Timedoor portal in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveTimedoor {
    pub id: u64,
    pub owner: u128,
    pub src_dim: String,
    pub src_pos: [f64; 3],
    pub src_yaw: f32,
    pub dst_dim: String,
    pub dst_pos: [f64; 3],
    pub dst_yaw: f32,
    pub color: u32,
    pub ticks_left: i32,
    pub persisted: bool,
    pub held_by_redstone: bool,
    pub label: String,
}

impl ActiveTimedoor {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: u64,
        owner: u128,
        src_dim: impl Into<String>,
        src_pos: [f64; 3],
        src_yaw: f32,
        dst: &LocationEntry,
        persisted: bool,
    ) -> Self {
        Self {
            id,
            owner,
            src_dim: src_dim.into(),
            src_pos,
            src_yaw,
            dst_dim: dst.dimension.clone(),
            dst_pos: dst.pos,
            dst_yaw: dst.yaw,
            color: dst.color,
            ticks_left: TIMEDOOR_TIME_IN_WORLD,
            persisted,
            held_by_redstone: false,
            label: dst.name.clone(),
        }
    }

    /// Returns true if the timedoor should remain alive after this tick.
    pub fn tick(&mut self) -> bool {
        if self.held_by_redstone {
            return true;
        }
        self.ticks_left -= 1;
        self.ticks_left > 0
    }

    /// Checks whether a point is inside the portal cylinder/box at `center`.
    pub fn contains_point(center: [f64; 3], point: [f64; 3]) -> bool {
        let dx = (point[0] - center[0]).abs();
        let dz = (point[2] - center[2]).abs();
        let dy = point[1] - center[1];
        dx <= TIMEDOOR_PORTAL_HALF_WIDTH
            && dz <= TIMEDOOR_PORTAL_HALF_WIDTH
            && (-0.5..=TIMEDOOR_PORTAL_HEIGHT).contains(&dy)
    }

    /// Returns the destination `(dim, pos, yaw)` if `point` enters either end of the pair.
    pub fn check_entry(&self, dim: &str, point: [f64; 3]) -> Option<(&str, [f64; 3], f32)> {
        if dim == self.src_dim && Self::contains_point(self.src_pos, point) {
            return Some((&self.dst_dim, self.dst_pos, self.dst_yaw));
        }
        if dim == self.dst_dim && Self::contains_point(self.dst_pos, point) {
            return Some((&self.src_dim, self.src_pos, self.src_yaw));
        }
        None
    }
}

/// Normalizes a dimension id string (adds `minecraft:` when no colon is present).
pub fn normalize_dim(dim: &str) -> String {
    if dim.contains(':') {
        dim.to_string()
    } else {
        format!("minecraft:{dim}")
    }
}

/// Strips namespace prefix from simple command ids (`tempad:home` -> `home`).
pub fn short_id(id: &str) -> &str {
    id.rsplit(':').next().unwrap_or(id)
}

/// Computes horizontal facing facing back toward the placer (upstream `getHorizontalDirection().getOpposite()`).
pub fn facing_from_yaw(yaw_deg: f32) -> &'static str {
    let wrapped = yaw_deg.rem_euclid(360.0);
    // Player looking south (0) -> block faces north; west (90) -> east; north (180) -> south; east (270) -> west.
    if !(45.0..315.0).contains(&wrapped) {
        "north"
    } else if wrapped < 135.0 {
        "east"
    } else if wrapped < 225.0 {
        "south"
    } else {
        "west"
    }
}

/// Computes marker `up` property from placer pitch (upstream `getNearestLookingVerticalDirection() == DOWN`).
pub fn up_from_pitch(pitch_deg: f32) -> bool {
    pitch_deg >= 0.0
}

/// Relative block offset from a `workstation` to its paired `workstation_child` terminal.
/// Matches upstream `WorkstationBlock.getPos` (`Direction.fromYRot(facing.toYRot() - 90.0)`).
pub fn workstation_child_offset(facing: &str) -> [i32; 3] {
    match facing {
        "south" => [1, 0, 0],  // south (0) - 90 = east
        "west" => [0, 0, 1],   // west (90) - 90 = south
        "north" => [-1, 0, 0], // north (180) - 90 = west
        "east" => [0, 0, -1],  // east (270) - 90 = north
        _ => [-1, 0, 0],
    }
}

/// Anchor marker (Timedoor Marker / Chronomark).
#[derive(Clone, Debug, PartialEq)]
pub struct AnchorMarker {
    pub dimension: String,
    pub pos: [i32; 3],
    pub owner: u128,
    pub name: String,
    pub locked: bool,
    pub is_chronomark: bool,
    pub offset: [i32; 3],
}

impl AnchorMarker {
    pub fn new(
        dimension: impl Into<String>,
        pos: [i32; 3],
        owner: u128,
        is_chronomark: bool,
    ) -> Self {
        let name = if is_chronomark {
            format!("Chronomark {},{},{}", pos[0], pos[1], pos[2])
        } else {
            format!("Marker {},{},{}", pos[0], pos[1], pos[2])
        };
        Self {
            dimension: dimension.into(),
            pos,
            owner,
            name,
            locked: false,
            is_chronomark,
            offset: [0, 0, 0],
        }
    }

    pub fn landing_entry(&self) -> LocationEntry {
        let off = clamp_offset(self.offset, MAX_OFFSET_CHRONOMARK);
        LocationEntry::new(
            self.name.clone(),
            self.dimension.clone(),
            [
                f64::from(self.pos[0]) + 0.5 + f64::from(off[0]),
                f64::from(self.pos[1]) + 1.0 + f64::from(off[1]),
                f64::from(self.pos[2]) + 0.5 + f64::from(off[2]),
            ],
            0.0,
            0.0,
            LocationSource::Anchor,
        )
    }

    pub fn can_access(&self, actor: u128) -> bool {
        !self.locked || self.owner == actor
    }
}

/// Rudimentary Timedoor Projector block state.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectorState {
    pub dimension: String,
    pub pos: [i32; 3],
    pub owner: u128,
    pub chronons: ChrononStore,
    pub card: Option<LocationEntry>,
    pub active_door_id: Option<u64>,
    pub powered: bool,
}

impl ProjectorState {
    pub fn new(dimension: impl Into<String>, pos: [i32; 3], owner: u128) -> Self {
        Self {
            dimension: dimension.into(),
            pos,
            owner,
            chronons: ChrononStore::new(RUDIMENTARY_TEMPAD_CAPACITY),
            card: None,
            active_door_id: None,
            powered: false,
        }
    }

    pub fn load_card(&mut self, entry: LocationEntry) -> Result<(), TravelError> {
        if entry.source.is_dynamic() {
            return Err(TravelError::DynamicLocationNotAllowed);
        }
        self.card = Some(entry);
        Ok(())
    }

    pub fn eject_card(&mut self) -> Option<LocationEntry> {
        self.card.take()
    }
}
