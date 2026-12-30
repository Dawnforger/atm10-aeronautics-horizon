//! Pure domain rules for Ars Additions (zero Horizon types; unit-tested in `tests/logic`).
//!
//! All numeric defaults are extracted from `ars_additions-1.21.1-21.3.0.jar` bytecode:
//! `ServerConfig`, `XPJar`, `MemoryCrystalData`, `AdvancedDominionData`, `SourceSpawner`,
//! `EnderSourceData`, `ChunkLoadingData`, and `AddonBlockNames` / `AddonItemNames`.

use std::collections::{BTreeMap, HashMap};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ars_additions";

/// All 35 blocks registered by Ars Additions (from `AddonBlockNames`).
pub const BLOCK_IDS: &[&str] = &[
    // Functional blocks (5)
    "ender_source_jar",
    "warp_nexus",
    "enchanting_wixie_cauldron",
    "source_spawner",
    // Decorative sourcetone variants (6)
    "cracked_sourcestone",
    "cracked_polished_sourcestone",
    "cracked_sourcestone_large_bricks",
    "cracked_polished_sourcestone_large_bricks",
    "cracked_sourcestone_small_bricks",
    "cracked_polished_sourcestone_small_bricks",
    // Chains (4)
    "archwood_chain",
    "sourcestone_chain",
    "polished_sourcestone_chain",
    "golden_chain",
    // Magelight lanterns (6)
    "magelight_lantern",
    "golden_magelight_lantern",
    "sourcestone_magelight_lantern",
    "polished_sourcestone_magelight_lantern",
    "archwood_magelight_lantern",
    "soul_magelight_lantern",
    // Lanterns (4)
    "golden_lantern",
    "sourcestone_lantern",
    "polished_sourcestone_lantern",
    "archwood_lantern",
    // Walls (4)
    "sourcestone_wall",
    "polished_sourcestone_wall",
    "cracked_sourcestone_wall",
    "cracked_polished_sourcestone_wall",
    // Buttons (2)
    "sourcestone_button",
    "polished_sourcestone_button",
    // Doors (2)
    "sourcestone_door",
    "polished_sourcestone_door",
    // Trapdoors (2)
    "sourcestone_trapdoor",
    "polished_sourcestone_trapdoor",
    // Carpet (1)
    "magebloom_carpet",
];

/// All standalone items (non-block items) registered by Ars Additions.
pub const ITEM_IDS: &[&str] = &[
    "warp_index",
    "stabilized_warp_index",
    "codex_entry",
    "lost_codex_entry",
    "ancient_codex_entry",
    "unstable_reliquary",
    "exploration_warp_scroll",
    "nexus_warp_scroll",
    "xp_jar",
    "handy_haversack",
    "advanced_dominion_wand",
    "wayfinder",
    "imbued_spell_parchment",
    "memory_crystal",
    "thread_reach",
    "glyph_mark",
    "glyph_recall",
    "glyph_retaliate",
    "ritual_chunk_loading",
    "ritual_locate_structure",
    // 12 charms
    "fire_resistance_charm",
    "undying_charm",
    "dispel_protection_charm",
    "fall_prevention_charm",
    "water_breathing_charm",
    "ender_mask_charm",
    "void_protection_charm",
    "sonic_boom_protection_charm",
    "wither_protection_charm",
    "golden_charm",
    "night_vision_charm",
    "powdered_snow_walk_charm",
];

/// Validate a Horizon-safe namespaced or path id.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Default `ServerConfig` values matching `ars_additions-1.21.1-21.3.0.jar`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerConfig {
    pub chunkloading_has_cost: bool,
    pub chunkloading_repeat_cost: bool,
    pub chunkloading_cost: u32,
    pub chunkloading_cost_interval_ticks: u64,
    pub chunkloading_initial_radius: u32,
    pub chunkloading_radius_incremental: bool,
    pub chunkloading_radius_increment_max: u32,
    pub chunkloading_require_online: bool,
    pub chunkloading_player_limit: usize,
    pub reliquary_cost_player: u32,
    pub reliquary_cost_entity: u32,
    pub reliquary_cost_location: u32,
    pub reliquary_effect_duration_secs: u32,
    pub retaliate_window_ticks: u64,
    pub ender_source_capacity: u32,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            chunkloading_has_cost: true,
            chunkloading_repeat_cost: true,
            chunkloading_cost: 10_000,
            chunkloading_cost_interval_ticks: 24_000,
            chunkloading_initial_radius: 0,
            chunkloading_radius_incremental: false,
            chunkloading_radius_increment_max: 1,
            chunkloading_require_online: true,
            chunkloading_player_limit: usize::MAX,
            reliquary_cost_player: 1_000,
            reliquary_cost_entity: 250,
            reliquary_cost_location: 50,
            reliquary_effect_duration_secs: 300,
            retaliate_window_ticks: 100, // 5 seconds
            ender_source_capacity: 10_000,
        }
    }
}

