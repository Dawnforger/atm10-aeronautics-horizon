//! Pure domain rules and state machines for FTB Essentials (`ftbessentials`).
//!
//! Zero Horizon types live in this module so every rule can be unit-tested
//! standalone in `tests/logic`.

use std::collections::BTreeMap;

/// Mod identifier used in Horizon namespaces and modifier ids.
pub const MOD_ID: &str = "ftbessentials";

/// Attribute modifier identifier used by `/speed`.
pub const SPEED_MODIFIER_ID: &str = "ftbessentials:speed_boost";

/// Default name used when `/home`, `/sethome`, or `/delhome` is called without a name.
pub const DEFAULT_HOME_NAME: &str = "home";

/// Default movement threshold in blocks before an active teleport warmup is cancelled.
pub const WARMUP_MOVE_THRESHOLD: f64 = 0.25;

/// Default maximum nickname length.
pub const MAX_NICKNAME_LEN: usize = 30;

/// Minimum allowed `/speed` boost percentage.
pub const SPEED_MIN_PERCENT: i32 = -100;

/// Maximum allowed `/speed` boost percentage.
pub const SPEED_MAX_PERCENT: i32 = 2000;

/// Default `/near` search radius in blocks.
pub const NEAR_DEFAULT_RADIUS: i32 = 200;

/// Default `/near` max radius fallback for non-op players.
pub const NEAR_NON_OP_MAX_RADIUS: i32 = 16;

/// Default `/jump` raycast distance in blocks.
pub const JUMP_MAX_DISTANCE: f64 = 128.0;

/// TPA request lifetime in milliseconds (60 seconds).
pub const TPA_TIMEOUT_MS: u64 = 60_000;

/// Validate a Horizon namespace/identifier string.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Saved teleport position matching upstream `TeleportPos`.
#[derive(Clone, Debug, PartialEq)]
pub struct TeleportPos {
    pub dimension: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
}

impl TeleportPos {
    pub fn new(dimension: impl Into<String>, x: f64, y: f64, z: f64, yaw: f32, pitch: f32) -> Self {
        Self {
            dimension: dimension.into(),
            x,
            y,
            z,
            yaw,
            pitch,
        }
    }

    pub fn block_coords(&self) -> [i32; 3] {
        [
            self.x.floor() as i32,
            self.y.floor() as i32,
            self.z.floor() as i32,
        ]
    }

    pub fn same_dimension(&self, other: &Self) -> bool {
        self.dimension == other.dimension
    }

    pub fn distance_sq(&self, other: &Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }

    pub fn distance_to(&self, other: &Self) -> f64 {
        self.distance_sq(other).sqrt()
    }

    pub fn format_short(&self) -> String {
        let [bx, by, bz] = self.block_coords();
        format!("{} ({}, {}, {})", self.dimension, bx, by, bz)
    }
}

/// Timed teleport command configuration (`enabled`, `cooldown` secs, `warmup` secs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimedCommandConfig {
    pub enabled: bool,
    pub cooldown_secs: u64,
    pub warmup_secs: u64,
}

impl TimedCommandConfig {
    pub const fn new(enabled: bool, cooldown_secs: u64, warmup_secs: u64) -> Self {
        Self {
            enabled,
            cooldown_secs,
            warmup_secs,
        }
    }
}

/// Dimension wildcard filter matching upstream `DimensionFilter`.
///
/// Supports exact ids (`minecraft:the_end`), prefix wildcards (`somemod:*`),
/// suffix wildcards (`*:nether`), and global wildcard (`*`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DimensionFilter {
    pub patterns: Vec<String>,
}

impl DimensionFilter {
    pub fn new(patterns: Vec<String>) -> Self {
        Self { patterns }
    }

    pub fn is_empty(&self) -> bool {
        self.patterns.is_empty()
    }

    pub fn matches(&self, dimension: &str) -> bool {
        self.patterns
            .iter()
            .any(|pattern| wildcard_matches(pattern, dimension))
    }
}

/// Match a simple glob pattern containing `*` wildcards against `text`.
pub fn wildcard_matches(pattern: &str, text: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == text;
    }
    let mut rest = text;
    if let Some(first) = parts.first() {
        if !rest.starts_with(first) {
            return false;
        }
        rest = &rest[first.len()..];
    }
    if let Some(last) = parts.last() {
        if !rest.ends_with(last) {
            return false;
        }
        rest = &rest[..rest.len() - last.len()];
    }
    for middle in &parts[1..parts.len() - 1] {
        if middle.is_empty() {
            continue;
        }
        match rest.find(middle) {
            Some(pos) => rest = &rest[pos + middle.len()..],
            None => return false,
        }
    }
    true
}

