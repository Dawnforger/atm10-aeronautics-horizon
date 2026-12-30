//! Pure domain rules for Shrink (zero Horizon types; unit-tested in `tests/logic`).
//!
//! All constants, clamping, energy calculations, toggle decisions, capture eligibility,
//! tooltip formatting, and GUI hit-testing match Shrink 2.0.1.47 (MC 1.21.1/26.4.1).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "shrink";

/// Item id of the Personal Shrinking Device.
pub const SHRINKING_DEVICE_ID: &str = "shrink:shrinking_device";

/// Item id of the Mob Bottle (capturing shrunken entities).
pub const SHRINK_BOTTLE_ID: &str = "shrink:shrink_bottle";

/// Vanilla empty glass bottle item id (also allowed to capture shrunken entities).
pub const VANILLA_GLASS_BOTTLE_ID: &str = "minecraft:glass_bottle";

/// Blockless menu id for the Personal Shrinking Device GUI.
pub const SHRINKING_DEVICE_MENU_ID: &str = "shrink:shrinking_device";

/// Attribute modifier identifier added to `minecraft:scale` (ADD_VALUE).
/// Matches upstream `ItemShrinkDevice.SHRINKING_DEVICE_ID`.
pub const SCALE_MODIFIER_ID: &str = "shrink:e4388c41-4cf8-4631-98b4-b26eeaedcbdc";

/// Vanilla scale attribute identifier.
pub const SCALE_ATTRIBUTE_ID: &str = "minecraft:scale";

/// Data component storing the device's configured scale modifier (`f64`).
/// Matches upstream `ShrinkComponentTypes.SHRINKING_DEVICE` registered as `shrink:scale`.
pub const COMPONENT_SCALE: &str = "shrink:scale";

/// Data component storing the captured entity's custom display name.
pub const COMPONENT_ENTITY_NAME: &str = "shrink:entity_name";

/// Data component storing the device's stored energy (RF, `i64`).
pub const COMPONENT_ENERGY: &str = "shrink:energy";

/// Vanilla entity data component holding captured mob NBT.
pub const COMPONENT_ENTITY_DATA: &str = "minecraft:entity_data";

/// Vanilla enchantment glint override component (makes filled bottle shine).
pub const COMPONENT_GLINT_OVERRIDE: &str = "minecraft:enchantment_glint_override";

/// Conditional item model property distinguishing powered vs unpowered device.
pub const PROPERTY_HAS_POWER: &str = "shrink:has_power";

/// Entity-type tag listing mobs that cannot be captured in a bottle.
pub const CAPTURE_DENY_TAG: &str = "c:capturing_not_supported";

/// Default energy capacity of the Personal Shrinking Device (`ShrinkConfig.shrinkingDeviceCapacity`).
pub const DEFAULT_CAPACITY: i64 = 100_000;

/// Default energy cost per shrink/restore toggle (`ShrinkConfig.shrinkingDeviceCost`).
pub const DEFAULT_COST: i64 = 100;

/// Default max energy transfer per tick/op (`ItemShrinkDevice.getEnergyStorage`).
pub const DEFAULT_MAX_TRANSFER: i64 = 64;

/// Default maximum scale modifier (`ShrinkConfig.maxSize`, ADD_VALUE).
pub const DEFAULT_MAX_SIZE: f64 = 10.0;

/// Default minimum scale modifier (`ShrinkConfig.minSize`, ADD_VALUE).
pub const DEFAULT_MIN_SIZE: f64 = -1.0;

/// Normal step when pressing `^` / `v` buttons in the GUI.
pub const STEP_NORMAL: f64 = 0.1;

/// Shift step when holding shift while pressing `^` / `v` buttons in the GUI.
pub const STEP_SHIFT: f64 = 1.0;

/// Vanilla durability/energy bar full width in pixels.
pub const BAR_MAX_WIDTH: i32 = 13;

/// Energy bar RGB fill color (bright cyan-blue when charged, amber when low).
pub const BAR_COLOR_HIGH: u32 = 0x00_33_CC_FF;
pub const BAR_COLOR_LOW: u32 = 0x00_FF_AA_22;

