//! Pure domain rules for Jumpy Boats (`jumpboat`) with zero Horizon types.
//!
//! Clean-room Rust rewrite matching the behavior and configuration contract of
//! `jumpboat-1.21.0-1.0.5` (`cy.jdkdigital.jumpboat.{Config, JumpBoat, mixin.MixinBoat}`).

/// Mod identifier used in Horizon namespaces and payload channels.
pub const MOD_ID: &str = "jumpboat";

/// NeoForge-compatible server config file name under `config/`.
pub const CONFIG_FILE_NAME: &str = "jumpboat-server.toml";

/// Serverbound play payload channel fired when the player releases jump while steering a boat.
pub const JUMP_PAYLOAD_CHANNEL: &str = "jumpboat:jump";

/// Vanilla sound event played when jumping out of water.
pub const SPLASH_SOUND: &str = "minecraft:entity.player.splash";

/// Volume passed to `playSound` for water jump splash (matches `MixinBoat.handleStartJump`).
pub const SPLASH_VOLUME: f32 = 0.4;

/// Pitch passed to `playSound` for water jump splash (matches `MixinBoat.handleStartJump`).
pub const SPLASH_PITCH: f32 = 1.0;

/// Default `Common.jumpHeightInWater` modifier from `Config$General`.
pub const DEFAULT_JUMP_HEIGHT_IN_WATER: f64 = 0.4;

/// Default `Common.jumpHeightOnLand` modifier from `Config$General`.
pub const DEFAULT_JUMP_HEIGHT_ON_LAND: f64 = 0.3;

/// Minimum allowed jump height modifier (`defineInRange(..., 0.0, Integer.MAX_VALUE)`).
pub const MIN_JUMP_HEIGHT: f64 = 0.0;

/// Maximum allowed jump height modifier (`Integer.MAX_VALUE` from `Config$General`).
pub const MAX_JUMP_HEIGHT: f64 = 2_147_483_647.0;

/// Minimum `boostLevel` accepted by `onPlayerJump(int boostLevel)`.
pub const MIN_BOOST_LEVEL: i32 = 0;

/// Maximum `boostLevel` accepted by `onPlayerJump(int boostLevel)`.
pub const MAX_BOOST_LEVEL: i32 = 100;

/// Anti-spam cooldown (in server ticks) enforced on serverbound jump payload requests.
pub const DEFAULT_JUMP_COOLDOWN_TICKS: u64 = 4;

/// Maximum number of per-boat jump state entries retained before pruning stale ones.
pub const MAX_TRACKED_BOATS: usize = 512;

/// Lowercase Horizon Options > Mods setting key for `jumpHeightInWater`.
pub const SETTING_WATER_KEY: &str = "jump_height_in_water";

/// Lowercase Horizon Options > Mods setting key for `jumpHeightOnLand`.
pub const SETTING_LAND_KEY: &str = "jump_height_on_land";

/// Practical upper bound for the Options > Mods UI slider (commands/TOML accept full `MAX_JUMP_HEIGHT`).
pub const SETTING_MAX_JUMP_HEIGHT: f64 = 2.0;

/// Step size for the Options > Mods UI sliders.
pub const SETTING_STEP_JUMP_HEIGHT: f64 = 0.05;

/// HUD element ID for the clean-room riding jump-charge bar.
pub const HUD_BAR_ELEMENT_ID: &str = "jumpboat:jump_bar";

/// Parent vanilla HUD layer for the riding jump-charge bar (hidden by F1).
pub const HUD_BAR_PARENT_LAYER: &str = "minecraft:hotbar";

/// Layer above which the riding jump-charge bar is ordered.
pub const HUD_BAR_ABOVE_LAYER: &str = "minecraft:contextual_info_bar";

/// Clean-room English labels and tooltips registered via `ClientHost::set_translations`.
pub const EN_US_TRANSLATIONS: [(&str, &str); 4] = [
    ("jumpboat.config.jump_height_in_water", "Jump Height in Water"),
    (
        "jumpboat.config.jump_height_in_water.tooltip",
        "Upward velocity modifier when jumping a boat from water (default 0.4).",
    ),
    ("jumpboat.config.jump_height_on_land", "Jump Height on Land"),
    (
        "jumpboat.config.jump_height_on_land.tooltip",
        "Upward velocity modifier when jumping a boat on land (default 0.3).",
    ),
];