/// Mod configuration with defaults matching upstream `FTBEConfig` (2101.1.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FtbeConfig {
    pub admins_exempt_dimension_blacklists: bool,

    pub back: TimedCommandConfig,
    pub max_back: usize,
    pub back_on_death_only: bool,

    pub spawn: TimedCommandConfig,
    pub playerspawn: TimedCommandConfig,
    pub warp: TimedCommandConfig,
    pub home: TimedCommandConfig,
    pub max_homes: usize,
    pub home_min_y: i32,
    pub tpa: TimedCommandConfig,
    pub rtp: TimedCommandConfig,
    pub rtp_max_tries: u32,
    pub rtp_min_distance: i32,
    pub rtp_max_distance: i32,
    pub rtp_dimension_whitelist: DimensionFilter,
    pub rtp_dimension_blacklist: DimensionFilter,
    pub rtp_allow_custom_max: bool,
    pub rtp_allow_custom_min_max: bool,

    pub teleport_blacklist_from: DimensionFilter,
    pub teleport_blacklist_to: DimensionFilter,

    pub tpl: bool,
    pub tpx: bool,
    pub jump: bool,
    pub heal: bool,
    pub feed: bool,
    pub extinguish: bool,
    pub fly: bool,
    pub speed: bool,
    pub god: bool,
    pub invsee: bool,
    pub mute: bool,
    pub kit: bool,
    pub tp_offline: bool,

    pub kickme: bool,
    pub trashcan: bool,
    pub rec: bool,
    pub hat: bool,
    pub nick: bool,
    pub enderchest: bool,
    pub crafting: bool,
    pub stonecutter: bool,
    pub anvil: bool,
    pub smithing: bool,
    pub leaderboard: bool,
    pub near: bool,
}

impl Default for FtbeConfig {
    fn default() -> Self {
        Self {
            admins_exempt_dimension_blacklists: true,
            back: TimedCommandConfig::new(true, 30, 0),
            max_back: 10,
            back_on_death_only: false,
            spawn: TimedCommandConfig::new(true, 10, 0),
            playerspawn: TimedCommandConfig::new(true, 10, 0),
            warp: TimedCommandConfig::new(true, 10, 0),
            home: TimedCommandConfig::new(true, 10, 0),
            max_homes: 1,
            home_min_y: i32::MIN,
            tpa: TimedCommandConfig::new(true, 10, 0),
            rtp: TimedCommandConfig::new(true, 600, 0),
            rtp_max_tries: 100,
            rtp_min_distance: 500,
            rtp_max_distance: 25_000,
            rtp_dimension_whitelist: DimensionFilter::default(),
            rtp_dimension_blacklist: DimensionFilter::new(vec!["minecraft:the_end".to_owned()]),
            rtp_allow_custom_max: false,
            rtp_allow_custom_min_max: false,
            teleport_blacklist_from: DimensionFilter::default(),
            teleport_blacklist_to: DimensionFilter::default(),
            tpl: true,
            tpx: true,
            jump: true,
            heal: true,
            feed: true,
            extinguish: true,
            fly: true,
            speed: true,
            god: true,
            invsee: true,
            mute: true,
            kit: true,
            tp_offline: true,
            kickme: true,
            trashcan: true,
            rec: true,
            hat: true,
            nick: true,
            enderchest: true,
            crafting: true,
            stonecutter: true,
            anvil: true,
            smithing: true,
            leaderboard: true,
            near: true,
        }
    }
}

impl FtbeConfig {
    /// Whether a player may initiate a teleport from `from_dim` to `to_dim`.
    pub fn can_teleport(&self, from_dim: &str, to_dim: &str, is_admin: bool) -> Result<(), &'static str> {
        if is_admin && self.admins_exempt_dimension_blacklists {
            return Ok(());
        }
        if self.teleport_blacklist_from.matches(from_dim) {
            return Err("Teleporting out of this dimension is disabled.");
        }
        if self.teleport_blacklist_to.matches(to_dim) {
            return Err("Teleporting into this dimension is disabled.");
        }
        Ok(())
    }

    /// Whether `/rtp` is allowed in `dim`.
    pub fn can_rtp(&self, dim: &str, is_admin: bool) -> bool {
        if is_admin && self.admins_exempt_dimension_blacklists {
            return true;
        }
        if !self.rtp_dimension_whitelist.is_empty() && !self.rtp_dimension_whitelist.matches(dim) {
            return false;
        }
        !self.rtp_dimension_blacklist.matches(dim)
    }

    /// Validate `/rtp` distance bounds.
    pub fn validate_rtp_range(&self, min_dist: i32, max_dist: i32) -> Result<(i32, i32), &'static str> {
        if min_dist < 0 || max_dist < 0 {
            return Err("RTP distance must be non-negative.");
        }
        if max_dist < min_dist {
            return Err("Max distance must be greater than or equal to min distance.");
        }
        Ok((min_dist, max_dist))
    }
}