/// Entity NBT tags stripped when capturing into a bottle (`ShrinkComponentUtils.IGNORED_ENTITY_TAGS`).
pub const IGNORED_ENTITY_TAGS: &[&str] = &[
    "Pos",
    "SleepingX",
    "SleepingY",
    "SleepingZ",
    "Passengers",
    "leash",
    "Motion",
    "Rotation",
    "FallDistance",
    "Fire",
    "Air",
];

/// GUI panel dimensions for the Personal Shrinking Device blockless menu.
pub const GUI_WIDTH: f32 = 176.0;
pub const GUI_HEIGHT: f32 = 166.0;

/// Button IDs for the Personal Shrinking Device GUI.
pub const BTN_INC_SMALL: i32 = 0; // +0.1
pub const BTN_DEC_SMALL: i32 = 1; // -0.1
pub const BTN_INC_LARGE: i32 = 2; // +1.0
pub const BTN_DEC_LARGE: i32 = 3; // -1.0
pub const BTN_RESET: i32 = 4; // 0.0

/// Button rectangles `[x, y, w, h]` relative to panel origin.
pub const BTN_RECT_INC_SMALL: [f32; 4] = [62.0, 26.0, 20.0, 16.0];
pub const BTN_RECT_DEC_SMALL: [f32; 4] = [62.0, 56.0, 20.0, 16.0];
pub const BTN_RECT_INC_LARGE: [f32; 4] = [88.0, 26.0, 24.0, 16.0];
pub const BTN_RECT_DEC_LARGE: [f32; 4] = [88.0, 56.0, 24.0, 16.0];
pub const BTN_RECT_RESET: [f32; 4] = [118.0, 41.0, 32.0, 16.0];

/// Configuration mirroring upstream `ShrinkConfig`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShrinkConfig {
    pub shrinking_device_capacity: i64,
    pub shrinking_device_cost: i64,
    pub max_size: f64,
    pub min_size: f64,
}

impl Default for ShrinkConfig {
    fn default() -> Self {
        Self {
            shrinking_device_capacity: DEFAULT_CAPACITY,
            shrinking_device_cost: DEFAULT_COST,
            max_size: DEFAULT_MAX_SIZE,
            min_size: DEFAULT_MIN_SIZE,
        }
    }
}

impl ShrinkConfig {
    /// Clamp a scale modifier to `[min_size, max_size]`, sanitizing NaN/infinity to `0.0`.
    pub fn clamp_scale(&self, scale: f64) -> f64 {
        if !scale.is_finite() {
            return 0.0;
        }
        scale.clamp(self.min_size, self.max_size)
    }

    /// Step a scale modifier up or down (by `STEP_NORMAL` or `STEP_SHIFT`), rounded to 2 decimals.
    pub fn step_scale(&self, current: f64, up: bool, shift: bool) -> f64 {
        let delta = if shift { STEP_SHIFT } else { STEP_NORMAL };
        let next = if up { current + delta } else { current - delta };
        let rounded = (next * 100.0).round() / 100.0;
        self.clamp_scale(if rounded == -0.0 { 0.0 } else { rounded })
    }

    /// Clamp stored energy to `[0, shrinking_device_capacity]`.
    pub fn clamp_energy(&self, energy: i64) -> i64 {
        energy.clamp(0, self.shrinking_device_capacity.max(0))
    }

    /// Whether a player can afford one toggle operation.
    pub fn has_power(&self, is_creative: bool, energy: i64) -> bool {
        is_creative || self.clamp_energy(energy) >= self.shrinking_device_cost
    }

    /// Compute the new energy value after one toggle operation.
    pub fn consume_power(&self, is_creative: bool, energy: i64) -> i64 {
        if is_creative {
            return self.clamp_energy(energy);
        }
        self.clamp_energy(energy.saturating_sub(self.shrinking_device_cost))
    }
}

/// Validates a namespaced or bare lowercase resource identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Compute the effective scale from a base value and ADD_VALUE modifier.
/// Minecraft clamps `minecraft:scale` to `[0.0625, 16.0]`.
pub fn effective_scale(base: f64, modifier: f64) -> f64 {
    if !base.is_finite() || !modifier.is_finite() {
        return 1.0;
    }
    (base + modifier).clamp(0.0625, 16.0)
}

