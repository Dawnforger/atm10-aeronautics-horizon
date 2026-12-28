//! Pure domain rules for XyCraft Core (`xycraft_core`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.
//! Clean-room Rust rewrite matching ATM10 Aeronautics `xycraft_core-0.7.53` behavior.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "xycraft_core";

/// Shared XyCraft namespace owned by `xycraft_core`.
pub const SHARED_NS: &str = "xycraft";

/// Placeholder error item id.
pub const ITEM_ERRORED: &str = "xycraft_core:errored";

/// Placeholder error bucket item id.
pub const ITEM_ERRORED_BUCKET: &str = "xycraft_core:errored_bucket";

/// Placeholder error fluid id.
pub const FLUID_ERRORED: &str = "xycraft_core:errored";

/// Built-in level system ids (from `CoreSystems`).
pub const SYSTEM_CLEANUP: &str = "xycraft_core:cleanup_capability";
pub const SYSTEM_JANITOR: &str = "xycraft_core:janitor";

/// Default tick frequency for built-in systems (1 second = 20 ticks).
pub const DEFAULT_SYSTEM_FREQUENCY: u32 = 20;

/// Returns `true` if `id` contains only valid Minecraft resource-location characters.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
        && id.bytes().filter(|&b| b == b':').count() <= 1
}

/// Canonicalize a bare path into `<default_ns>:<path>`, leaving already-namespaced ids intact.
pub fn canonicalize_id(default_ns: &str, raw: &str) -> String {
    if raw.contains(':') {
        raw.to_string()
    } else {
        format!("{default_ns}:{raw}")
    }
}

// ---------------------------------------------------------------------------
// Colors & Palette (XyCraftColors / NotableColors / ColorUtils)
// ---------------------------------------------------------------------------

/// Core five XyCraft palette colors (exact ARGB values from `XyCraftColors`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum XyCraftColor {
    Blue,
    Green,
    Red,
    Dark,
    Light,
}

impl XyCraftColor {
    pub const ALL: [Self; 5] = [Self::Blue, Self::Green, Self::Red, Self::Dark, Self::Light];

    pub fn name(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Green => "green",
            Self::Red => "red",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn argb(self) -> u32 {
        match self {
            Self::Blue => 0xFF11_64FF,
            Self::Green => 0xFF00_FF00,
            Self::Red => 0xFFFF_0000,
            Self::Dark => 0xFF1E_1E1E,
            Self::Light => 0xFFFE_FEFE,
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "blue" => Some(Self::Blue),
            "green" => Some(Self::Green),
            "red" => Some(Self::Red),
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

/// Semantic accent colors (exact ARGB values from `NotableColors`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NotableColor {
    Creative,
    Input,
    Output,
}

impl NotableColor {
    pub fn name(self) -> &'static str {
        match self {
            Self::Creative => "creative",
            Self::Input => "input",
            Self::Output => "output",
        }
    }

    pub fn argb(self) -> u32 {
        match self {
            Self::Creative => 0xFFFF_8800,
            Self::Input => 0xFF88_BBFF,
            Self::Output => 0xFFFF_AA22,
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "creative" => Some(Self::Creative),
            "input" => Some(Self::Input),
            "output" => Some(Self::Output),
            _ => None,
        }
    }
}

/// Parse a named XyCraft/Notable color or `#RRGGBB` / `#AARRGGBB` / `0xAARRGGBB` hex string.
pub fn parse_color(raw: &str) -> Option<u32> {
    if let Some(c) = XyCraftColor::parse(raw) {
        return Some(c.argb());
    }
    if let Some(c) = NotableColor::parse(raw) {
        return Some(c.argb());
    }
    let hex = raw
        .trim()
        .strip_prefix("0x")
        .or_else(|| raw.trim().strip_prefix("0X"))
        .or_else(|| raw.trim().strip_prefix('#'))?;
    match hex.len() {
        6 => u32::from_str_radix(hex, 16).ok().map(|rgb| 0xFF00_0000 | rgb),
        8 => u32::from_str_radix(hex, 16).ok(),
        _ => None,
    }
}

/// Format an ARGB color as `#RRGGBB` (opaque) or `#AARRGGBB`.
pub fn format_color(argb: u32) -> String {
    if (argb >> 24) == 0xFF {
        format!("#{:06X}", argb & 0x00FF_FFFF)
    } else {
        format!("#{:08X}", argb)
    }
}

/// Linearly interpolate two ARGB colors with `t` clamped to `[0.0, 1.0]`.
pub fn lerp_color(from: u32, to: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let lerp_ch = |shift: u32| -> u32 {
        let a = ((from >> shift) & 0xFF) as f32;
        let b = ((to >> shift) & 0xFF) as f32;
        (a + (b - a) * t).round().clamp(0.0, 255.0) as u32
    };
    (lerp_ch(24) << 24) | (lerp_ch(16) << 16) | (lerp_ch(8) << 8) | lerp_ch(0)
}

// ---------------------------------------------------------------------------
// Config & Measuring Units (CoreServerConfig / CoreClientConfig)
// ---------------------------------------------------------------------------

/// Energy handling paradigm (`CoreServerConfig.Paradigm`, default `Xynergy`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EnergyParadigm {
    Neo,
    #[default]
    Xynergy,
}

impl EnergyParadigm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Neo => "Neo",
            Self::Xynergy => "Xynergy",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "neo" => Some(Self::Neo),
            "xynergy" => Some(Self::Xynergy),
            _ => None,
        }
    }
}