/// Validate a Horizon-style mod/channel identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Errors produced when validating or parsing `JumpConfig`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
    /// A jump height value was NaN or infinite.
    NonFinite,
    /// A jump height value was outside `[MIN_JUMP_HEIGHT, MAX_JUMP_HEIGHT]`.
    OutOfRange,
    /// A TOML line could not be parsed.
    ParseError(String),
}

impl core::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NonFinite => f.write_str("jump height must be a finite number"),
            Self::OutOfRange => {
                write!(f, "jump height must be within {MIN_JUMP_HEIGHT}..={MAX_JUMP_HEIGHT}")
            }
            Self::ParseError(msg) => write!(f, "invalid config: {msg}"),
        }
    }
}

/// Server configuration matching `cy.jdkdigital.jumpboat.Config$General`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JumpConfig {
    /// Vertical boost multiplier while floating in water (`Common.jumpHeightInWater`).
    pub jump_height_in_water: f64,
    /// Vertical boost multiplier while grounded on land (`Common.jumpHeightOnLand`).
    pub jump_height_on_land: f64,
}

impl Default for JumpConfig {
    fn default() -> Self {
        Self {
            jump_height_in_water: DEFAULT_JUMP_HEIGHT_IN_WATER,
            jump_height_on_land: DEFAULT_JUMP_HEIGHT_ON_LAND,
        }
    }
}

impl JumpConfig {
    /// Validate a single jump height modifier against `[0.0, 2_147_483_647.0]`.
    pub fn validate_height(value: f64) -> Result<f64, ConfigError> {
        if !value.is_finite() {
            return Err(ConfigError::NonFinite);
        }
        if !(MIN_JUMP_HEIGHT..=MAX_JUMP_HEIGHT).contains(&value) {
            return Err(ConfigError::OutOfRange);
        }
        Ok(value)
    }

    /// Return a copy with `jump_height_in_water` updated after range validation.
    pub fn with_water(mut self, value: f64) -> Result<Self, ConfigError> {
        self.jump_height_in_water = Self::validate_height(value)?;
        Ok(self)
    }

    /// Return a copy with `jump_height_on_land` updated after range validation.
    pub fn with_land(mut self, value: f64) -> Result<Self, ConfigError> {
        self.jump_height_on_land = Self::validate_height(value)?;
        Ok(self)
    }

    /// Format this config as a NeoForge-compatible TOML document.
    pub fn to_toml(&self) -> String {
        format!(
            "[Common]\n\
             # Vertical boost multiplier while floating in water.\n\
             # Default: {DEFAULT_JUMP_HEIGHT_IN_WATER}\n\
             # Range: {MIN_JUMP_HEIGHT} ~ {MAX_JUMP_HEIGHT}\n\
             jumpHeightInWater = {}\n\
             # Vertical boost multiplier while grounded on land.\n\
             # Default: {DEFAULT_JUMP_HEIGHT_ON_LAND}\n\
             # Range: {MIN_JUMP_HEIGHT} ~ {MAX_JUMP_HEIGHT}\n\
             jumpHeightOnLand = {}\n",
            format_f64(self.jump_height_in_water),
            format_f64(self.jump_height_on_land),
        )
    }