/// Parsed duration matching upstream `DurationInfo` (`s`, `m`, `h`, `d`, `w`, `*`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DurationSpec {
    /// `*` (indefinite / one-time).
    Indefinite,
    /// Finite duration in seconds (always >= 0).
    Seconds(u64),
}

impl DurationSpec {
    /// Parse a duration string like `30s`, `5m`, `1.5h`, `2d`, `1w`, or `*`.
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        let s = raw.trim();
        if s == "*" {
            return Ok(Self::Indefinite);
        }
        if s.len() < 2 {
            return Err("Expected duration like 30s, 5m, 2h, 1d, 1w, or *.");
        }
        let unit = s.chars().last().unwrap();
        let unit_ms: f64 = match unit {
            's' | 'S' => 1_000.0,
            'm' | 'M' => 60_000.0,
            'h' | 'H' => 3_600_000.0,
            'd' | 'D' => 86_400_000.0,
            'w' | 'W' => 604_800_000.0,
            _ => return Err("Unknown duration unit (use s, m, h, d, w, or *)."),
        };
        let num_str = &s[..s.len() - unit.len_utf8()];
        let val: f64 = num_str
            .parse()
            .map_err(|_| "Invalid duration number.")?;
        if !val.is_finite() || val < 0.0 {
            return Err("Duration must be a non-negative finite number.");
        }
        let ms = (val * unit_ms).round().max(0.0) as u64;
        Ok(Self::Seconds(ms / 1_000))
    }

    pub fn to_secs_i64(&self) -> i64 {
        match self {
            Self::Indefinite => -1,
            Self::Seconds(s) => (*s).min(i64::MAX as u64) as i64,
        }
    }

    pub fn format(&self) -> String {
        match self {
            Self::Indefinite => "indefinite".to_owned(),
            Self::Seconds(s) => format_duration_secs(*s),
        }
    }
}

/// Format seconds cleanly as e.g. `1d 2h 3m 4s`, `45s`, or `0s`.
pub fn format_duration_secs(total_secs: u64) -> String {
    if total_secs == 0 {
        return "0s".to_owned();
    }
    let days = total_secs / 86_400;
    let hours = (total_secs % 86_400) / 3_600;
    let mins = (total_secs % 3_600) / 60;
    let secs = total_secs % 60;
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if hours > 0 {
        parts.push(format!("{hours}h"));
    }
    if mins > 0 {
        parts.push(format!("{mins}m"));
    }
    if secs > 0 {
        parts.push(format!("{secs}s"));
    }
    parts.join(" ")
}

/// Format play ticks (20 ticks/sec) as `HHh MMm SSs` for leaderboard display.
pub fn format_leaderboard_time(ticks: i64) -> String {
    let total_secs = (ticks.max(0) / 20) as u64;
    let hours = total_secs / 3_600;
    let mins = (total_secs % 3_600) / 60;
    let secs = total_secs % 60;
    format!("{hours:02}h {mins:02}m {secs:02}s")
}

/// Check remaining cooldown seconds for a command or kit.
pub fn remaining_cooldown_secs(last_run_ms: Option<u64>, cooldown_secs: u64, now_ms: u64) -> u64 {
    if cooldown_secs == 0 {
        return 0;
    }
    let Some(last) = last_run_ms else {
        return 0;
    };
    let cooldown_ms = cooldown_secs.saturating_mul(1_000);
    let ready_at = last.saturating_add(cooldown_ms);
    if now_ms >= ready_at {
        0
    } else {
        let diff = ready_at - now_ms;
        diff.div_ceil(1_000)
    }
}

/// Validate a nickname string (max 30 chars). Empty string resets the nickname.
pub fn validate_nickname(raw: &str, max_len: usize) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > max_len {
        return Err(format!("Nickname too long (max {max_len} characters)."));
    }
    Ok(trimmed.to_owned())
}

/// Convert a `/speed` boost percentage into an `ADD_MULTIPLIED_BASE` modifier amount.
///
/// Upstream clamps/ranges `boost_percent` to `-100..=2000`, dividing by `100.0`.
pub fn speed_percent_to_modifier(percent: i32) -> Result<f64, &'static str> {
    if !(SPEED_MIN_PERCENT..=SPEED_MAX_PERCENT).contains(&percent) {
        return Err("Speed boost percent must be between -100 and 2000.");
    }
    Ok(f64::from(percent) / 100.0)
}