/// Whether the energy bar should be rendered on the device item.
/// Matches `ItemShrinkDevice.isBarVisible`: visible whenever `energy < max_energy`.
pub fn bar_visible(energy: i64, max_energy: i64) -> bool {
    max_energy > 0 && energy.clamp(0, max_energy) < max_energy
}

/// Energy bar width in pixels (`0..=13`), matching `ItemShrinkDevice.getBarWidth`.
pub fn bar_width(energy: i64, max_energy: i64) -> i32 {
    if max_energy <= 0 {
        return 0;
    }
    let clamped = energy.clamp(0, max_energy) as i128;
    let width = (13_i128 * clamped) / (max_energy as i128);
    width.clamp(0, BAR_MAX_WIDTH as i128) as i32
}

/// Energy bar RGB fill color (amber below 25%, cyan-blue otherwise).
pub fn bar_color(energy: i64, max_energy: i64) -> u32 {
    if max_energy <= 0 {
        return BAR_COLOR_LOW;
    }
    let clamped = energy.clamp(0, max_energy) as i128;
    if clamped * 4 < max_energy as i128 {
        BAR_COLOR_LOW
    } else {
        BAR_COLOR_HIGH
    }
}

/// Energy tooltip matching `ItemShrinkDevice.appendHoverText`: `"{energy} / {max} RF"`.
pub fn format_energy_tooltip(energy: i64, max_energy: i64) -> String {
    format!("{} / {} RF", energy.max(0), max_energy.max(0))
}

/// Scale display formatting matching `ShrinkScreen`: `"%.2f"`.
pub fn format_scale(scale: f64) -> String {
    let s = if scale == -0.0 || !scale.is_finite() {
        0.0
    } else {
        scale
    };
    format!("{s:.2}")
}

/// Whether an NBT key must be stripped when capturing an entity into a bottle.
pub fn is_ignored_entity_tag(key: &str) -> bool {
    IGNORED_ENTITY_TAGS.contains(&key)
}

/// Action resulting from right-clicking the air with the Personal Shrinking Device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelfUseAction {
    /// Player lacks the `minecraft:scale` attribute.
    MissingAttribute,
    /// Player lacks energy while sneaking in survival.
    NotEnoughPower,
    /// Sneak-use when not shrunk: apply modifier and consume power.
    ApplyShrink,
    /// Sneak-use when already shrunk: remove modifier and consume power.
    RemoveShrink,
    /// Normal use when not shrunk: open the configuration GUI.
    OpenMenu,
    /// Normal use when already shrunk: refuse to open GUI.
    AlreadyShrunk,
}

/// Pure decision matching `ItemShrinkDevice.use`.
pub fn decide_self_use(
    has_scale_attr: bool,
    is_shrunk: bool,
    is_sneaking: bool,
    has_power: bool,
) -> SelfUseAction {
    if !has_scale_attr {
        return SelfUseAction::MissingAttribute;
    }
    if is_sneaking {
        if !has_power {
            SelfUseAction::NotEnoughPower
        } else if !is_shrunk {
            SelfUseAction::ApplyShrink
        } else {
            SelfUseAction::RemoveShrink
        }
    } else if !is_shrunk {
        SelfUseAction::OpenMenu
    } else {
        SelfUseAction::AlreadyShrunk
    }
}

/// Action resulting from right-clicking a living entity with the Personal Shrinking Device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityDeviceAction {
    /// Ignore (cannot shrink or no power).
    Ignore,
    /// Apply scale modifier and consume power.
    ApplyShrink,
    /// Remove scale modifier and consume power.
    RemoveShrink,
}

/// Pure decision matching `ItemShrinkDevice.interactLivingEntity`.
pub fn decide_entity_device(
    can_shrink: bool,
    is_shrunk: bool,
    has_power: bool,
) -> EntityDeviceAction {
    if !can_shrink || !has_power {
        return EntityDeviceAction::Ignore;
    }
    if !is_shrunk {
        EntityDeviceAction::ApplyShrink
    } else {
        EntityDeviceAction::RemoveShrink
    }
}