    /// Parse a NeoForge-style TOML config document, keeping defaults for omitted keys.
    pub fn parse_toml(input: &str) -> Result<Self, ConfigError> {
        let mut cfg = Self::default();
        let mut in_common = true;
        for (line_no, raw_line) in input.lines().enumerate() {
            let line = strip_toml_comment(raw_line).trim();
            if line.is_empty() {
                continue;
            }
            if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                in_common = section.trim().eq_ignore_ascii_case("Common");
                continue;
            }
            if !in_common {
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once('=') else {
                return Err(ConfigError::ParseError(format!("line {}: expected key = value", line_no + 1)));
            };
            let key = raw_key.trim();
            let val_str = raw_val.trim();
            match key {
                "jumpHeightInWater" => {
                    let parsed = val_str
                        .parse::<f64>()
                        .map_err(|_| ConfigError::ParseError(format!("line {}: invalid float for jumpHeightInWater", line_no + 1)))?;
                    cfg.jump_height_in_water = Self::validate_height(parsed)?;
                }
                "jumpHeightOnLand" => {
                    let parsed = val_str
                        .parse::<f64>()
                        .map_err(|_| ConfigError::ParseError(format!("line {}: invalid float for jumpHeightOnLand", line_no + 1)))?;
                    cfg.jump_height_on_land = Self::validate_height(parsed)?;
                }
                _ => {
                    // Ignore unknown keys cleanly for forward compatibility.
                }
            }
        }
        Ok(cfg)
    }
}

fn strip_toml_comment(line: &str) -> &str {
    match line.find('#') {
        Some(idx) => &line[..idx],
        None => line,
    }
}

fn format_f64(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.1}")
    } else {
        format!("{value}")
    }
}

/// Vanilla boat immersion states (`net.minecraft.world.entity.vehicle.Boat$Status`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoatStatus {
    /// Floating at the water surface (`Status.IN_WATER`).
    InWater,
    /// Resting on solid blocks (`Status.ON_LAND`).
    OnLand,
    /// Airborne without water contact (`Status.IN_AIR`).
    InAir,
    /// Submerged beneath water (`Status.UNDER_WATER`).
    UnderWater,
    /// Submerged beneath flowing water (`Status.UNDER_FLOWING_WATER`).
    UnderFlowingWater,
}

impl BoatStatus {
    /// Human-readable label matching vanilla status names.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InWater => "IN_WATER",
            Self::OnLand => "ON_LAND",
            Self::InAir => "IN_AIR",
            Self::UnderWater => "UNDER_WATER",
            Self::UnderFlowingWater => "UNDER_FLOWING_WATER",
        }
    }

    /// True if `MixinBoat.onPlayerJump` applies upward velocity in this status.
    pub fn can_apply_jump_boost(self) -> bool {
        matches!(self, Self::InWater | Self::OnLand)
    }
}

/// Infer boat status from fluid overlap and ground contact.
pub fn infer_boat_status(has_water_at_body: bool, has_water_above: bool, on_ground: bool) -> BoatStatus {
    infer_boat_status_detailed(has_water_at_body, has_water_above, false, on_ground)
}

/// Infer boat status from fluid overlap, flowing-above flag, and ground contact.
pub fn infer_boat_status_detailed(
    has_water_at_body: bool,
    has_water_above: bool,
    above_is_flowing: bool,
    on_ground: bool,
) -> BoatStatus {
    if has_water_above {
        if above_is_flowing {
            BoatStatus::UnderFlowingWater
        } else {
            BoatStatus::UnderWater
        }
    } else if has_water_at_body {
        BoatStatus::InWater
    } else if on_ground {
        BoatStatus::OnLand
    } else {
        BoatStatus::InAir
    }
}

/// Compute vanilla fluid surface height inside a block (`[0.0, 1.0]`).
///
/// Mirrors `FlowingFluid.getOwnHeight`: empty = `0.0`, falling = `1.0`, else `amount / 9.0`
/// (so a full source block with `amount = 8` has surface height `8/9 ≈ 0.8889`).
pub fn fluid_surface_height(amount: u8, falling: bool) -> f64 {
    if amount == 0 {
        0.0
    } else if falling {
        1.0
    } else {
        (amount.min(8) as f64) / 9.0
    }
}

/// True if a fluid block at `block_y` overlaps the boat body starting at `min_y`.
pub fn fluid_overlaps_body(block_y: i32, amount: u8, falling: bool, min_y: f64) -> bool {
    amount > 0 && (block_y as f64) + fluid_surface_height(amount, falling) > min_y
}