// ---------------------------------------------------------------------------
// XP Jar (`XPJar.preConsume`)
// ---------------------------------------------------------------------------

/// Tracks XP conversion with exact integer remainder matching `XPJar.java`:
/// `total = count + remainder; xp = total / 2; remainder = total % 2`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XpJarState {
    pub enabled: bool,
    pub remainder: u32,
    pub filters: Vec<String>,
}

impl XpJarState {
    pub fn new(enabled: bool) -> Self {
        Self { enabled, remainder: 0, filters: Vec::new() }
    }

    /// Toggle whether the jar consumes matching picked-up items.
    pub fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.enabled
    }

    /// Add or remove an item id from the destruction filter. Returns `true` if added.
    pub fn toggle_filter(&mut self, item_id: &str) -> bool {
        if let Some(idx) = self.filters.iter().position(|f| f == item_id) {
            self.filters.remove(idx);
            false
        } else {
            self.filters.push(item_id.to_string());
            true
        }
    }

    /// Whether `item_id` matches the jar's filter while enabled.
    pub fn matches(&self, item_id: &str) -> bool {
        self.enabled && self.filters.iter().any(|f| f == item_id)
    }

    /// Consume `count` matching items and return whole XP points to grant.
    pub fn consume(&mut self, count: u32) -> u32 {
        let total = count.saturating_add(self.remainder);
        self.remainder = total % 2;
        total / 2
    }
}

// ---------------------------------------------------------------------------
// Memory Crystal (`MemoryCrystalData`)
// ---------------------------------------------------------------------------

pub const MEMORY_MAX_SLOTS: usize = 10;

/// Single memory slot inside a Memory Crystal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemorySlot {
    pub handler: Option<String>,
    pub payload: Option<String>,
    pub locked: bool,
}

impl MemorySlot {
    pub fn is_empty(&self) -> bool {
        self.payload.is_none()
    }
}

/// 10-slot configuration crystal with lock & clear semantics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryCrystal {
    slots: [MemorySlot; MEMORY_MAX_SLOTS],
    selected: usize,
}

impl Default for MemoryCrystal {
    fn default() -> Self {
        Self { slots: Default::default(), selected: 0 }
    }
}

impl MemoryCrystal {
    pub fn selected_slot(&self) -> usize {
        self.selected
    }

    pub fn select(&mut self, slot: usize) {
        self.selected = slot.min(MEMORY_MAX_SLOTS - 1);
    }

    pub fn current(&self) -> &MemorySlot {
        &self.slots[self.selected]
    }

    pub fn slot(&self, idx: usize) -> Option<&MemorySlot> {
        self.slots.get(idx)
    }

    /// Save configuration data into the selected slot unless locked.
    pub fn save(&mut self, handler: impl Into<String>, payload: impl Into<String>) -> Result<(), &'static str> {
        let s = &mut self.slots[self.selected];
        if s.locked {
            return Err("Slot is locked");
        }
        s.handler = Some(handler.into());
        s.payload = Some(payload.into());
        Ok(())
    }

    /// Toggle lock on the selected slot. Returns new lock state.
    pub fn toggle_lock(&mut self) -> bool {
        let s = &mut self.slots[self.selected];
        s.locked = !s.locked;
        s.locked
    }

    /// Clear the selected slot unless locked.
    pub fn clear_selected(&mut self) -> Result<(), &'static str> {
        let s = &mut self.slots[self.selected];
        if s.locked {
            return Err("Slot is locked");
        }
        s.handler = None;
        s.payload = None;
        Ok(())
    }

    pub fn used_slots(&self) -> usize {
        self.slots.iter().filter(|s| !s.is_empty()).count()
    }
}

// ---------------------------------------------------------------------------
// Advanced Dominion Wand (`AdvancedDominionData`)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkOrder {
    First,
    Second,
}