/// Pure capture eligibility matching `ShrinkAPI.canCaptureEntity` + `ItemShrinkBottle.setContainedEntity`.
pub fn can_capture_entity(is_player: bool, is_alive: bool, is_shrunk: bool, in_deny_tag: bool) -> bool {
    !is_player && is_alive && is_shrunk && !in_deny_tag
}

/// Tooltip text for `shrink:shrink_bottle`, matching `ItemShrinkBottle.appendHoverText`.
/// Upstream passes `(customName, entityName)` to `"Contains : %s (%s)"`.
pub fn format_bottle_tooltip(entity_display: Option<&str>, custom_name: Option<&str>) -> String {
    match (entity_display, custom_name) {
        (None, _) => "Right-click on a shrunken entity with a glass bottle to capture".to_string(),
        (Some(entity), Some(name)) if !name.is_empty() => format!("Contains : {name} ({entity})"),
        (Some(entity), _) => format!("Contains : {entity}"),
    }
}

/// Check if point `(x, y)` (relative to panel origin) lies inside rect `[rx, ry, rw, rh]`.
pub fn point_in_rect(x: f32, y: f32, rect: [f32; 4]) -> bool {
    x >= rect[0] && x <= rect[0] + rect[2] && y >= rect[1] && y <= rect[1] + rect[3]
}

/// Hit-test a click position inside the Personal Shrinking Device GUI.
pub fn hit_test_button(x: f32, y: f32) -> Option<i32> {
    if point_in_rect(x, y, BTN_RECT_INC_SMALL) {
        Some(BTN_INC_SMALL)
    } else if point_in_rect(x, y, BTN_RECT_DEC_SMALL) {
        Some(BTN_DEC_SMALL)
    } else if point_in_rect(x, y, BTN_RECT_INC_LARGE) {
        Some(BTN_INC_LARGE)
    } else if point_in_rect(x, y, BTN_RECT_DEC_LARGE) {
        Some(BTN_DEC_LARGE)
    } else if point_in_rect(x, y, BTN_RECT_RESET) {
        Some(BTN_RESET)
    } else {
        None
    }
}

/// Compute the updated scale modifier after pressing a GUI button id.
pub fn apply_button(current_scale: f64, button_id: i32, cfg: ShrinkConfig) -> Option<f64> {
    match button_id {
        BTN_INC_SMALL => Some(cfg.step_scale(current_scale, true, false)),
        BTN_DEC_SMALL => Some(cfg.step_scale(current_scale, false, false)),
        BTN_INC_LARGE => Some(cfg.step_scale(current_scale, true, true)),
        BTN_DEC_LARGE => Some(cfg.step_scale(current_scale, false, true)),
        BTN_RESET => Some(cfg.clamp_scale(0.0)),
        _ => None,
    }
}

/// Tooltip string for a hovered GUI button, if any.
pub fn button_tooltip(x: f32, y: f32) -> Option<&'static str> {
    match hit_test_button(x, y)? {
        BTN_INC_SMALL => Some("Increase scale by +0.10"),
        BTN_DEC_SMALL => Some("Decrease scale by -0.10"),
        BTN_INC_LARGE => Some("Increase scale by +1.00"),
        BTN_DEC_LARGE => Some("Decrease scale by -1.00"),
        BTN_RESET => Some("Reset scale modifier to 0.00"),
        _ => None,
    }
}

/// Encode scale (`f64`) and energy (`i64`) into the 16-byte blockless menu extra payload.
pub fn encode_menu_extra(scale: f64, energy: i64) -> Vec<u8> {
    let mut out = Vec::with_capacity(16);
    out.extend_from_slice(&scale.to_le_bytes());
    out.extend_from_slice(&energy.to_le_bytes());
    out
}

/// Decode scale (`f64`) and energy (`i64`) from the blockless menu extra payload.
pub fn decode_menu_extra(bytes: &[u8]) -> Option<(f64, i64)> {
    if bytes.len() < 16 {
        return None;
    }
    let scale = f64::from_le_bytes(bytes[0..8].try_into().ok()?);
    let energy = i64::from_le_bytes(bytes[8..16].try_into().ok()?);
    Some((scale, energy))
}