/// Fluid display unit (`CoreClientConfig.MeasuringUnit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MeasuringUnit {
    #[default]
    Buckets,
    Liters,
    Units,
}

impl MeasuringUnit {
    pub fn name(self) -> &'static str {
        match self {
            Self::Buckets => "Bucket",
            Self::Liters => "Liter",
            Self::Units => "Units",
        }
    }

    pub fn unit_suffix(self) -> &'static str {
        match self {
            Self::Buckets => "B",
            Self::Liters => "L",
            Self::Units => "",
        }
    }

    pub fn milli_suffix(self) -> &'static str {
        match self {
            Self::Buckets => "mB",
            Self::Liters => "mL",
            Self::Units => "",
        }
    }

    /// Format a fluid quantity expressed in millibuckets (1000 = 1 bucket/liter).
    pub fn format_amount(self, milli_amount: u64) -> String {
        match self {
            Self::Units => milli_amount.to_string(),
            Self::Buckets | Self::Liters => {
                if milli_amount >= 1000 && milli_amount % 1000 == 0 {
                    format!("{}{}", milli_amount / 1000, self.unit_suffix())
                } else {
                    format!("{}{}", milli_amount, self.milli_suffix())
                }
            }
        }
    }
}

/// Server config mirroring `CoreServerConfig`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreServerConfig {
    pub energy_paradigm: EnergyParadigm,
}

impl Default for CoreServerConfig {
    fn default() -> Self {
        Self {
            energy_paradigm: EnergyParadigm::Xynergy,
        }
    }
}

/// Client config mirroring `CoreClientConfig` with exact defaults and bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct CoreClientConfig {
    /// Ticks between actuator block breaks (`[0, 5]`, default `2`).
    pub actuator_pickup_delay: u32,
    /// UI lerp speed per tick (`[0.001, 4.0]`, default `0.015`).
    pub ui_interpolation_rate: f64,
    pub fluid_unit: MeasuringUnit,
    pub show_item_tags: bool,
    pub show_reload_message: bool,
    pub show_hidden_recipes: bool,
    pub show_blockstate_counts: bool,
}

impl Default for CoreClientConfig {
    fn default() -> Self {
        Self {
            actuator_pickup_delay: 2,
            ui_interpolation_rate: 0.015,
            fluid_unit: MeasuringUnit::Buckets,
            show_item_tags: false,
            show_reload_message: true,
            show_hidden_recipes: false,
            show_blockstate_counts: false,
        }
    }
}

impl CoreClientConfig {
    pub fn set_actuator_pickup_delay(&mut self, ticks: u32) {
        self.actuator_pickup_delay = ticks.min(5);
    }

    pub fn set_ui_interpolation_rate(&mut self, rate: f64) {
        if rate.is_finite() {
            self.ui_interpolation_rate = rate.clamp(0.001, 4.0);
        }
    }
}

// ---------------------------------------------------------------------------
// Energy Storage (EnergyStorage / TransferAction)
// ---------------------------------------------------------------------------

/// Whether a container transfer mutates state or only previews the amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferAction {
    Execute,
    Simulate,
}

impl TransferAction {
    pub fn is_executing(self) -> bool {
        matches!(self, Self::Execute)
    }
}