/// Clamp `/near` radius for non-ops vs ops.
pub fn resolve_near_radius(requested: i32, is_admin: bool) -> (i32, bool) {
    let r = requested.max(1);
    if is_admin {
        (r, false)
    } else if r > NEAR_NON_OP_MAX_RADIUS {
        (NEAR_NON_OP_MAX_RADIUS, true)
    } else {
        (r, false)
    }
}

/// Clean-room check for blocks that `/rtp` should not land a player on.
pub fn is_rtp_unsafe_block(block_id: &str) -> bool {
    matches!(
        block_id,
        "minecraft:air"
            | "minecraft:cave_air"
            | "minecraft:void_air"
            | "minecraft:bedrock"
            | "minecraft:water"
            | "minecraft:lava"
            | "minecraft:fire"
            | "minecraft:soul_fire"
            | "minecraft:magma_block"
            | "minecraft:cactus"
            | "minecraft:sweet_berry_bush"
            | "minecraft:powder_snow"
            | "minecraft:wither_rose"
            | "minecraft:campfire"
            | "minecraft:soul_campfire"
    ) || block_id.ends_with("_leaves")
}

/// Clean-room check for biomes that `/rtp` avoids (ocean biomes).
pub fn is_rtp_ignored_biome(biome_id: &str) -> bool {
    biome_id.contains("ocean")
}

/// Deterministic xorshift64 step.
pub fn next_u64(state: &mut u64) -> u64 {
    let mut x = if *state == 0 { 0x9E37_79B9_7F4A_7C15 } else { *state };
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// Sample a candidate `(x, z)` in the annulus `[min_dist, max_dist]` around `(center_x, center_z)`.
pub fn pick_rtp_candidate(
    rng_state: &mut u64,
    center_x: i32,
    center_z: i32,
    min_dist: i32,
    max_dist: i32,
) -> (i32, i32) {
    let min_d = min_dist.max(0) as f64;
    let max_d = max_dist.max(min_dist.max(0)) as f64;
    let u_angle = (next_u64(rng_state) as f64) / (u64::MAX as f64);
    let u_dist = (next_u64(rng_state) as f64) / (u64::MAX as f64);
    let angle = u_angle * std::f64::consts::TAU;
    let dist = min_d + (max_d - min_d) * u_dist;
    let x = center_x + (angle.cos() * dist).round() as i32;
    let z = center_z + (angle.sin() * dist).round() as i32;
    (x, z)
}

/// Player recording/streaming status matching upstream `FTBEPlayerData.RecordingStatus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecordingStatus {
    #[default]
    None,
    Recording,
    Streaming,
}

impl RecordingStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Recording => "recording",
            Self::Streaming => "streaming",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "recording" => Self::Recording,
            "streaming" => Self::Streaming,
            _ => Self::None,
        }
    }
}

/// One stored item entry in a kit (serialized item SNBT or fallback id + count).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitItem {
    pub id: String,
    pub count: u32,
    /// Optional SNBT payload for exact component preservation.
    pub snbt: Option<String>,
}

/// A named server kit matching upstream `Kit`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kit {
    pub name: String,
    pub items: Vec<KitItem>,
    /// `0` = no cooldown, `> 0` = cooldown in seconds, `-1` = one-time only.
    pub cooldown_secs: i64,
    pub autogrant: bool,
}

impl Kit {
    pub fn is_one_time(&self) -> bool {
        self.cooldown_secs < 0
    }

    pub fn cooldown_display(&self) -> String {
        if self.is_one_time() {
            "one-time".to_owned()
        } else if self.cooldown_secs == 0 {
            "none".to_owned()
        } else {
            format_duration_secs(self.cooldown_secs as u64)
        }
    }
}

/// Result of attempting to claim a kit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KitClaimCheck {
    Allowed,
    OneTimeAlreadyClaimed,
    OnCooldown { remaining_secs: u64 },
}

/// Per-player persistent state matching upstream `FTBEPlayerData`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerData {
    pub last_known_name: String,
    pub last_seen: Option<TeleportPos>,
    pub homes: BTreeMap<String, TeleportPos>,
    pub teleport_history: Vec<TeleportPos>,
    pub nickname: String,
    pub muted: bool,
    /// `None` while `muted == true` means indefinite mute.
    pub muted_until_ms: Option<u64>,
    pub fly: bool,
    pub god: bool,
    pub recording: RecordingStatus,
    pub cooldowns: BTreeMap<String, u64>,
    pub kit_claims: BTreeMap<String, u64>,
}