/// True if a fluid block at `block_y` covers the boat's top face (`max_y + 0.001`).
///
/// Prevents surface-floating boats whose `max_y` is inside the water block (e.g. `62.9625`
/// floating above source surface `62.8889`) from being misclassified as `UNDER_WATER`.
pub fn fluid_covers_top(block_y: i32, amount: u8, falling: bool, max_y: f64) -> bool {
    amount > 0 && (block_y as f64) + fluid_surface_height(amount, falling) > max_y + 0.001
}

/// Return true if `entity_kind` identifies a vanilla or modded boat/raft vehicle.
pub fn is_boat_entity_id(entity_kind: &str) -> bool {
    let path = entity_kind
        .split_once(':')
        .map(|(_, p)| p)
        .unwrap_or(entity_kind);
    matches!(path, "boat" | "chest_boat" | "raft" | "chest_raft")
        || path.ends_with("_boat")
        || path.ends_with("_chest_boat")
        || path.ends_with("_raft")
        || path.ends_with("_chest_raft")
}

/// Return true if `fluid_id` is water (still or flowing).
pub fn is_water_fluid_id(fluid_id: &str) -> bool {
    matches!(
        fluid_id,
        "minecraft:water" | "minecraft:flowing_water" | "water" | "flowing_water"
    )
}