/// Single-slot energy buffer matching `tv.soaryn.xycraft.core.utils.protocontainer.energy.EnergyStorage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnergyStorage {
    energy: i32,
    capacity: i32,
    max_insert: i32,
    max_extract: i32,
}

impl EnergyStorage {
    pub fn new(capacity: i32, max_insert: i32, max_extract: i32, initial_energy: i32) -> Self {
        let cap = capacity.max(0);
        Self {
            capacity: cap,
            max_insert: max_insert.max(0),
            max_extract: max_extract.max(0),
            energy: initial_energy.clamp(0, cap),
        }
    }

    pub fn uniform(capacity: i32) -> Self {
        Self::new(capacity, capacity, capacity, 0)
    }

    pub fn with_transfer_limit(capacity: i32, max_transfer: i32) -> Self {
        Self::new(capacity, max_transfer, max_transfer, 0)
    }

    pub fn energy(&self) -> i32 {
        self.energy
    }

    pub fn capacity(&self) -> i32 {
        self.capacity
    }

    pub fn max_insert(&self) -> i32 {
        self.max_insert
    }

    pub fn max_extract(&self) -> i32 {
        self.max_extract
    }

    pub fn allows_insertion(&self) -> bool {
        self.max_insert > 0
    }

    pub fn allows_extraction(&self) -> bool {
        self.max_extract > 0
    }

    pub fn fill_ratio(&self) -> f32 {
        if self.capacity <= 0 {
            0.0
        } else {
            (self.energy as f32 / self.capacity as f32).clamp(0.0, 1.0)
        }
    }

    pub fn insert(&mut self, amount: i32, action: TransferAction) -> i32 {
        if !self.allows_insertion() || amount <= 0 {
            return 0;
        }
        let room = (self.capacity - self.energy).max(0);
        let accepted = room.min(self.max_insert).min(amount);
        if action.is_executing() {
            self.energy += accepted;
        }
        accepted
    }

    pub fn extract(&mut self, amount: i32, action: TransferAction) -> i32 {
        if !self.allows_extraction() || amount <= 0 {
            return 0;
        }
        let taken = self.energy.min(self.max_extract).min(amount);
        if action.is_executing() {
            self.energy -= taken;
        }
        taken
    }

    pub fn set_energy(&mut self, value: i32) {
        self.energy = value.clamp(0, self.capacity);
    }

    /// Transfer up to `max_amount` from `self` into `target`.
    pub fn transfer_to(&mut self, target: &mut Self, max_amount: i32) -> i32 {
        let preview = self.extract(max_amount, TransferAction::Simulate);
        let accepted = target.insert(preview, TransferAction::Simulate);
        if accepted <= 0 {
            return 0;
        }
        self.extract(accepted, TransferAction::Execute);
        target.insert(accepted, TransferAction::Execute)
    }
}

// ---------------------------------------------------------------------------
// Player Stages (CoreStages / PlayerStageAttachment / StageCommand)
// ---------------------------------------------------------------------------

/// Per-player stage progression store mirroring `PlayerStageAttachment`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayerStages {
    /// Registered stage ids that `unlock all` applies to.
    known_stages: BTreeSet<String>,
    /// Unlocked stages per player UUID.
    unlocked: BTreeMap<u128, BTreeSet<String>>,
}

impl PlayerStages {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_stage(&mut self, stage_id: &str) -> bool {
        if !is_valid_id(stage_id) {
            return false;
        }
        self.known_stages.insert(canonicalize_id(MOD_ID, stage_id))
    }

    pub fn known_stages(&self) -> Vec<&str> {
        self.known_stages.iter().map(String::as_str).collect()
    }

    pub fn unlock(&mut self, player: u128, stage_id: &str) -> bool {
        if !is_valid_id(stage_id) {
            return false;
        }
        let id = canonicalize_id(MOD_ID, stage_id);
        self.known_stages.insert(id.clone());
        self.unlocked.entry(player).or_default().insert(id)
    }

    pub fn lock(&mut self, player: u128, stage_id: &str) -> bool {
        let id = canonicalize_id(MOD_ID, stage_id);
        self.unlocked
            .get_mut(&player)
            .is_some_and(|set| set.remove(&id))
    }

    pub fn unlock_all(&mut self, player: u128) -> usize {
        let set = self.unlocked.entry(player).or_default();
        let before = set.len();
        for stage in &self.known_stages {
            set.insert(stage.clone());
        }
        set.len() - before
    }