impl PlayerData {
    /// Push a previous position onto the teleport history stack, bounded by `max_back`.
    pub fn push_history(&mut self, pos: TeleportPos, max_back: usize) {
        if max_back == 0 {
            self.teleport_history.clear();
            return;
        }
        self.teleport_history.push(pos);
        if self.teleport_history.len() > max_back {
            let drain = self.teleport_history.len() - max_back;
            self.teleport_history.drain(0..drain);
        }
    }

    /// Pop the most recent history position for `/back`.
    pub fn pop_history(&mut self) -> Option<TeleportPos> {
        self.teleport_history.pop()
    }

    /// Set or replace a named home, respecting `max_homes` and `min_y`.
    pub fn set_home(
        &mut self,
        name: &str,
        pos: TeleportPos,
        max_homes: usize,
        min_y: i32,
    ) -> Result<(), &'static str> {
        if (pos.y.floor() as i32) < min_y {
            return Err("Cannot set home below minimum allowed Y level.");
        }
        let key = name.trim().to_ascii_lowercase();
        if key.is_empty() {
            return Err("Home name cannot be empty.");
        }
        if !self.homes.contains_key(&key) && self.homes.len() >= max_homes {
            return Err("Maximum number of homes reached.");
        }
        self.homes.insert(key, pos);
        Ok(())
    }

    pub fn get_home(&self, name: &str) -> Option<&TeleportPos> {
        self.homes.get(&name.trim().to_ascii_lowercase())
    }

    pub fn delete_home(&mut self, name: &str) -> bool {
        self.homes.remove(&name.trim().to_ascii_lowercase()).is_some()
    }

    /// Check if player is currently muted, automatically expiring timed mutes.
    pub fn check_muted(&mut self, now_ms: u64) -> Option<Option<u64>> {
        if !self.muted {
            return None;
        }
        if let Some(until) = self.muted_until_ms {
            if now_ms >= until {
                self.muted = false;
                self.muted_until_ms = None;
                return None;
            }
            let remaining = (until - now_ms).div_ceil(1_000);
            Some(Some(remaining))
        } else {
            Some(None)
        }
    }

    pub fn check_kit_claim(&self, kit: &Kit, now_ms: u64) -> KitClaimCheck {
        let key = kit.name.to_ascii_lowercase();
        let Some(&last_ms) = self.kit_claims.get(&key) else {
            return KitClaimCheck::Allowed;
        };
        if kit.is_one_time() {
            return KitClaimCheck::OneTimeAlreadyClaimed;
        }
        let rem = remaining_cooldown_secs(Some(last_ms), kit.cooldown_secs as u64, now_ms);
        if rem > 0 {
            KitClaimCheck::OnCooldown { remaining_secs: rem }
        } else {
            KitClaimCheck::Allowed
        }
    }

    pub fn mark_kit_claimed(&mut self, kit_name: &str, now_ms: u64) {
        self.kit_claims.insert(kit_name.to_ascii_lowercase(), now_ms);
    }

    pub fn reset_kit_cooldown(&mut self, kit_name: &str) -> bool {
        self.kit_claims.remove(&kit_name.to_ascii_lowercase()).is_some()
    }
}

/// Active teleport warmup entry matching upstream `WarmupCooldownTeleporter.Warmup`.
#[derive(Clone, Debug, PartialEq)]
pub struct WarmupEntry {
    pub player: u128,
    pub command_key: String,
    pub start_pos: TeleportPos,
    pub target: TeleportPos,
    pub ready_at_ms: u64,
    pub pop_history: bool,
}

/// Result of ticking active warmups.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WarmupTickResult {
    pub completed: Vec<WarmupEntry>,
    pub cancelled_moved: Vec<WarmupEntry>,
}

/// Queue of pending teleport warmups.
#[derive(Clone, Debug, Default)]
pub struct WarmupQueue {
    entries: BTreeMap<u128, WarmupEntry>,
}

impl WarmupQueue {
    pub fn schedule(&mut self, entry: WarmupEntry) {
        self.entries.insert(entry.player, entry);
    }

    pub fn cancel(&mut self, player: u128) -> Option<WarmupEntry> {
        self.entries.remove(&player)
    }