/// Deterministically sample unique block positions overlapped by a boat AABB.
pub fn sample_points_for_boat(min: [f64; 3], max: [f64; 3]) -> Vec<[i32; 3]> {
    let x0 = (min[0] + 0.001).floor() as i32;
    let x1 = (max[0] - 0.001).floor() as i32;
    let y0 = (min[1] + 0.001).floor() as i32;
    let y1 = (min[1] + (max[1] - min[1]).max(0.05) - 0.001).floor() as i32;
    let z0 = (min[2] + 0.001).floor() as i32;
    let z1 = (max[2] - 0.001).floor() as i32;
    let mut out = Vec::new();
    for x in x0..=x1.max(x0) {
        for y in y0..=y1.max(y0) {
            for z in z0..=z1.max(z0) {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// Deterministically sample unique block positions that could cover a boat's top face.
///
/// Covers `floor(max[1])..=floor(max[1] + 0.001)` so callers can compare each block's
/// actual fluid surface height via [`fluid_covers_top`] without missing boundary blocks.
pub fn sample_above_points_for_boat(min: [f64; 3], max: [f64; 3]) -> Vec<[i32; 3]> {
    let x0 = (min[0] + 0.001).floor() as i32;
    let x1 = (max[0] - 0.001).floor() as i32;
    let y0 = max[1].floor() as i32;
    let y1 = (max[1] + 0.001).floor() as i32;
    let z0 = (min[2] + 0.001).floor() as i32;
    let z1 = (max[2] - 0.001).floor() as i32;
    let mut out = Vec::new();
    for x in x0..=x1.max(x0) {
        for y in y0..=y1.max(y0) {
            for z in z0..=z1.max(z0) {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// Clamp `boost_level` to the valid riding-jump percentage range `[0, 100]`.
pub fn clamp_boost_level(boost_level: i32) -> i32 {
    boost_level.clamp(MIN_BOOST_LEVEL, MAX_BOOST_LEVEL)
}

/// Compute the upward velocity delta added by `MixinBoat.onPlayerJump(boostLevel)`.
pub fn compute_jump_delta_y(config: &JumpConfig, status: BoatStatus, boost_level: i32) -> f64 {
    let boost = clamp_boost_level(boost_level) as f64;
    match status {
        BoatStatus::InWater => config.jump_height_in_water * boost / 100.0,
        BoatStatus::OnLand => config.jump_height_on_land * boost / 100.0,
        BoatStatus::InAir | BoatStatus::UnderWater | BoatStatus::UnderFlowingWater => 0.0,
    }
}

/// The body of a `ClientboundSetEntityMotionPacket`: the entity's id and its velocity, as vanilla's
/// `Vec3.LP_STREAM_CODEC` writes it (15 bits an axis, scaled by the longest one).
pub fn motion_body(entity: u32, velocity: [f64; 3]) -> Vec<u8> {
    fn varint(mut v: u32, out: &mut Vec<u8>) {
        while v > 0x7F {
            out.push(v as u8 | 0x80);
            v >>= 7;
        }
        out.push(v as u8);
    }
    let mut out = Vec::new();
    varint(entity, &mut out);
    let longest = velocity.iter().fold(0.0_f64, |most, v| most.max(v.abs()));
    if longest.is_nan() || longest < 3.051_944_088_384_301e-5 {
        out.push(0);
        return out;
    }
    let scale = longest.min(1.717_986_918_3e10).ceil() as u64;
    let long = scale > 3;
    let packed = |v: f64| (((v / scale as f64).clamp(-1.0, 1.0) * 0.5 + 0.5) * 32766.0).round() as u64;
    let bits = scale & 3 | u64::from(long) << 2
        | packed(velocity[0]) << 3
        | packed(velocity[1]) << 18
        | packed(velocity[2]) << 33;
    out.extend([bits as u8, (bits >> 8) as u8]);
    out.extend(((bits >> 16) as u32).to_be_bytes());
    if long {
        varint((scale >> 2) as u32, &mut out);
    }
    out
}

/// Result of triggering a jump on a boat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JumpOutcome {
    /// Boat status used for the jump calculation.
    pub status: BoatStatus,
    /// Clamped boost level applied (`0..=100`).
    pub boost_level: i32,
    /// Upward velocity delta added to `velocity[1]`.
    pub delta_y: f64,
    /// Resulting velocity vector after applying `delta_y`.
    pub new_velocity: [f64; 3],
    /// Whether `SoundEvents.PLAYER_SPLASH` should be played.
    pub play_splash: bool,
    /// Splash sound volume (`0.4`).
    pub splash_volume: f32,
    /// Splash sound pitch (`1.0`).
    pub splash_pitch: f32,
}

/// Per-boat state mirroring `MixinBoat`'s `hasJumpedFromWater` field plus anti-spam cooldown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoatJumpState {
    /// Set true on `IN_WATER` jump, cleared when `handle_start_jump` emits splash sound.
    pub has_jumped_from_water: bool,
    /// Last server tick when a jump was accepted for this boat.
    pub last_jump_tick: Option<u64>,
}

impl BoatJumpState {
    /// `MixinBoat.canJump()` always returns `true`.
    pub const fn can_jump() -> bool {
        true
    }

    /// Check whether a jump request at `current_tick` respects `cooldown_ticks`.
    pub fn can_trigger_at_tick(&self, current_tick: u64, cooldown_ticks: u64) -> bool {
        match self.last_jump_tick {
            None => true,
            Some(prev) => current_tick.saturating_sub(prev) >= cooldown_ticks,
        }
    }

    /// Record that a jump executed on `current_tick`.
    pub fn record_jump_tick(&mut self, current_tick: u64) {
        self.last_jump_tick = Some(current_tick);
    }

    /// `MixinBoat.onPlayerJump(int boostLevel)`.
    pub fn on_player_jump(
        &mut self,
        config: &JumpConfig,
        status: BoatStatus,
        velocity: [f64; 3],
        boost_level: i32,
    ) -> [f64; 3] {
        let dy = compute_jump_delta_y(config, status, boost_level);
        if status == BoatStatus::InWater {
            self.has_jumped_from_water = true;
        }
        [velocity[0], velocity[1] + dy, velocity[2]]
    }

    /// `MixinBoat.handleStartJump(int)`: emits `(sound, volume, pitch)` if leaving water.
    pub fn handle_start_jump(&mut self) -> Option<(&'static str, f32, f32)> {
        if self.has_jumped_from_water {
            self.has_jumped_from_water = false;
            Some((SPLASH_SOUND, SPLASH_VOLUME, SPLASH_PITCH))
        } else {
            None
        }
    }

    /// `MixinBoat.handleStopJump()`: intentional no-op matching upstream.
    pub fn handle_stop_jump(&mut self) {}

    /// Execute the full `onPlayerJump` -> `handleStartJump` -> `handleStopJump` sequence.
    pub fn trigger_jump(
        &mut self,
        config: &JumpConfig,
        status: BoatStatus,
        velocity: [f64; 3],
        boost_level: i32,
    ) -> JumpOutcome {
        let boost = clamp_boost_level(boost_level);
        let delta_y = compute_jump_delta_y(config, status, boost);
        let new_velocity = self.on_player_jump(config, status, velocity, boost);
        let splash = self.handle_start_jump();
        self.handle_stop_jump();
        JumpOutcome {
            status,
            boost_level: boost,
            delta_y,
            new_velocity,
            play_splash: splash.is_some(),
            splash_volume: SPLASH_VOLUME,
            splash_pitch: SPLASH_PITCH,
        }
    }
}

/// Vanilla `LocalPlayer` riding-jump bar charge curve (`jumpRidingTicks` -> `jumpRidingScale`).
pub fn vanilla_jump_scale(ticks: u32) -> f32 {
    if ticks == 0 {
        0.0
    } else if ticks < 10 {
        ticks as f32 * 0.1
    } else {
        let denom = (ticks - 9) as f32;
        (0.8 + (2.0 / denom) * 0.1).clamp(0.0, 1.0)
    }
}

/// Convert a `[0.0, 1.0]` jump riding scale to integer boost percentage (`0..=100`).
pub fn boost_level_from_scale(scale: f32) -> i32 {
    (scale.clamp(0.0, 1.0) * 100.0).floor() as i32
}

/// Client-side charge tracker for holding `key.jump` while steering a boat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JumpChargeState {
    /// True while `key.jump` is held down inside a boat.
    pub charging: bool,
    /// Client ticks elapsed since `key.jump` was pressed.
    pub ticks: u32,
}

impl JumpChargeState {
    /// Begin charging a boat jump, resetting elapsed ticks to zero.
    pub fn begin(&mut self) {
        self.charging = true;
        self.ticks = 0;
    }

    /// Begin charging only if not already charging (ignores OS key-repeat events).
    pub fn begin_if_idle(&mut self) {
        if !self.charging {
            self.begin();
        }
    }

    /// Current riding-jump scale (`0.0..=1.0`) for HUD meter rendering.
    pub fn scale(&self) -> f32 {
        if !self.charging {
            0.0
        } else {
            vanilla_jump_scale(self.ticks)
        }
    }

    /// Advance the charge counter by one client tick while held.
    pub fn tick(&mut self) {
        if self.charging {
            self.ticks = self.ticks.saturating_add(1);
        }
    }

    /// Cancel any in-progress charge (e.g. player dismounted or lost control).
    pub fn cancel(&mut self) {
        self.charging = false;
        self.ticks = 0;
    }

    /// Finish charging and return the boost percentage (`10..=100`) if a charge was active.
    ///
    /// A sub-tick tap promotes `ticks` to `1` so quick Space taps still produce a small hop.
    pub fn finish(&mut self) -> Option<i32> {
        if !self.charging {
            return None;
        }
        let ticks = self.ticks.max(1);
        self.cancel();
        Some(boost_level_from_scale(vanilla_jump_scale(ticks)))
    }
}

/// Compute `(border, track, fill)` rectangles `[x, y, w, h]` for the clean-room jump bar.
///
/// Positioned directly above the hotbar (`182x5` inner track at `gui_height - 29`), matching
/// vanilla's horse/camel jump meter dimensions.
pub fn jump_bar_rects(gui_width: f32, gui_height: f32, scale: f32) -> ([f32; 4], [f32; 4], [f32; 4]) {
    let bar_w = 182.0_f32;
    let bar_h = 5.0_f32;
    let x = ((gui_width - bar_w) * 0.5).floor();
    let y = (gui_height - 29.0).floor();
    let fill_w = (scale.clamp(0.0, 1.0) * 182.0).floor().clamp(0.0, bar_w);
    (
        [x - 1.0, y - 1.0, bar_w + 2.0, bar_h + 2.0],
        [x, y, bar_w, bar_h],
        [x, y, fill_w, bar_h],
    )
}