    pub fn lock_all(&mut self, player: u128) -> usize {
        self.unlocked
            .remove(&player)
            .map_or(0, |set| set.len())
    }

    pub fn has_stage(&self, player: u128, stage_id: &str) -> bool {
        let id = canonicalize_id(MOD_ID, stage_id);
        self.unlocked
            .get(&player)
            .is_some_and(|set| set.contains(&id))
    }

    pub fn list(&self, player: u128) -> Vec<&str> {
        self.unlocked
            .get(&player)
            .map(|set| set.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// Level Systems & Block Tick Queues (CoreSystems / SystemCommand / ServerBlockTickSystem)
// ---------------------------------------------------------------------------

/// Format a tick interval using `SystemCommand`'s conventions (`20 -> "1s"`, `5 -> "5t"`, `n -> "{n}t"`).
pub fn format_frequency(ticks: u32) -> String {
    match ticks {
        20 => "1s".to_string(),
        5 => "5t".to_string(),
        n => format!("{n}t"),
    }
}

/// Parse a tick interval string (`"1s"`, `"20t"`, `"20"`, `"5t"`), clamped to `>= 1`.
pub fn parse_frequency(raw: &str) -> Option<u32> {
    let s = raw.trim().to_ascii_lowercase();
    if let Some(secs) = s.strip_suffix('s') {
        let n: u32 = secs.parse().ok()?;
        n.checked_mul(20).filter(|&v| v > 0)
    } else if let Some(ticks) = s.strip_suffix('t') {
        ticks.parse::<u32>().ok().filter(|&v| v > 0)
    } else {
        s.parse::<u32>().ok().filter(|&v| v > 0)
    }
}

/// Runtime state for a single level system (`cleanup_capability`, `janitor`, etc.).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemState {
    pub id: String,
    pub enabled: bool,
    pub frequency_ticks: u32,
    pub total_ticks: u64,
    pub queue: BlockTickQueue,
}

impl SystemState {
    pub fn new(id: impl Into<String>, enabled: bool, frequency_ticks: u32) -> Self {
        Self {
            id: id.into(),
            enabled,
            frequency_ticks: frequency_ticks.max(1),
            total_ticks: 0,
            queue: BlockTickQueue::default(),
        }
    }

    pub fn is_due(&self, server_tick: u64) -> bool {
        self.enabled && self.frequency_ticks > 0 && server_tick % u64::from(self.frequency_ticks) == 0
    }

    pub fn set_frequency(&mut self, ticks: u32) -> bool {
        if ticks == 0 {
            return false;
        }
        self.frequency_ticks = ticks;
        true
    }
}

/// Chunk-indexed queued block positions mirroring `BlockTickSystemLevelAttachment`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlockTickQueue {
    chunks: BTreeMap<(i32, i32), BTreeSet<[i32; 3]>>,
}

impl BlockTickQueue {
    pub fn chunk_of(pos: [i32; 3]) -> (i32, i32) {
        (pos[0].div_euclid(16), pos[2].div_euclid(16))
    }

    pub fn add(&mut self, pos: [i32; 3]) -> bool {
        self.chunks
            .entry(Self::chunk_of(pos))
            .or_default()
            .insert(pos)
    }

    pub fn remove(&mut self, pos: [i32; 3]) -> bool {
        let key = Self::chunk_of(pos);
        let removed = self
            .chunks
            .get_mut(&key)
            .is_some_and(|set| set.remove(&pos));
        if self.chunks.get(&key).is_some_and(BTreeSet::is_empty) {
            self.chunks.remove(&key);
        }
        removed
    }

    pub fn contains(&self, pos: [i32; 3]) -> bool {
        self.chunks
            .get(&Self::chunk_of(pos))
            .is_some_and(|set| set.contains(&pos))
    }