    pub fn is_pending(&self, player: u128) -> bool {
        self.entries.contains_key(&player)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Tick warmups using current online player positions.
    pub fn tick(
        &mut self,
        now_ms: u64,
        positions: &BTreeMap<u128, TeleportPos>,
        move_threshold: f64,
    ) -> WarmupTickResult {
        let mut out = WarmupTickResult::default();
        let mut remove = Vec::new();
        for (&uuid, entry) in &self.entries {
            let Some(cur) = positions.get(&uuid) else {
                remove.push(uuid);
                continue;
            };
            if !cur.same_dimension(&entry.start_pos)
                || cur.distance_to(&entry.start_pos) > move_threshold
            {
                out.cancelled_moved.push(entry.clone());
                remove.push(uuid);
            } else if now_ms >= entry.ready_at_ms {
                out.completed.push(entry.clone());
                remove.push(uuid);
            }
        }
        for uuid in remove {
            self.entries.remove(&uuid);
        }
        out
    }
}

/// Pending TPA / TPAHere request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TpaRequest {
    pub id: String,
    pub source: u128,
    pub target: u128,
    pub here: bool,
    pub created_ms: u64,
}

/// In-memory TPA request store.
#[derive(Clone, Debug, Default)]
pub struct TpaStore {
    next_id: u64,
    requests: Vec<TpaRequest>,
}

impl TpaStore {
    pub fn create(
        &mut self,
        source: u128,
        target: u128,
        here: bool,
        now_ms: u64,
    ) -> Result<TpaRequest, &'static str> {
        if source == target {
            return Err("You cannot send a teleport request to yourself.");
        }
        if self
            .requests
            .iter()
            .any(|r| r.source == source && r.target == target)
        {
            return Err("You already have a pending request to that player.");
        }
        self.next_id += 1;
        let req = TpaRequest {
            id: self.next_id.to_string(),
            source,
            target,
            here,
            created_ms: now_ms,
        };
        self.requests.push(req.clone());
        Ok(req)
    }

    /// Take an incoming request for `target` by optional `id` (defaults to most recent).
    pub fn take_for_target(&mut self, target: u128, id: Option<&str>) -> Option<TpaRequest> {
        let idx = match id {
            Some(wanted) => self
                .requests
                .iter()
                .position(|r| r.target == target && r.id == wanted)?,
            None => self.requests.iter().rposition(|r| r.target == target)?,
        };
        Some(self.requests.remove(idx))
    }

    pub fn prune_expired(&mut self, now_ms: u64, timeout_ms: u64) -> Vec<TpaRequest> {
        let mut expired = Vec::new();
        let mut keep = Vec::new();
        for req in self.requests.drain(..) {
            if now_ms.saturating_sub(req.created_ms) >= timeout_ms {
                expired.push(req);
            } else {
                keep.push(req);
            }
        }
        self.requests = keep;
        expired
    }

    pub fn remove_player(&mut self, player: u128) {
        self.requests
            .retain(|r| r.source != player && r.target != player);
    }

    pub fn clear(&mut self) {
        self.requests.clear();
    }

    pub fn len(&self) -> usize {
        self.requests.len()
    }

    pub fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }
}

/// Supported `/leaderboard` categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaderboardKind {
    Deaths,
    MobKills,
    PlayerKills,
    TimePlayed,
    DistanceWalked,
    Jumps,
}

impl LeaderboardKind {
    pub const ALL: [Self; 6] = [
        Self::Deaths,
        Self::MobKills,
        Self::PlayerKills,
        Self::TimePlayed,
        Self::DistanceWalked,
        Self::Jumps,
    ];

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "deaths" => Some(Self::Deaths),
            "mob_kills" | "mobkills" => Some(Self::MobKills),
            "player_kills" | "playerkills" => Some(Self::PlayerKills),
            "time_played" | "timeplayed" | "play_time" => Some(Self::TimePlayed),
            "distance_walked" | "walked" => Some(Self::DistanceWalked),
            "jumps" => Some(Self::Jumps),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Deaths => "deaths",
            Self::MobKills => "mob_kills",
            Self::PlayerKills => "player_kills",
            Self::TimePlayed => "time_played",
            Self::DistanceWalked => "distance_walked",
            Self::Jumps => "jumps",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Deaths => "Deaths",
            Self::MobKills => "Mob Kills",
            Self::PlayerKills => "Player Kills",
            Self::TimePlayed => "Time Played",
            Self::DistanceWalked => "Distance Walked",
            Self::Jumps => "Jumps",
        }
    }

    pub fn stat_key(self) -> &'static str {
        match self {
            Self::Deaths => "minecraft:deaths",
            Self::MobKills => "minecraft:mob_kills",
            Self::PlayerKills => "minecraft:player_kills",
            Self::TimePlayed => "minecraft:play_time",
            Self::DistanceWalked => "minecraft:walk_one_cm",
            Self::Jumps => "minecraft:jump",
        }
    }

    pub fn format_value(self, raw: i32) -> String {
        match self {
            Self::TimePlayed => format_leaderboard_time(i64::from(raw)),
            Self::DistanceWalked => format!("{:.1}m", f64::from(raw.max(0)) / 100.0),
            _ => raw.max(0).to_string(),
        }
    }
}