impl LinkOrder {
    pub fn toggle(self) -> Self {
        match self {
            LinkOrder::First => LinkOrder::Second,
            LinkOrder::Second => LinkOrder::First,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            LinkOrder::First => "First",
            LinkOrder::Second => "Second",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkCount {
    Single,
    Multi,
}

impl LinkCount {
    pub fn toggle(self) -> Self {
        match self {
            LinkCount::Single => LinkCount::Multi,
            LinkCount::Multi => LinkCount::Single,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            LinkCount::Single => "Single",
            LinkCount::Multi => "Multi",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdvancedDominionState {
    pub stored_pos: Option<[i32; 3]>,
    pub stored_dim: Option<String>,
    pub stored_entity: Option<u128>,
    pub order: LinkOrder,
    pub count: LinkCount,
}

impl Default for AdvancedDominionState {
    fn default() -> Self {
        Self {
            stored_pos: None,
            stored_dim: None,
            stored_entity: None,
            order: LinkOrder::First,
            count: LinkCount::Single,
        }
    }
}

impl AdvancedDominionState {
    pub fn toggle_order(&mut self) -> LinkOrder {
        self.order = self.order.toggle();
        self.order
    }

    pub fn toggle_count(&mut self) -> LinkCount {
        self.count = self.count.toggle();
        self.count
    }

    pub fn bind_pos(&mut self, dim: impl Into<String>, pos: [i32; 3]) {
        self.stored_dim = Some(dim.into());
        self.stored_pos = Some(pos);
        self.stored_entity = None;
    }

    pub fn bind_entity(&mut self, dim: impl Into<String>, entity: u128) {
        self.stored_dim = Some(dim.into());
        self.stored_entity = Some(entity);
        self.stored_pos = None;
    }

    pub fn clear(&mut self) {
        self.stored_pos = None;
        self.stored_dim = None;
        self.stored_entity = None;
    }
}

// ---------------------------------------------------------------------------
// Reliquary Mark Data (`mark/*` + `ServerConfig.reliquary_*`)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReliquaryMark {
    Empty,
    Location { dimension: String, pos: [i32; 3] },
    Entity { uuid: u128, kind: String, name: Option<String>, is_player: bool },
    Broken,
}

impl Default for ReliquaryMark {
    fn default() -> Self {
        ReliquaryMark::Empty
    }
}

impl ReliquaryMark {
    /// Recall durability cost according to upstream `ServerConfig`.
    pub fn recall_cost(&self, cfg: &ServerConfig) -> u32 {
        match self {
            ReliquaryMark::Empty | ReliquaryMark::Broken => 0,
            ReliquaryMark::Location { .. } => cfg.reliquary_cost_location,
            ReliquaryMark::Entity { is_player: true, .. } => cfg.reliquary_cost_player,
            ReliquaryMark::Entity { is_player: false, .. } => cfg.reliquary_cost_entity,
        }
    }

    pub fn is_usable(&self) -> bool {
        matches!(self, ReliquaryMark::Location { .. } | ReliquaryMark::Entity { .. })
    }
}

// ---------------------------------------------------------------------------
// Ender Source Pool (`EnderSourceData`)
// ---------------------------------------------------------------------------

/// Per-owner global ender-linked source storage shared by all Ender Source Jars.
#[derive(Clone, Debug, Default)]
pub struct EnderSourcePool {
    balances: HashMap<u128, u32>,
    capacity: u32,
}

impl EnderSourcePool {
    pub fn new(capacity: u32) -> Self {
        Self { balances: HashMap::new(), capacity }
    }

    pub fn capacity(&self) -> u32 {
        self.capacity
    }

    pub fn get(&self, owner: u128) -> u32 {
        self.balances.get(&owner).copied().unwrap_or(0)
    }

    pub fn set(&mut self, owner: u128, amount: u32) -> u32 {
        let clamped = amount.min(self.capacity);
        self.balances.insert(owner, clamped);
        clamped
    }

    /// Add source up to capacity. Returns amount actually inserted.
    pub fn add(&mut self, owner: u128, amount: u32) -> u32 {
        let cur = self.get(owner);
        let next = cur.saturating_add(amount).min(self.capacity);
        self.balances.insert(owner, next);
        next - cur
    }

    /// Withdraw source if available. Returns amount actually withdrawn.
    pub fn take(&mut self, owner: u128, amount: u32) -> u32 {
        let cur = self.get(owner);
        let taken = cur.min(amount);
        self.balances.insert(owner, cur - taken);
        taken
    }

    pub fn can_accept(&self, owner: u128, amount: u32) -> bool {
        self.get(owner).saturating_add(amount) <= self.capacity
    }

    /// Blockstate `fill` level (`0..=11`) matching `ender_source_jar`'s 12 jar models:
    /// `0` empty, `1` sliver (`1..cap/10`), `2..=11` for `10%..=100%`.
    pub fn fill_level(&self, owner: u128) -> u8 {
        let bal = self.get(owner);
        if bal == 0 || self.capacity == 0 {
            return 0;
        }
        let step = (bal as u64 * 10) / (self.capacity as u64);
        if step == 0 {
            1
        } else {
            (step + 1).min(11) as u8
        }
    }
}

// ---------------------------------------------------------------------------
// Source Spawner (`SourceSpawner.java`)
// ---------------------------------------------------------------------------

/// Source-powered mob spawner state matching exact bytecode defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceSpawnerState {
    pub disabled: bool,
    pub delay: u32,
    pub min_spawn_delay: u32,
    pub max_spawn_delay: u32,
    pub spawn_count: u16,
    pub max_nearby_entities: u16,
    pub required_player_range: u16,
    pub spawn_range: u16,
    pub source_cost: u32,
    pub owner: Option<u128>,
}

impl Default for SourceSpawnerState {
    fn default() -> Self {
        Self {
            disabled: false,
            delay: 20,
            min_spawn_delay: 200,
            max_spawn_delay: 800,
            spawn_count: 4,
            max_nearby_entities: 6,
            required_player_range: 16,
            spawn_range: 4,
            source_cost: 500,
            owner: None,
        }
    }
}

impl SourceSpawnerState {
    /// Comparator signal `0..=15` proportional to remaining spawn delay (`getDelaySignal`).
    pub fn comparator_signal(&self) -> u8 {
        if self.disabled || self.max_spawn_delay == 0 {
            return 0;
        }
        let ratio = (self.delay.min(self.max_spawn_delay) as f32) / (self.max_spawn_delay as f32);
        ((1.0 - ratio) * 15.0).round().clamp(0.0, 15.0) as u8
    }

    /// Advance the spawner by `ticks`. Returns `true` when it should spawn entities.
    pub fn tick(&mut self, ticks: u32, player_in_range: bool, nearby_count: u16) -> bool {
        if self.disabled || !player_in_range || nearby_count >= self.max_nearby_entities {
            return false;
        }
        if self.delay > ticks {
            self.delay -= ticks;
            false
        } else {
            self.delay = 0;
            true
        }
    }

    /// Reset delay after a spawn attempt using deterministic pseudo-random seed.
    pub fn reset_delay(&mut self, seed: u64) {
        let span = self.max_spawn_delay.saturating_sub(self.min_spawn_delay);
        let offset = if span == 0 { 0 } else { (seed % (span as u64 + 1)) as u32 };
        self.delay = self.min_spawn_delay + offset;
    }
}

// ---------------------------------------------------------------------------
// Warp Nexus / Warp Index (`WarpBindData` + `WarpNexus`)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarpBind {
    pub dimension: String,
    pub pos: [i32; 3],
    pub label: String,
}

#[derive(Clone, Debug, Default)]
pub struct WarpNexusRegistry {
    nexuses: BTreeMap<(String, [i32; 3]), WarpBind>,
}

impl WarpNexusRegistry {
    pub fn register(&mut self, dimension: impl Into<String>, pos: [i32; 3], label: impl Into<String>) {
        let dim = dimension.into();
        let bind = WarpBind { dimension: dim.clone(), pos, label: label.into() };
        self.nexuses.insert((dim, pos), bind);
    }

    pub fn remove(&mut self, dimension: &str, pos: [i32; 3]) -> Option<WarpBind> {
        self.nexuses.remove(&(dimension.to_string(), pos))
    }

    pub fn list(&self) -> impl Iterator<Item = &WarpBind> {
        self.nexuses.values()
    }

    pub fn len(&self) -> usize {
        self.nexuses.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nexuses.is_empty()
    }
}

/// Whether a Warp Index can reach a bound lectern (`stabilized` ignores range and dimension).
pub fn can_open_warp_index(
    stabilized: bool,
    player_dim: &str,
    player_pos: [f64; 3],
    bind: &WarpBind,
    max_range: f64,
) -> bool {
    if stabilized {
        return true;
    }
    if player_dim != bind.dimension {
        return false;
    }
    let dx = player_pos[0] - (bind.pos[0] as f64 + 0.5);
    let dy = player_pos[1] - (bind.pos[1] as f64 + 0.5);
    let dz = player_pos[2] - (bind.pos[2] as f64 + 0.5);
    (dx * dx + dy * dy + dz * dz).sqrt() <= max_range
}

// ---------------------------------------------------------------------------
// Arcane Permanence Chunk Loading (`ChunkLoadingData`)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkLoadEntry {
    pub id: u32,
    pub owner: u128,
    pub dimension: String,
    pub chunk_x: i32,
    pub chunk_z: i32,
    pub radius: u32,
    pub ticks_until_cost: u64,
}

impl ChunkLoadEntry {
    /// Total square chunk area loaded (`(2 * radius + 1)^2`: 0->1x1, 1->3x3, 2->5x5, ...).
    pub fn chunk_count(&self) -> u32 {
        let side = self.radius * 2 + 1;
        side * side
    }
}

#[derive(Clone, Debug, Default)]
pub struct ChunkLoadRegistry {
    next_id: u32,
    entries: BTreeMap<u32, ChunkLoadEntry>,
}

impl ChunkLoadRegistry {
    pub fn add(
        &mut self,
        owner: u128,
        dimension: impl Into<String>,
        chunk_x: i32,
        chunk_z: i32,
        radius: u32,
        cfg: &ServerConfig,
    ) -> Result<u32, &'static str> {
        let current = self.for_owner(owner).count();
        if current >= cfg.chunkloading_player_limit {
            return Err("Chunk-loading ritual limit reached");
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.entries.insert(
            id,
            ChunkLoadEntry {
                id,
                owner,
                dimension: dimension.into(),
                chunk_x,
                chunk_z,
                radius,
                ticks_until_cost: cfg.chunkloading_cost_interval_ticks,
            },
        );
        Ok(id)
    }

    pub fn remove(&mut self, id: u32) -> Option<ChunkLoadEntry> {
        self.entries.remove(&id)
    }

    pub fn for_owner(&self, owner: u128) -> impl Iterator<Item = &ChunkLoadEntry> {
        self.entries.values().filter(move |e| e.owner == owner)
    }

    pub fn all(&self) -> impl Iterator<Item = &ChunkLoadEntry> {
        self.entries.values()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Tick all chunk loaders, charging owners from `pool` when interval expires.
    /// Returns IDs of entries evicted because their owner couldn't pay upkeep.
    pub fn tick_upkeep(&mut self, ticks: u64, cfg: &ServerConfig, pool: &mut EnderSourcePool) -> Vec<u32> {
        if !cfg.chunkloading_has_cost || !cfg.chunkloading_repeat_cost {
            return Vec::new();
        }
        let mut evicted = Vec::new();
        for entry in self.entries.values_mut() {
            if entry.ticks_until_cost > ticks {
                entry.ticks_until_cost -= ticks;
            } else if pool.take(entry.owner, cfg.chunkloading_cost) == cfg.chunkloading_cost {
                entry.ticks_until_cost = cfg.chunkloading_cost_interval_ticks;
            } else {
                evicted.push(entry.id);
            }
        }
        for id in &evicted {
            self.entries.remove(id);
        }
        evicted
    }
}

// ---------------------------------------------------------------------------
// Wayfinder & Retaliate tracking
// ---------------------------------------------------------------------------

/// Compute horizontal distance in blocks between a player and a wayfinder target.
pub fn wayfinder_distance(from: [f64; 3], target: [i32; 3]) -> i32 {
    let dx = from[0] - (target[0] as f64 + 0.5);
    let dz = from[2] - (target[2] as f64 + 0.5);
    (dx * dx + dz * dz).sqrt().round() as i32
}

/// Tracks the last entity that damaged each player within `retaliate_window_ticks` (5s default).
#[derive(Default, Debug)]
pub struct RetaliateTracker {
    last_hit: HashMap<u128, (i32, u64)>,
}

impl RetaliateTracker {
    pub fn record(&mut self, player: u128, attacker_id: i32, tick: u64) {
        if attacker_id > 0 {
            self.last_hit.insert(player, (attacker_id, tick));
        }
    }

    pub fn recent_attacker(&self, player: u128, now_tick: u64, window_ticks: u64) -> Option<i32> {
        let (attacker, at) = self.last_hit.get(&player).copied()?;
        if now_tick.saturating_sub(at) <= window_ticks {
            Some(attacker)
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Handy Haversack (`HaversackData`)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HaversackState {
    pub bound_dim: Option<String>,
    pub bound_pos: Option<[i32; 3]>,
    pub filters: Vec<String>,
}

impl HaversackState {
    pub fn bind(&mut self, dim: impl Into<String>, pos: [i32; 3]) {
        self.bound_dim = Some(dim.into());
        self.bound_pos = Some(pos);
    }

    pub fn is_bound(&self) -> bool {
        self.bound_dim.is_some() && self.bound_pos.is_some()
    }

    pub fn toggle_filter(&mut self, item_id: &str) -> bool {
        if let Some(idx) = self.filters.iter().position(|f| f == item_id) {
            self.filters.remove(idx);
            false
        } else {
            self.filters.push(item_id.to_string());
            true
        }
    }

    pub fn accepts(&self, item_id: &str) -> bool {
        self.is_bound() && self.filters.iter().any(|f| f == item_id)
    }
}