    pub fn len(&self) -> usize {
        self.chunks.values().map(BTreeSet::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn clear_chunk(&mut self, chunk: (i32, i32)) -> usize {
        self.chunks.remove(&chunk).map_or(0, |s| s.len())
    }

    /// Drain all queued positions in deterministic order.
    pub fn drain_all(&mut self) -> Vec<[i32; 3]> {
        let mut out = Vec::new();
        for set in self.chunks.values() {
            out.extend(set.iter().copied());
        }
        self.chunks.clear();
        out
    }
}

/// Registry of XyCraft Core level systems (`CoreSystems`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemRegistry {
    systems: BTreeMap<String, SystemState>,
}

impl Default for SystemRegistry {
    fn default() -> Self {
        let mut systems = BTreeMap::new();
        systems.insert(
            SYSTEM_CLEANUP.to_string(),
            SystemState::new(SYSTEM_CLEANUP, true, DEFAULT_SYSTEM_FREQUENCY),
        );
        systems.insert(
            SYSTEM_JANITOR.to_string(),
            SystemState::new(SYSTEM_JANITOR, true, DEFAULT_SYSTEM_FREQUENCY),
        );
        Self { systems }
    }
}

impl SystemRegistry {
    pub fn get(&self, id: &str) -> Option<&SystemState> {
        let key = canonicalize_id(MOD_ID, id);
        self.systems.get(&key)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut SystemState> {
        let key = canonicalize_id(MOD_ID, id);
        self.systems.get_mut(&key)
    }

    pub fn ids(&self) -> Vec<&str> {
        self.systems.keys().map(String::as_str).collect()
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Option<bool> {
        let sys = self.get_mut(id)?;
        sys.enabled = enabled;
        Some(sys.enabled)
    }

    pub fn set_frequency(&mut self, id: &str, ticks: u32) -> Option<u32> {
        if ticks == 0 {
            return None;
        }
        let sys = self.get_mut(id)?;
        sys.frequency_ticks = ticks;
        Some(sys.frequency_ticks)
    }

    /// Run all due systems for `server_tick`, returning `(system_id, drained_positions)` pairs.
    pub fn tick_due(&mut self, server_tick: u64) -> Vec<(String, Vec<[i32; 3]>)> {
        let mut ran = Vec::new();
        for sys in self.systems.values_mut() {
            if sys.is_due(server_tick) {
                sys.total_ticks += 1;
                let positions = sys.queue.drain_all();
                ran.push((sys.id.clone(), positions));
            }
        }
        ran
    }
}

// ---------------------------------------------------------------------------
// Fast Volume Lookup (HydrationVolume / RainShield / FastVolumeLookup)
// ---------------------------------------------------------------------------

/// Axis-aligned integer block volume `[min..=max]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VolumeBox {
    pub min: [i32; 3],
    pub max: [i32; 3],
}

impl VolumeBox {
    pub fn new(a: [i32; 3], b: [i32; 3]) -> Self {
        Self {
            min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
            max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
        }
    }

    pub fn from_radius(center: [i32; 3], rx: i32, ry: i32, rz: i32) -> Self {
        let (rx, ry, rz) = (rx.max(0), ry.max(0), rz.max(0));
        Self::new(
            [center[0] - rx, center[1] - ry, center[2] - rz],
            [center[0] + rx, center[1] + ry, center[2] + rz],
        )
    }

    pub fn contains(&self, pos: [i32; 3]) -> bool {
        pos[0] >= self.min[0]
            && pos[0] <= self.max[0]
            && pos[1] >= self.min[1]
            && pos[1] <= self.max[1]
            && pos[2] >= self.min[2]
            && pos[2] <= self.max[2]
    }

    pub fn block_count(&self) -> u64 {
        let dx = (i64::from(self.max[0]) - i64::from(self.min[0]) + 1) as u64;
        let dy = (i64::from(self.max[1]) - i64::from(self.min[1]) + 1) as u64;
        let dz = (i64::from(self.max[2]) - i64::from(self.min[2]) + 1) as u64;
        dx * dy * dz
    }

    pub fn chunk_bounds(&self) -> ((i32, i32), (i32, i32)) {
        (
            (self.min[0].div_euclid(16), self.min[2].div_euclid(16)),
            (self.max[0].div_euclid(16), self.max[2].div_euclid(16)),
        )
    }
}

/// Chunk-indexed 3D volume registry backing `HydrationVolume` and rain shields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VolumeRegistry {
    volumes: BTreeMap<[i32; 3], VolumeBox>,
    by_chunk: BTreeMap<(i32, i32), BTreeSet<[i32; 3]>>,
}

impl VolumeRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, origin: [i32; 3], volume: VolumeBox) {
        self.remove(origin);
        let ((cx0, cz0), (cx1, cz1)) = volume.chunk_bounds();
        for cx in cx0..=cx1 {
            for cz in cz0..=cz1 {
                self.by_chunk.entry((cx, cz)).or_default().insert(origin);
            }
        }
        self.volumes.insert(origin, volume);
    }