/// Complete persistent world data for FTB Essentials.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldData {
    pub warps: BTreeMap<String, TeleportPos>,
    pub kits: BTreeMap<String, Kit>,
    pub players: BTreeMap<u128, PlayerData>,
}

impl WorldData {
    pub fn player_mut(&mut self, uuid: u128) -> &mut PlayerData {
        self.players.entry(uuid).or_default()
    }

    pub fn player(&self, uuid: u128) -> Option<&PlayerData> {
        self.players.get(&uuid)
    }

    /// Find a player UUID by case-insensitive last known name.
    pub fn find_player_by_name(&self, name: &str) -> Option<(u128, &PlayerData)> {
        let wanted = name.trim();
        self.players
            .iter()
            .find(|(_, data)| data.last_known_name.eq_ignore_ascii_case(wanted))
            .map(|(&uuid, data)| (uuid, data))
    }

    pub fn set_warp(&mut self, name: &str, pos: TeleportPos) -> Result<(), &'static str> {
        let key = name.trim().to_ascii_lowercase();
        if key.is_empty() {
            return Err("Warp name cannot be empty.");
        }
        self.warps.insert(key, pos);
        Ok(())
    }

    pub fn get_warp(&self, name: &str) -> Option<&TeleportPos> {
        self.warps.get(&name.trim().to_ascii_lowercase())
    }

    pub fn delete_warp(&mut self, name: &str) -> bool {
        self.warps.remove(&name.trim().to_ascii_lowercase()).is_some()
    }
}

fn escape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out
}

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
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

/// Serialize `WorldData` into a deterministic, human-readable, zero-dependency TSV format.
pub fn encode_world_data(data: &WorldData) -> String {
    let mut lines = Vec::new();
    lines.push("FTBE\t1".to_owned());

    for (name, pos) in &data.warps {
        lines.push(format!(
            "WARP\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            escape_field(name),
            escape_field(&pos.dimension),
            pos.x,
            pos.y,
            pos.z,
            pos.yaw,
            pos.pitch
        ));
    }

    for (name, kit) in &data.kits {
        lines.push(format!(
            "KIT\t{}\t{}\t{}",
            escape_field(name),
            kit.cooldown_secs,
            if kit.autogrant { 1 } else { 0 }
        ));
        for item in &kit.items {
            lines.push(format!(
                "KITITEM\t{}\t{}\t{}\t{}",
                escape_field(name),
                escape_field(&item.id),
                item.count,
                escape_field(item.snbt.as_deref().unwrap_or(""))
            ));
        }
    }

    for (&uuid, p) in &data.players {
        lines.push(format!(
            "PLAYER\t{:032x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            uuid,
            escape_field(&p.last_known_name),
            escape_field(&p.nickname),
            if p.muted { 1 } else { 0 },
            p.muted_until_ms
                .map(|m| m.to_string())
                .unwrap_or_default(),
            if p.fly { 1 } else { 0 },
            if p.god { 1 } else { 0 },
            p.recording.as_str()
        ));
        if let Some(ls) = &p.last_seen {
            lines.push(format!(
                "LASTSEEN\t{:032x}\t{}\t{}\t{}\t{}\t{}\t{}",
                uuid,
                escape_field(&ls.dimension),
                ls.x,
                ls.y,
                ls.z,
                ls.yaw,
                ls.pitch
            ));
        }
        for (hname, hpos) in &p.homes {
            lines.push(format!(
                "HOME\t{:032x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                uuid,
                escape_field(hname),
                escape_field(&hpos.dimension),
                hpos.x,
                hpos.y,
                hpos.z,
                hpos.yaw,
                hpos.pitch
            ));
        }
        for hpos in &p.teleport_history {
            lines.push(format!(
                "HIST\t{:032x}\t{}\t{}\t{}\t{}\t{}\t{}",
                uuid,
                escape_field(&hpos.dimension),
                hpos.x,
                hpos.y,
                hpos.z,
                hpos.yaw,
                hpos.pitch
            ));
        }
        for (k, &v) in &p.cooldowns {
            lines.push(format!("CD\t{:032x}\t{}\t{}", uuid, escape_field(k), v));
        }
        for (k, &v) in &p.kit_claims {
            lines.push(format!("KITCLAIM\t{:032x}\t{}\t{}", uuid, escape_field(k), v));
        }
    }

    lines.join("\n")
}

/// Deserialize `WorldData` encoded by [`encode_world_data`].
pub fn decode_world_data(input: &str) -> WorldData {
    let mut out = WorldData::default();
    for line in input.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        match cols.as_slice() {
            ["WARP", name, dim, x, y, z, yaw, pitch] => {
                if let (Ok(x), Ok(y), Ok(z), Ok(yaw), Ok(pitch)) = (
                    x.parse(),
                    y.parse(),
                    z.parse(),
                    yaw.parse(),
                    pitch.parse(),
                ) {
                    out.warps.insert(
                        unescape_field(name),
                        TeleportPos::new(unescape_field(dim), x, y, z, yaw, pitch),
                    );
                }
            }
            ["KIT", name, cd, autogrant] => {
                if let Ok(cooldown_secs) = cd.parse::<i64>() {
                    let key = unescape_field(name);
                    out.kits.insert(
                        key.clone(),
                        Kit {
                            name: key,
                            items: Vec::new(),
                            cooldown_secs,
                            autogrant: *autogrant == "1",
                        },
                    );
                }
            }
            ["KITITEM", kit_name, item_id, count, snbt] => {
                if let Ok(count) = count.parse::<u32>()
                    && let Some(kit) = out.kits.get_mut(&unescape_field(kit_name))
                {
                    let snbt_raw = unescape_field(snbt);
                    kit.items.push(KitItem {
                        id: unescape_field(item_id),
                        count,
                        snbt: if snbt_raw.is_empty() {
                            None
                        } else {
                            Some(snbt_raw)
                        },
                    });
                }
            }
            ["PLAYER", uuid_hex, name, nick, muted, muted_until, fly, god, rec] => {
                if let Ok(uuid) = u128::from_str_radix(uuid_hex, 16) {
                    let p = out.player_mut(uuid);
                    p.last_known_name = unescape_field(name);
                    p.nickname = unescape_field(nick);
                    p.muted = *muted == "1";
                    p.muted_until_ms = muted_until.parse::<u64>().ok();
                    p.fly = *fly == "1";
                    p.god = *god == "1";
                    p.recording = RecordingStatus::parse(rec);
                }
            }
            ["LASTSEEN", uuid_hex, dim, x, y, z, yaw, pitch] => {
                if let (Ok(uuid), Ok(x), Ok(y), Ok(z), Ok(yaw), Ok(pitch)) = (
                    u128::from_str_radix(uuid_hex, 16),
                    x.parse(),
                    y.parse(),
                    z.parse(),
                    yaw.parse(),
                    pitch.parse(),
                ) {
                    out.player_mut(uuid).last_seen =
                        Some(TeleportPos::new(unescape_field(dim), x, y, z, yaw, pitch));
                }
            }
            ["HOME", uuid_hex, name, dim, x, y, z, yaw, pitch] => {
                if let (Ok(uuid), Ok(x), Ok(y), Ok(z), Ok(yaw), Ok(pitch)) = (
                    u128::from_str_radix(uuid_hex, 16),
                    x.parse(),
                    y.parse(),
                    z.parse(),
                    yaw.parse(),
                    pitch.parse(),
                ) {
                    out.player_mut(uuid).homes.insert(
                        unescape_field(name),
                        TeleportPos::new(unescape_field(dim), x, y, z, yaw, pitch),
                    );
                }
            }
            ["HIST", uuid_hex, dim, x, y, z, yaw, pitch] => {
                if let (Ok(uuid), Ok(x), Ok(y), Ok(z), Ok(yaw), Ok(pitch)) = (
                    u128::from_str_radix(uuid_hex, 16),
                    x.parse(),
                    y.parse(),
                    z.parse(),
                    yaw.parse(),
                    pitch.parse(),
                ) {
                    out.player_mut(uuid).teleport_history.push(TeleportPos::new(
                        unescape_field(dim),
                        x,
                        y,
                        z,
                        yaw,
                        pitch,
                    ));
                }
            }
            ["CD", uuid_hex, key, val] => {
                if let (Ok(uuid), Ok(v)) = (u128::from_str_radix(uuid_hex, 16), val.parse::<u64>())
                {
                    out.player_mut(uuid)
                        .cooldowns
                        .insert(unescape_field(key), v);
                }
            }
            ["KITCLAIM", uuid_hex, key, val] => {
                if let (Ok(uuid), Ok(v)) = (u128::from_str_radix(uuid_hex, 16), val.parse::<u64>())
                {
                    out.player_mut(uuid)
                        .kit_claims
                        .insert(unescape_field(key), v);
                }
            }
            _ => {}
        }
    }
    out
}