    pub fn remove(&mut self, origin: [i32; 3]) -> Option<VolumeBox> {
        let old = self.volumes.remove(&origin)?;
        let ((cx0, cz0), (cx1, cz1)) = old.chunk_bounds();
        for cx in cx0..=cx1 {
            for cz in cz0..=cz1 {
                let key = (cx, cz);
                if let Some(set) = self.by_chunk.get_mut(&key) {
                    set.remove(&origin);
                    if set.is_empty() {
                        self.by_chunk.remove(&key);
                    }
                }
            }
        }
        Some(old)
    }

    pub fn contains_pos(&self, pos: [i32; 3]) -> bool {
        let chunk = (pos[0].div_euclid(16), pos[2].div_euclid(16));
        let Some(origins) = self.by_chunk.get(&chunk) else {
            return false;
        };
        origins
            .iter()
            .filter_map(|o| self.volumes.get(o))
            .any(|v| v.contains(pos))
    }

    pub fn find_owners(&self, pos: [i32; 3]) -> Vec<[i32; 3]> {
        let chunk = (pos[0].div_euclid(16), pos[2].div_euclid(16));
        let Some(origins) = self.by_chunk.get(&chunk) else {
            return Vec::new();
        };
        origins
            .iter()
            .copied()
            .filter(|o| self.volumes.get(o).is_some_and(|v| v.contains(pos)))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.volumes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.volumes.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Connected Texture Adjacency (ConnectedTextureModel$Adjacency)
// ---------------------------------------------------------------------------

/// Connected-texture corner tile selector matching `ConnectedTextureModel$Adjacency`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Adjacency {
    None,
    Horizontal,
    Vertical,
    BothWithCorner,
    BothNoCorner,
}

impl Adjacency {
    pub fn classify(horizontal: bool, vertical: bool, corner: bool) -> Self {
        match (horizontal, vertical, corner) {
            (false, false, _) => Self::None,
            (true, false, _) => Self::Horizontal,
            (false, true, _) => Self::Vertical,
            (true, true, true) => Self::BothWithCorner,
            (true, true, false) => Self::BothNoCorner,
        }
    }

    /// Sprite sheet index (`0` = base texture, `1` = connected atlas sheet).
    pub fn texture_index(self) -> u8 {
        match self {
            Self::None => 0,
            _ => 1,
        }
    }

    /// Pixel-space UV window `[u0, v0, u1, v1]` in `[0, 16]` matching `ConnectedTextureModel$Adjacency`.
    pub fn uv_window(self) -> [u8; 4] {
        match self {
            Self::None => [0, 0, 16, 16],
            Self::Horizontal => [8, 0, 16, 8],
            Self::Vertical => [0, 8, 8, 16],
            Self::BothWithCorner => [0, 0, 8, 8],
            Self::BothNoCorner => [8, 8, 16, 16],
        }
    }

    /// Remap a `[u0, v0, u1, v1]` rect in `[0.0, 16.0]` into this tile's UV region.
    pub fn remap(self, uv: [f32; 4]) -> [f32; 4] {
        let [tu0, tv0, tu1, tv1] = self.uv_window().map(f32::from);
        let map_u = |u: f32| tu0 + (tu1 - tu0) * (u / 16.0);
        let map_v = |v: f32| tv0 + (tv1 - tv0) * (v / 16.0);
        [map_u(uv[0]), map_v(uv[1]), map_u(uv[2]), map_v(uv[3])]
    }
}

// ---------------------------------------------------------------------------
// Multiblock Cuboid Rules (CuboidDescriptor / BlockUsage / FormationRules)
// ---------------------------------------------------------------------------

/// Role of a block position inside a cuboid multiblock (`BlockUsage`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockUsage {
    Corner,
    Edge,
    Wall,
    Inner,
}

/// Cuboid multiblock shape descriptor matching `CuboidDescriptor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CuboidDescriptor {
    pub volume: VolumeBox,
}

impl CuboidDescriptor {
    pub fn new(a: [i32; 3], b: [i32; 3]) -> Self {
        Self {
            volume: VolumeBox::new(a, b),
        }
    }

    pub fn dimensions(&self) -> [i32; 3] {
        [
            self.volume.max[0] - self.volume.min[0] + 1,
            self.volume.max[1] - self.volume.min[1] + 1,
            self.volume.max[2] - self.volume.min[2] + 1,
        ]
    }

    /// True if all three axes are at least `min_side` (typically 3 for hollow tanks/reactors).
    pub fn is_valid_size(&self, min_side: i32, max_side: i32) -> bool {
        self.dimensions()
            .into_iter()
            .all(|d| d >= min_side && d <= max_side)
    }

    /// Classify a position inside the cuboid, or `None` if outside.
    pub fn usage_at(&self, pos: [i32; 3]) -> Option<BlockUsage> {
        if !self.volume.contains(pos) {
            return None;
        }
        let on_boundary = (0..3)
            .filter(|&i| pos[i] == self.volume.min[i] || pos[i] == self.volume.max[i])
            .count();
        Some(match on_boundary {
            3 => BlockUsage::Corner,
            2 => BlockUsage::Edge,
            1 => BlockUsage::Wall,
            _ => BlockUsage::Inner,
        })
    }
}

// ---------------------------------------------------------------------------
// Pipe / Xynergy Network Graph (PipeNetwork / splitUpGraph)
// ---------------------------------------------------------------------------

/// Clean-room undirected pipe/xynergy connectivity graph (replaces `jgrapht-core`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PipeNetwork {
    adjacency: BTreeMap<[i32; 3], BTreeSet<[i32; 3]>>,
}

impl PipeNetwork {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, pos: [i32; 3]) -> bool {
        if self.adjacency.contains_key(&pos) {
            return false;
        }
        self.adjacency.insert(pos, BTreeSet::new());
        true
    }

    pub fn connect(&mut self, a: [i32; 3], b: [i32; 3]) -> bool {
        if a == b {
            return false;
        }
        self.adjacency.entry(a).or_default().insert(b);
        self.adjacency.entry(b).or_default().insert(a);
        true
    }

    /// Connect `pos` to any existing orthogonally adjacent nodes (`±X, ±Y, ±Z`).
    pub fn add_and_link_orthogonal(&mut self, pos: [i32; 3]) -> usize {
        self.add_node(pos);
        let mut links = 0;
        for delta in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ] {
            let neighbor = [pos[0] + delta[0], pos[1] + delta[1], pos[2] + delta[2]];
            if self.adjacency.contains_key(&neighbor) {
                self.connect(pos, neighbor);
                links += 1;
            }
        }
        links
    }

    pub fn remove_node(&mut self, pos: [i32; 3]) -> bool {
        let Some(neighbors) = self.adjacency.remove(&pos) else {
            return false;
        };
        for n in neighbors {
            if let Some(adj) = self.adjacency.get_mut(&n) {
                adj.remove(&pos);
            }
        }
        true
    }

    pub fn node_count(&self) -> usize {
        self.adjacency.len()
    }

    pub fn edge_count(&self) -> usize {
        self.adjacency.values().map(BTreeSet::len).sum::<usize>() / 2
    }

    pub fn are_connected(&self, start: [i32; 3], goal: [i32; 3]) -> bool {
        if !self.adjacency.contains_key(&start) || !self.adjacency.contains_key(&goal) {
            return false;
        }
        if start == goal {
            return true;
        }
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        visited.insert(start);
        queue.push_back(start);
        while let Some(cur) = queue.pop_front() {
            if let Some(neighbors) = self.adjacency.get(&cur) {
                for &n in neighbors {
                    if n == goal {
                        return true;
                    }
                    if visited.insert(n) {
                        queue.push_back(n);
                    }
                }
            }
        }
        false
    }

    /// Partition the graph into sorted connected components (parity with `PipeNetwork.splitUpGraph`).
    pub fn components(&self) -> Vec<Vec<[i32; 3]>> {
        let mut visited = BTreeSet::new();
        let mut comps = Vec::new();
        for &node in self.adjacency.keys() {
            if !visited.insert(node) {
                continue;
            }
            let mut comp = Vec::new();
            let mut queue = VecDeque::new();
            queue.push_back(node);
            while let Some(cur) = queue.pop_front() {
                comp.push(cur);
                if let Some(neighbors) = self.adjacency.get(&cur) {
                    for &n in neighbors {
                        if visited.insert(n) {
                            queue.push_back(n);
                        }
                    }
                }
            }
            comp.sort();
            comps.push(comp);
        }
        comps
    }
}

/// Parse common command boolean literals (`true`/`false`/`on`/`off`).
pub fn parse_bool(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "enabled" | "on" | "1" => Some(true),
        "false" | "disabled" | "off" | "0" => Some(false),
        _ => None,
    }
}
