//! Pure domain rules for Create: Aeroworks (`aeroworks`).
//!
//! Zero Horizon types — unit-tested directly in `tests/logic/`.
//! Numeric defaults, ranges, and formulas match `aeroworks-1.5.0` (MIT code).

use std::collections::BTreeMap;

/// Mod identifier / Horizon namespace.
pub const MOD_ID: &str = "aeroworks";

/// Custom recipe types declared by Aeroworks.
pub const RECIPE_TRANSFORM_MODULE: &str = "aeroworks:transform_module";
pub const RECIPE_RESET_MODULE: &str = "aeroworks:reset_module";

/// Component keys used by Aeroworks consoles, joysticks, and modules.
pub const COMPONENT_CONTROLLER_CONTENTS: &str = "aeroworks:controller_contents";
pub const COMPONENT_MODULE_CONFIG: &str = "aeroworks:module_config";
pub const COMPONENT_SUBMODULES: &str = "aeroworks:submodules";

/// Horizontal facing opposite a player's yaw (degrees), matching vanilla placement.
/// In Minecraft: yaw 0 = +Z (south), 90 = -X (west), 180 = -Z (north), -90/270 = +X (east).
pub fn horizontal_facing_from_yaw(yaw_deg: f32) -> &'static str {
    let mut y = yaw_deg % 360.0;
    if y < 0.0 {
        y += 360.0;
    }
    if (45.0..135.0).contains(&y) {
        "east"
    } else if (135.0..225.0).contains(&y) {
        "south"
    } else if (225.0..315.0).contains(&y) {
        "west"
    } else {
        "north"
    }
}

/// Cardinal axis (`"x"`, `"y"`, or `"z"`) for a clicked face direction name.
pub fn axis_from_direction(face: &str) -> &'static str {
    match face {
        "east" | "west" => "x",
        "north" | "south" => "z",
        _ => "y",
    }
}

/// Stepper servo secondary orientation perpendicular to `facing`.
pub fn stepper_orientation(facing: &str, yaw_deg: f32) -> &'static str {
    match facing {
        "up" | "down" => horizontal_facing_from_yaw(yaw_deg),
        "north" | "south" => "east",
        _ => "north",
    }
}

/// Compact string encoding of a console's mounted modules for `aeroworks:controller_contents`.
pub fn encode_console_contents(console: &ConsoleState) -> String {
    let mut parts = Vec::new();
    for (idx, m) in &console.mounted {
        let first_val = m.channel_values.values().next().copied().unwrap_or(0);
        parts.push(format!("{idx}:{}:{first_val}", m.module_id));
    }
    parts.join(",")
}

/// Decode a compact `encode_console_contents` string back into a console.
pub fn decode_console_contents(console: &mut ConsoleState, data: &str) {
    if data.is_empty() {
        return;
    }
    for item in data.split(',') {
        let Some(first_colon) = item.find(':') else { continue };
        let Ok(idx) = item[..first_colon].parse::<usize>() else { continue };
        let rest = &item[first_colon + 1..];
        let Some(last_colon) = rest.rfind(':') else { continue };
        let mod_id = &rest[..last_colon];
        let val = rest[last_colon + 1..].parse::<i8>().unwrap_or(0);
        if console.try_mount_at(idx, mod_id) {
            let _ = console.set_primary_channel(idx, val);
        }
    }
}

/// Parsed representation of an `aeroworks:transform_module` recipe JSON (without `"type"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedTransformRecipe {
    /// Ingredients as canonical strings (`"ns:item"` or `"#ns:tag"`).
    pub ingredients: Vec<String>,
    /// Result item id (`"aeroworks:..."`).
    pub result_id: String,
    /// Result count (defaults to 1, clamped 1..=99).
    pub result_count: u32,
}

/// Minimal zero-dependency parser for `aeroworks:transform_module` recipe JSON objects.
/// Accepts both MC 26.4.1 flat strings (`"ns:item"`, `"#ns:tag"`) and MC 1.21.1 objects
/// (`{"item":"ns:item"}`, `{"tag":"ns:tag"}`).
pub fn parse_transform_recipe(json: &str) -> Result<ParsedTransformRecipe, String> {
    let bytes = json.as_bytes();
    let mut i = 0;

    let skip_ws = |idx: &mut usize| {
        while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
    };

    fn parse_str(bytes: &[u8], idx: &mut usize) -> Result<String, String> {
        while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
        if bytes.get(*idx) != Some(&b'"') {
            return Err("expected string".into());
        }
        *idx += 1;
        let mut s = String::new();
        while *idx < bytes.len() {
            let b = bytes[*idx];
            *idx += 1;
            if b == b'"' {
                return Ok(s);
            }
            if b == b'\\' && *idx < bytes.len() {
                let esc = bytes[*idx];
                *idx += 1;
                s.push(match esc {
                    b'"' => '"',
                    b'\\' => '\\',
                    b'/' => '/',
                    b'n' => '\n',
                    b'r' => '\r',
                    b't' => '\t',
                    other => other as char,
                });
            } else {
                s.push(b as char);
            }
        }
        Err("unterminated string".into())
    }

    fn parse_uint(bytes: &[u8], idx: &mut usize) -> Result<u32, String> {
        while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
        let start = *idx;
        while *idx < bytes.len() && bytes[*idx].is_ascii_digit() {
            *idx += 1;
        }
        if *idx == start {
            return Err("expected integer".into());
        }
        std::str::from_utf8(&bytes[start..*idx])
            .map_err(|_| "invalid integer".to_string())?
            .parse::<u32>()
            .map_err(|_| "integer overflow".to_string())
    }

    fn skip_value(bytes: &[u8], idx: &mut usize) -> Result<(), String> {
        while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
        match bytes.get(*idx) {
            Some(b'"') => {
                let _ = parse_str(bytes, idx)?;
                Ok(())
            }
            Some(b'{') => {
                *idx += 1;
                loop {
                    while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
                        *idx += 1;
                    }
                    if bytes.get(*idx) == Some(&b'}') {
                        *idx += 1;
                        return Ok(());
                    }
                    let _ = parse_str(bytes, idx)?;
                    while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
                        *idx += 1;
                    }
                    if bytes.get(*idx) != Some(&b':') {
                        return Err("expected ':'".into());
                    }
                    *idx += 1;
                    skip_value(bytes, idx)?;
                    while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
                        *idx += 1;
                    }
                    if bytes.get(*idx) == Some(&b',') {
                        *idx += 1;
                    } else if bytes.get(*idx) == Some(&b'}') {
                        *idx += 1;
                        return Ok(());
                    } else {
                        return Err("expected ',' or '}'".into());
                    }
                }
            }
            Some(b'[') => {
                *idx += 1;
                loop {
                    while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
                        *idx += 1;
                    }
                    if bytes.get(*idx) == Some(&b']') {
                        *idx += 1;
                        return Ok(());
                    }
                    skip_value(bytes, idx)?;
                    while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
                        *idx += 1;
                    }
                    if bytes.get(*idx) == Some(&b',') {
                        *idx += 1;
                    } else if bytes.get(*idx) == Some(&b']') {
                        *idx += 1;
                        return Ok(());
                    } else {
                        return Err("expected ',' or ']'".into());
                    }
                }
            }
            Some(_) => {
                while *idx < bytes.len() && !matches!(bytes[*idx], b',' | b'}' | b']') {
                    *idx += 1;
                }
                Ok(())
            }
            None => Err("unexpected EOF".into()),
        }
    }

    fn parse_ingredient(bytes: &[u8], idx: &mut usize) -> Result<String, String> {
        while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
        if bytes.get(*idx) == Some(&b'"') {
            return parse_str(bytes, idx);
        }
        if bytes.get(*idx) == Some(&b'{') {
            *idx += 1;
            let mut item = None;
            let mut tag = None;
            loop {
                while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
                    *idx += 1;
                }
                if bytes.get(*idx) == Some(&b'}') {
                    *idx += 1;
                    break;
                }
                let key = parse_str(bytes, idx)?;
                while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
                    *idx += 1;
                }
                if bytes.get(*idx) != Some(&b':') {
                    return Err("expected ':' in ingredient".into());
                }
                *idx += 1;
                match key.as_str() {
                    "item" => item = Some(parse_str(bytes, idx)?),
                    "tag" => tag = Some(format!("#{}", parse_str(bytes, idx)?)),
                    _ => skip_value(bytes, idx)?,
                }
                while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
                    *idx += 1;
                }
                if bytes.get(*idx) == Some(&b',') {
                    *idx += 1;
                } else if bytes.get(*idx) == Some(&b'}') {
                    *idx += 1;
                    break;
                } else {
                    return Err("expected ',' or '}' in ingredient".into());
                }
            }
            return item.or(tag).ok_or_else(|| "ingredient missing item/tag".into());
        }
        Err("expected ingredient string or object".into())
    }

    skip_ws(&mut i);
    if bytes.get(i) != Some(&b'{') {
        return Err("recipe must be a JSON object".into());
    }
    i += 1;

    let mut ingredients = Vec::new();
    let mut result_id = None;
    let mut result_count = 1u32;

    loop {
        skip_ws(&mut i);
        if bytes.get(i) == Some(&b'}') {
            break;
        }
        let key = parse_str(bytes, &mut i)?;
        skip_ws(&mut i);
        if bytes.get(i) != Some(&b':') {
            return Err("expected ':'".into());
        }
        i += 1;
        skip_ws(&mut i);
        match key.as_str() {
            "ingredients" => {
                if bytes.get(i) != Some(&b'[') {
                    return Err("ingredients must be an array".into());
                }
                i += 1;
                loop {
                    skip_ws(&mut i);
                    if bytes.get(i) == Some(&b']') {
                        i += 1;
                        break;
                    }
                    ingredients.push(parse_ingredient(bytes, &mut i)?);
                    skip_ws(&mut i);
                    if bytes.get(i) == Some(&b',') {
                        i += 1;
                    } else if bytes.get(i) == Some(&b']') {
                        i += 1;
                        break;
                    } else {
                        return Err("expected ',' or ']' in ingredients".into());
                    }
                }
            }
            "result" => {
                if bytes.get(i) == Some(&b'"') {
                    result_id = Some(parse_str(bytes, &mut i)?);
                } else if bytes.get(i) == Some(&b'{') {
                    i += 1;
                    loop {
                        skip_ws(&mut i);
                        if bytes.get(i) == Some(&b'}') {
                            i += 1;
                            break;
                        }
                        let rk = parse_str(bytes, &mut i)?;
                        skip_ws(&mut i);
                        if bytes.get(i) != Some(&b':') {
                            return Err("expected ':' in result".into());
                        }
                        i += 1;
                        match rk.as_str() {
                            "id" => result_id = Some(parse_str(bytes, &mut i)?),
                            "count" => result_count = parse_uint(bytes, &mut i)?.clamp(1, 99),
                            _ => skip_value(bytes, &mut i)?,
                        }
                        skip_ws(&mut i);
                        if bytes.get(i) == Some(&b',') {
                            i += 1;
                        } else if bytes.get(i) == Some(&b'}') {
                            i += 1;
                            break;
                        } else {
                            return Err("expected ',' or '}' in result".into());
                        }
                    }
                } else {
                    return Err("result must be string or object".into());
                }
            }
            _ => skip_value(bytes, &mut i)?,
        }
        skip_ws(&mut i);
        if bytes.get(i) == Some(&b',') {
            i += 1;
        } else if bytes.get(i) == Some(&b'}') {
            break;
        } else {
            return Err("expected ',' or '}'".into());
        }
    }

    let result_id = result_id.ok_or_else(|| "missing result.id".to_string())?;
    if ingredients.is_empty() {
        return Err("missing ingredients".into());
    }
    Ok(ParsedTransformRecipe {
        ingredients,
        result_id,
        result_count,
    })
}

/// Valid namespaced identifier or path check.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

// ---------------------------------------------------------------------------
// Config defaults & ranges (exact match to Config.java)
// ---------------------------------------------------------------------------

pub const GYRO_OMEGA_TARGET_DEFAULT: f64 = 3.0;
pub const GYRO_OMEGA_TARGET_RANGE: (f64, f64) = (0.1, 10.0);

pub const GYRO_DAMPING_RATIO_DEFAULT: f64 = 0.9;
pub const GYRO_DAMPING_RATIO_RANGE: (f64, f64) = (0.1, 2.0);

pub const GYRO_AUTHORITY_PER_UNIT_DEFAULT: f64 = 5000.0;
pub const GYRO_AUTHORITY_PER_UNIT_RANGE: (f64, f64) = (100.0, 1_000_000.0);

pub const GYRO_FEED_FORWARD_GAIN_DEFAULT: f64 = 1.0;
pub const GYRO_FEED_FORWARD_GAIN_RANGE: (f64, f64) = (0.0, 1.0);

pub const GYRO_FEED_FORWARD_SMOOTHING_DEFAULT: f64 = 0.2;
pub const GYRO_FEED_FORWARD_SMOOTHING_RANGE: (f64, f64) = (0.01, 1.0);

pub const GYRO_YAW_DAMPING_DEFAULT: f64 = 1.0;
pub const GYRO_YAW_DAMPING_RANGE: (f64, f64) = (0.0, 20.0);

pub const GYRO_REFERENCE_RPM_DEFAULT: f64 = 256.0;
pub const GYRO_REFERENCE_RPM_RANGE: (f64, f64) = (1.0, 4096.0);

pub const GYRO_STRESS_IMPACT_DEFAULT: f64 = 16.0;
pub const SERVO_STRESS_IMPACT_DEFAULT: f64 = 4.0;
pub const STEPPER_SERVO_STRESS_IMPACT_DEFAULT: f64 = 4.0;
pub const STRESS_IMPACT_RANGE: (f64, f64) = (0.0, 1024.0);

pub const CONSOLE_PIXELS_PER_STEP_DEFAULT: f64 = 30.0;
pub const CONSOLE_PIXELS_PER_STEP_RANGE: (f64, f64) = (1.0, 500.0);

pub const CONSOLE_KEY_REPEAT_DELAY_MS_DEFAULT: i32 = 100;
pub const CONSOLE_KEY_REPEAT_DELAY_MS_RANGE: (i32, i32) = (10, 2000);

/// Swivel bearing desync warning threshold in RPM.
pub const SERVO_OVER_SPEED_RPM: f32 = 96.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AeroworksConfig {
    pub gyro_omega_target: f64,
    pub gyro_damping_ratio: f64,
    pub gyro_authority_per_unit: f64,
    pub gyro_feed_forward_gain: f64,
    pub gyro_feed_forward_smoothing: f64,
    pub gyro_yaw_damping: f64,
    pub gyro_reference_rpm: f64,
    pub gyro_stress_impact: f64,
    pub servo_stress_impact: f64,
    pub stepper_servo_stress_impact: f64,
    pub console_pixels_per_step: f64,
    pub console_key_repeat_delay_ms: i32,
}

impl Default for AeroworksConfig {
    fn default() -> Self {
        Self {
            gyro_omega_target: GYRO_OMEGA_TARGET_DEFAULT,
            gyro_damping_ratio: GYRO_DAMPING_RATIO_DEFAULT,
            gyro_authority_per_unit: GYRO_AUTHORITY_PER_UNIT_DEFAULT,
            gyro_feed_forward_gain: GYRO_FEED_FORWARD_GAIN_DEFAULT,
            gyro_feed_forward_smoothing: GYRO_FEED_FORWARD_SMOOTHING_DEFAULT,
            gyro_yaw_damping: GYRO_YAW_DAMPING_DEFAULT,
            gyro_reference_rpm: GYRO_REFERENCE_RPM_DEFAULT,
            gyro_stress_impact: GYRO_STRESS_IMPACT_DEFAULT,
            servo_stress_impact: SERVO_STRESS_IMPACT_DEFAULT,
            stepper_servo_stress_impact: STEPPER_SERVO_STRESS_IMPACT_DEFAULT,
            console_pixels_per_step: CONSOLE_PIXELS_PER_STEP_DEFAULT,
            console_key_repeat_delay_ms: CONSOLE_KEY_REPEAT_DELAY_MS_DEFAULT,
        }
    }
}

impl AeroworksConfig {
    /// Clamp every field to upstream `ModConfigSpec` bounds.
    pub fn clamped(self) -> Self {
        Self {
            gyro_omega_target: self.gyro_omega_target.clamp(GYRO_OMEGA_TARGET_RANGE.0, GYRO_OMEGA_TARGET_RANGE.1),
            gyro_damping_ratio: self.gyro_damping_ratio.clamp(GYRO_DAMPING_RATIO_RANGE.0, GYRO_DAMPING_RATIO_RANGE.1),
            gyro_authority_per_unit: self
                .gyro_authority_per_unit
                .clamp(GYRO_AUTHORITY_PER_UNIT_RANGE.0, GYRO_AUTHORITY_PER_UNIT_RANGE.1),
            gyro_feed_forward_gain: self
                .gyro_feed_forward_gain
                .clamp(GYRO_FEED_FORWARD_GAIN_RANGE.0, GYRO_FEED_FORWARD_GAIN_RANGE.1),
            gyro_feed_forward_smoothing: self
                .gyro_feed_forward_smoothing
                .clamp(GYRO_FEED_FORWARD_SMOOTHING_RANGE.0, GYRO_FEED_FORWARD_SMOOTHING_RANGE.1),
            gyro_yaw_damping: self.gyro_yaw_damping.clamp(GYRO_YAW_DAMPING_RANGE.0, GYRO_YAW_DAMPING_RANGE.1),
            gyro_reference_rpm: self.gyro_reference_rpm.clamp(GYRO_REFERENCE_RPM_RANGE.0, GYRO_REFERENCE_RPM_RANGE.1),
            gyro_stress_impact: self.gyro_stress_impact.clamp(STRESS_IMPACT_RANGE.0, STRESS_IMPACT_RANGE.1),
            servo_stress_impact: self.servo_stress_impact.clamp(STRESS_IMPACT_RANGE.0, STRESS_IMPACT_RANGE.1),
            stepper_servo_stress_impact: self
                .stepper_servo_stress_impact
                .clamp(STRESS_IMPACT_RANGE.0, STRESS_IMPACT_RANGE.1),
            console_pixels_per_step: self
                .console_pixels_per_step
                .clamp(CONSOLE_PIXELS_PER_STEP_RANGE.0, CONSOLE_PIXELS_PER_STEP_RANGE.1),
            console_key_repeat_delay_ms: self
                .console_key_repeat_delay_ms
                .clamp(CONSOLE_KEY_REPEAT_DELAY_MS_RANGE.0, CONSOLE_KEY_REPEAT_DELAY_MS_RANGE.1),
        }
    }
}

// ---------------------------------------------------------------------------
// Catalog: Blocks, Sockets, Modules, Consoles
// ---------------------------------------------------------------------------

pub const BLOCK_CONTROL_DESK: &str = "aeroworks:control_desk";
pub const BLOCK_CONTROL_STAND: &str = "aeroworks:control_stand";
pub const BLOCK_COPYCAT_CONTROL_DESK: &str = "aeroworks:copycat_control_desk";
pub const BLOCK_COPYCAT_CONTROL_STAND: &str = "aeroworks:copycat_control_stand";
pub const BLOCK_GYROSCOPE: &str = "aeroworks:gyroscope";
pub const BLOCK_JOYSTICK: &str = "aeroworks:joystick";
pub const BLOCK_MECHANICAL_SERVO: &str = "aeroworks:mechanical_servo";
pub const BLOCK_STEPPER_SERVO: &str = "aeroworks:stepper_servo";

pub const ALL_BLOCKS: &[&str] = &[
    BLOCK_CONTROL_DESK,
    BLOCK_CONTROL_STAND,
    BLOCK_COPYCAT_CONTROL_DESK,
    BLOCK_COPYCAT_CONTROL_STAND,
    BLOCK_GYROSCOPE,
    BLOCK_JOYSTICK,
    BLOCK_MECHANICAL_SERVO,
    BLOCK_STEPPER_SERVO,
];

pub const CONSOLE_BLOCKS: &[&str] = &[
    BLOCK_CONTROL_DESK,
    BLOCK_CONTROL_STAND,
    BLOCK_COPYCAT_CONTROL_DESK,
    BLOCK_COPYCAT_CONTROL_STAND,
];

pub fn is_console_block(id: &str) -> bool {
    CONSOLE_BLOCKS.contains(&id)
}

pub fn is_aeroworks_block(id: &str) -> bool {
    ALL_BLOCKS.contains(&id)
}

pub fn block_display_name(id: &str) -> &'static str {
    match id {
        BLOCK_CONTROL_DESK => "Control Desk",
        BLOCK_CONTROL_STAND => "Control Stand",
        BLOCK_COPYCAT_CONTROL_DESK => "Copycat Control Desk",
        BLOCK_COPYCAT_CONTROL_STAND => "Copycat Control Stand",
        BLOCK_GYROSCOPE => "Gyroscope",
        BLOCK_JOYSTICK => "Joystick",
        BLOCK_MECHANICAL_SERVO => "Mechanical Servo",
        BLOCK_STEPPER_SERVO => "Stepper Servo",
        _ => "Unknown Aeroworks Block",
    }
}

/// Sable physics block mass override (matches `data/aeroworks/physics_block_properties/*.json`).
pub fn block_physics_mass(id: &str) -> Option<f64> {
    match id {
        BLOCK_GYROSCOPE => Some(4.0),
        BLOCK_JOYSTICK => Some(0.0),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SocketType {
    Small,
    Large,
    Pedal,
    JoystickHead,
    CopperJoystickHead,
    Pedestal,
    PedestalHead,
    LeverHandle,
    CopperLeverHandle,
    WheelHub,
    YokeGrip,
    CopperYokeGrip,
}

impl SocketType {
    pub const ALL: &[SocketType] = &[
        Self::Small,
        Self::Large,
        Self::Pedal,
        Self::JoystickHead,
        Self::CopperJoystickHead,
        Self::Pedestal,
        Self::PedestalHead,
        Self::LeverHandle,
        Self::CopperLeverHandle,
        Self::WheelHub,
        Self::YokeGrip,
        Self::CopperYokeGrip,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Small => "aeroworks:small",
            Self::Large => "aeroworks:large",
            Self::Pedal => "aeroworks:pedal",
            Self::JoystickHead => "aeroworks:joystick_head",
            Self::CopperJoystickHead => "aeroworks:copper_joystick_head",
            Self::Pedestal => "aeroworks:pedestal",
            Self::PedestalHead => "aeroworks:pedestal_head",
            Self::LeverHandle => "aeroworks:lever_handle",
            Self::CopperLeverHandle => "aeroworks:copper_lever_handle",
            Self::WheelHub => "aeroworks:wheel_hub",
            Self::YokeGrip => "aeroworks:yoke_grip",
            Self::CopperYokeGrip => "aeroworks:copper_yoke_grip",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleKind {
    Button,
    ButtonPanel,
    ButtonKeypad,
    Joystick,
    Lever,
    Pedal,
    ThrottleQuadrant,
    Wheel,
    Yoke,
}

impl ModuleKind {
    pub fn primary_socket(self) -> SocketType {
        match self {
            Self::Button | Self::ButtonPanel | Self::Joystick | Self::Lever | Self::ThrottleQuadrant => {
                SocketType::Small
            }
            Self::ButtonKeypad | Self::Wheel | Self::Yoke => SocketType::Large,
            Self::Pedal => SocketType::Pedal,
        }
    }

    pub fn fits_socket(self, socket: SocketType) -> bool {
        match (self, socket) {
            (Self::Pedal, SocketType::Pedal) => true,
            (Self::Pedal, _) | (_, SocketType::Pedal) => false,
            (Self::ButtonKeypad | Self::Wheel | Self::Yoke, SocketType::Large) => true,
            (Self::Button | Self::ButtonPanel | Self::Joystick | Self::Lever | Self::ThrottleQuadrant, SocketType::Small | SocketType::Large) => true,
            (Self::Button | Self::ButtonPanel, SocketType::JoystickHead | SocketType::CopperJoystickHead | SocketType::LeverHandle | SocketType::CopperLeverHandle) => true,
            _ => false,
        }
    }

    pub fn channel_ids(self) -> &'static [&'static str] {
        match self {
            Self::Button => &["press"],
            Self::ButtonPanel => &["button1", "button2", "button3", "button4"],
            Self::ButtonKeypad => &[
                "button1", "button2", "button3", "button4", "button5", "button6", "button7", "button8", "button9",
            ],
            Self::Joystick => &["x", "y"],
            Self::Lever => &["lever"],
            Self::Pedal => &["pedal"],
            Self::ThrottleQuadrant => &["red", "amber", "green", "blue"],
            Self::Wheel => &["wheel"],
            Self::Yoke => &["x", "y"],
        }
    }

    pub fn degrees_per_step(self) -> f32 {
        match self {
            Self::Lever | Self::Joystick | Self::ThrottleQuadrant => 3.0,
            Self::Wheel => 12.0,
            Self::Yoke => 4.0,
            Self::Pedal => 1.5,
            Self::Button | Self::ButtonPanel | Self::ButtonKeypad => 0.0,
        }
    }

    pub fn base_name(self) -> &'static str {
        match self {
            Self::Button => "button_module",
            Self::ButtonPanel => "button_panel_module",
            Self::ButtonKeypad => "button_keypad_module",
            Self::Joystick => "joystick_module",
            Self::Lever => "lever_module",
            Self::Pedal => "pedal_module",
            Self::ThrottleQuadrant => "throttle_quadrant_module",
            Self::Wheel => "wheel_module",
            Self::Yoke => "yoke_module",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleSpec {
    pub id: &'static str,
    pub kind: ModuleKind,
    pub is_copper: bool,
    pub dye_color: Option<&'static str>,
}

pub const DYE_COLORS: &[&str] = &[
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

pub const ALL_MODULES: &[ModuleSpec] = &[
    // Standard (9)
    ModuleSpec { id: "aeroworks:button_module", kind: ModuleKind::Button, is_copper: false, dye_color: None },
    ModuleSpec { id: "aeroworks:button_panel_module", kind: ModuleKind::ButtonPanel, is_copper: false, dye_color: None },
    ModuleSpec { id: "aeroworks:button_keypad_module", kind: ModuleKind::ButtonKeypad, is_copper: false, dye_color: None },
    ModuleSpec { id: "aeroworks:joystick_module", kind: ModuleKind::Joystick, is_copper: false, dye_color: None },
    ModuleSpec { id: "aeroworks:lever_module", kind: ModuleKind::Lever, is_copper: false, dye_color: None },
    ModuleSpec { id: "aeroworks:pedal_module", kind: ModuleKind::Pedal, is_copper: false, dye_color: None },
    ModuleSpec { id: "aeroworks:throttle_quadrant_module", kind: ModuleKind::ThrottleQuadrant, is_copper: false, dye_color: None },
    ModuleSpec { id: "aeroworks:wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: None },
    ModuleSpec { id: "aeroworks:yoke_module", kind: ModuleKind::Yoke, is_copper: false, dye_color: None },
    // Copper (9)
    ModuleSpec { id: "aeroworks:copper_button_module", kind: ModuleKind::Button, is_copper: true, dye_color: None },
    ModuleSpec { id: "aeroworks:copper_button_panel_module", kind: ModuleKind::ButtonPanel, is_copper: true, dye_color: None },
    ModuleSpec { id: "aeroworks:copper_button_keypad_module", kind: ModuleKind::ButtonKeypad, is_copper: true, dye_color: None },
    ModuleSpec { id: "aeroworks:copper_joystick_module", kind: ModuleKind::Joystick, is_copper: true, dye_color: None },
    ModuleSpec { id: "aeroworks:copper_lever_module", kind: ModuleKind::Lever, is_copper: true, dye_color: None },
    ModuleSpec { id: "aeroworks:copper_pedal_module", kind: ModuleKind::Pedal, is_copper: true, dye_color: None },
    ModuleSpec { id: "aeroworks:copper_throttle_quadrant_module", kind: ModuleKind::ThrottleQuadrant, is_copper: true, dye_color: None },
    ModuleSpec { id: "aeroworks:copper_wheel_module", kind: ModuleKind::Wheel, is_copper: true, dye_color: None },
    ModuleSpec { id: "aeroworks:copper_yoke_module", kind: ModuleKind::Yoke, is_copper: true, dye_color: None },
    // Dyed wheels (16)
    ModuleSpec { id: "aeroworks:white_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("white") },
    ModuleSpec { id: "aeroworks:orange_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("orange") },
    ModuleSpec { id: "aeroworks:magenta_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("magenta") },
    ModuleSpec { id: "aeroworks:light_blue_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("light_blue") },
    ModuleSpec { id: "aeroworks:yellow_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("yellow") },
    ModuleSpec { id: "aeroworks:lime_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("lime") },
    ModuleSpec { id: "aeroworks:pink_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("pink") },
    ModuleSpec { id: "aeroworks:gray_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("gray") },
    ModuleSpec { id: "aeroworks:light_gray_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("light_gray") },
    ModuleSpec { id: "aeroworks:cyan_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("cyan") },
    ModuleSpec { id: "aeroworks:purple_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("purple") },
    ModuleSpec { id: "aeroworks:blue_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("blue") },
    ModuleSpec { id: "aeroworks:brown_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("brown") },
    ModuleSpec { id: "aeroworks:green_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("green") },
    ModuleSpec { id: "aeroworks:red_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("red") },
    ModuleSpec { id: "aeroworks:black_wheel_module", kind: ModuleKind::Wheel, is_copper: false, dye_color: Some("black") },
];

pub fn lookup_module(id: &str) -> Option<&'static ModuleSpec> {
    ALL_MODULES.iter().find(|m| m.id == id)
}

pub fn is_wheel_module(id: &str) -> bool {
    lookup_module(id).is_some_and(|m| m.kind == ModuleKind::Wheel)
}

/// Evaluate all 34 `aeroworks:transform_module` recipes cleanly.
pub fn transform_module_result(base_item: &str, modifier_item: &str) -> Option<&'static str> {
    let spec = lookup_module(base_item)?;
    if modifier_item == "minecraft:copper_ingot" {
        if spec.kind == ModuleKind::Wheel {
            return Some("aeroworks:copper_wheel_module");
        }
        if !spec.is_copper {
            let target_suffix = format!("copper_{}", spec.kind.base_name());
            return ALL_MODULES
                .iter()
                .find(|m| m.id.strip_prefix("aeroworks:") == Some(target_suffix.as_str()))
                .map(|m| m.id);
        }
        return None;
    }
    if modifier_item == "create:andesite_alloy" && spec.is_copper && spec.kind != ModuleKind::Wheel {
        let target_suffix = spec.kind.base_name();
        return ALL_MODULES
            .iter()
            .find(|m| m.id.strip_prefix("aeroworks:") == Some(target_suffix))
            .map(|m| m.id);
    }
    if spec.kind == ModuleKind::Wheel {
        if modifier_item == "minecraft:dried_kelp" {
            return Some("aeroworks:wheel_module");
        }
        if let Some(color) = modifier_item.strip_prefix("minecraft:").and_then(|s| s.strip_suffix("_dye")) {
            return ALL_MODULES
                .iter()
                .find(|m| m.kind == ModuleKind::Wheel && m.dye_color == Some(color))
                .map(|m| m.id);
        }
    }
    None
}

/// Socket layout on a console block (matches `AeroworksConsoles.deskType()` and `standType()`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsoleSocketSpec {
    pub socket_type: SocketType,
    /// Bitmask of other socket indices blocked when this socket is occupied.
    pub blockers: u32,
}

/// Desk layout: sockets 0 (left), 1 (right), 2 (center — blocks 0 & 1), 3 (left pedal), 4 (right pedal).
pub const DESK_SOCKETS: &[ConsoleSocketSpec] = &[
    ConsoleSocketSpec { socket_type: SocketType::Large, blockers: 1 << 2 },
    ConsoleSocketSpec { socket_type: SocketType::Large, blockers: 1 << 2 },
    ConsoleSocketSpec { socket_type: SocketType::Large, blockers: (1 << 0) | (1 << 1) },
    ConsoleSocketSpec { socket_type: SocketType::Pedal, blockers: 0 },
    ConsoleSocketSpec { socket_type: SocketType::Pedal, blockers: 0 },
];

/// Stand layout: sockets 0 (left small), 1 (right small), 2 (center small — blocks 0 & 1), 3 (left pedal), 4 (right pedal).
pub const STAND_SOCKETS: &[ConsoleSocketSpec] = &[
    ConsoleSocketSpec { socket_type: SocketType::Small, blockers: 1 << 2 },
    ConsoleSocketSpec { socket_type: SocketType::Small, blockers: 1 << 2 },
    ConsoleSocketSpec { socket_type: SocketType::Small, blockers: (1 << 0) | (1 << 1) },
    ConsoleSocketSpec { socket_type: SocketType::Pedal, blockers: 0 },
    ConsoleSocketSpec { socket_type: SocketType::Pedal, blockers: 0 },
];

pub fn console_sockets(block_id: &str) -> &'static [ConsoleSocketSpec] {
    match block_id {
        BLOCK_CONTROL_DESK | BLOCK_COPYCAT_CONTROL_DESK => DESK_SOCKETS,
        BLOCK_CONTROL_STAND | BLOCK_COPYCAT_CONTROL_STAND => STAND_SOCKETS,
        _ => &[],
    }
}

// ---------------------------------------------------------------------------
// Servos: SweepDirection, SignalSide, MechanicalServoState, StepperServoState
// ---------------------------------------------------------------------------

pub const SERVO_AT_TARGET_EPSILON: f32 = 0.01;
pub const SERVO_MODIFIER_EPSILON: f32 = 1.0e-4;
pub const STEPPER_MIN_DEGREES: i32 = 1;
pub const STEPPER_MAX_DEGREES: i32 = 180;
pub const STEPPER_DEFAULT_DEGREES: i32 = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepDirection {
    Cw,
    Ccw,
}

impl SweepDirection {
    pub fn wrap(angle: f32) -> f32 {
        let mut r = angle % 360.0;
        if r < 0.0 {
            r += 360.0;
        }
        r
    }

    pub fn shortest_signed(from: f32, to: f32) -> f32 {
        let d = Self::wrap(to - from);
        if d > 180.0 {
            d - 360.0
        } else {
            d
        }
    }

    pub fn arc_length(self, start: f32, end: f32) -> f32 {
        let d = Self::wrap(end - start);
        if d == 0.0 {
            return 0.0;
        }
        match self {
            Self::Cw => d,
            Self::Ccw => 360.0 - d,
        }
    }

    pub fn arc_lerp(self, fraction: f32, start: f32, end: f32) -> f32 {
        let t = fraction.clamp(0.0, 1.0);
        let dist = t * self.arc_length(start, end);
        match self {
            Self::Cw => Self::wrap(start + dist),
            Self::Ccw => Self::wrap(start - dist),
        }
    }

    pub fn forward_distance(self, from: f32, to: f32) -> f32 {
        let d = Self::wrap(to - from);
        match self {
            Self::Cw => d,
            Self::Ccw => {
                if d == 0.0 {
                    0.0
                } else {
                    360.0 - d
                }
            }
        }
    }

    pub fn on_arc(self, angle: f32, start: f32, end: f32) -> bool {
        self.forward_distance(start, angle) <= self.arc_length(start, end) + 0.001
    }

    pub fn signed_arc_delta(self, current: f32, target: f32, start: f32) -> f32 {
        let d = self.forward_distance(start, target) - self.forward_distance(start, current);
        match self {
            Self::Cw => d,
            Self::Ccw => -d,
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Cw => Self::Ccw,
            Self::Ccw => Self::Cw,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cw => "CW",
            Self::Ccw => "CCW",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalSide {
    None,
    Left,
    Right,
    Both,
}

impl SignalSide {
    pub fn sign(self) -> f32 {
        match self {
            Self::None | Self::Both => 0.0,
            Self::Left => -1.0,
            Self::Right => 1.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Both => "Both (held)",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MechanicalServoState {
    pub start_angle: f32,
    pub end_angle: f32,
    pub direction: SweepDirection,
    pub signal_fraction: f32,
    pub current_angle: f32,
    pub target: f32,
    pub moving: bool,
    pub previous_modifier: f32,
    pub input_rpm: f32,
}

impl Default for MechanicalServoState {
    fn default() -> Self {
        Self {
            start_angle: 0.0,
            end_angle: 90.0,
            direction: SweepDirection::Cw,
            signal_fraction: 0.0,
            current_angle: 0.0,
            target: 0.0,
            moving: false,
            previous_modifier: 0.0,
            input_rpm: 0.0,
        }
    }
}

impl MechanicalServoState {
    pub fn apply_config(&mut self, start: f32, end: f32, direction: SweepDirection) {
        self.start_angle = SweepDirection::wrap(start);
        self.end_angle = SweepDirection::wrap(end);
        self.direction = direction;
        self.recompute_resting_target();
    }

    pub fn set_redstone_signal(&mut self, strength: u8) {
        self.signal_fraction = (strength.min(15) as f32) / 15.0;
        self.recompute_resting_target();
    }

    pub fn recompute_resting_target(&mut self) {
        self.target = self.direction.arc_lerp(self.signal_fraction, self.start_angle, self.end_angle);
    }

    pub fn compute_delta(&self) -> f32 {
        if self.direction.on_arc(self.current_angle, self.start_angle, self.end_angle) {
            self.direction.signed_arc_delta(self.current_angle, self.target, self.start_angle)
        } else {
            SweepDirection::shortest_signed(self.current_angle, self.target)
        }
    }

    /// Advance servo one server tick (20 Hz). Returns true if angle or moving state changed.
    pub fn tick(&mut self) -> bool {
        let delta = self.compute_delta();
        if delta.abs() <= SERVO_AT_TARGET_EPSILON {
            let changed = self.moving || self.current_angle != self.target;
            self.current_angle = self.target;
            self.moving = false;
            self.previous_modifier = 0.0;
            return changed;
        }
        let speed_deg_per_tick = self.input_rpm.abs() * 360.0 / (60.0 * 20.0);
        if speed_deg_per_tick <= SERVO_MODIFIER_EPSILON {
            let changed = self.moving;
            self.moving = false;
            self.previous_modifier = 0.0;
            return changed;
        }
        self.moving = true;
        let step = delta.signum() * speed_deg_per_tick.min(delta.abs());
        self.current_angle = SweepDirection::wrap(self.current_angle + step);
        self.previous_modifier = delta.signum();
        if self.compute_delta().abs() <= SERVO_AT_TARGET_EPSILON {
            self.current_angle = self.target;
            self.moving = false;
            self.previous_modifier = 0.0;
        }
        true
    }

    pub fn over_speed_warning(&self) -> bool {
        self.input_rpm.abs() > SERVO_OVER_SPEED_RPM
    }

    pub fn stress_applied(&self, config: &AeroworksConfig) -> f64 {
        (self.input_rpm.abs() as f64) * config.servo_stress_impact
    }

    pub fn analog_output(&self) -> u8 {
        let len = self.direction.arc_length(self.start_angle, self.end_angle);
        if len <= SERVO_AT_TARGET_EPSILON {
            return 0;
        }
        let frac = (self.direction.forward_distance(self.start_angle, self.current_angle) / len).clamp(0.0, 1.0);
        (frac * 15.0).round() as u8
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StepperServoState {
    pub step_degrees: i32,
    pub left_signal: u8,
    pub right_signal: u8,
    pub current_angle: f32,
    pub target: f32,
    pub moving: bool,
    pub input_rpm: f32,
}

impl Default for StepperServoState {
    fn default() -> Self {
        Self {
            step_degrees: STEPPER_DEFAULT_DEGREES,
            left_signal: 0,
            right_signal: 0,
            current_angle: 0.0,
            target: 0.0,
            moving: false,
            input_rpm: 0.0,
        }
    }
}

impl StepperServoState {
    pub fn set_step_degrees(&mut self, deg: i32) {
        self.step_degrees = deg.clamp(STEPPER_MIN_DEGREES, STEPPER_MAX_DEGREES);
        self.recompute_resting_target();
    }

    pub fn set_signals(&mut self, left: u8, right: u8) {
        self.left_signal = left.min(15);
        self.right_signal = right.min(15);
        self.recompute_resting_target();
    }

    pub fn signal_side(&self) -> SignalSide {
        match (self.left_signal > 0, self.right_signal > 0) {
            (true, true) => SignalSide::Both,
            (false, true) => SignalSide::Right,
            (true, false) => SignalSide::Left,
            (false, false) => SignalSide::None,
        }
    }

    pub fn active_signal_strength(&self) -> u8 {
        match self.signal_side() {
            SignalSide::Left => self.left_signal,
            SignalSide::Right => self.right_signal,
            SignalSide::None | SignalSide::Both => 0,
        }
    }

    pub fn recompute_resting_target(&mut self) {
        let side = self.signal_side();
        if side == SignalSide::Both {
            return; // Holds current target when both sides are powered!
        }
        self.target = side.sign() * (self.active_signal_strength() as f32) * (self.step_degrees as f32);
    }

    pub fn tick(&mut self) -> bool {
        let delta = self.target - self.current_angle;
        if delta.abs() <= SERVO_AT_TARGET_EPSILON {
            let changed = self.moving || self.current_angle != self.target;
            self.current_angle = self.target;
            self.moving = false;
            return changed;
        }
        let speed_deg_per_tick = self.input_rpm.abs() * 360.0 / (60.0 * 20.0);
        if speed_deg_per_tick <= SERVO_MODIFIER_EPSILON {
            let changed = self.moving;
            self.moving = false;
            return changed;
        }
        self.moving = true;
        let step = delta.signum() * speed_deg_per_tick.min(delta.abs());
        self.current_angle += step;
        if (self.target - self.current_angle).abs() <= SERVO_AT_TARGET_EPSILON {
            self.current_angle = self.target;
            self.moving = false;
        }
        true
    }

    pub fn over_speed_warning(&self) -> bool {
        self.input_rpm.abs() > SERVO_OVER_SPEED_RPM
    }

    pub fn stress_applied(&self, config: &AeroworksConfig) -> f64 {
        (self.input_rpm.abs() as f64) * config.stepper_servo_stress_impact
    }

    pub fn analog_output(&self) -> u8 {
        self.active_signal_strength()
    }
}

// ---------------------------------------------------------------------------
// Gyroscope PD + Disturbance Observer Controller (exact match to GyroscopeController)
// ---------------------------------------------------------------------------

pub const GYRO_CHASE_RATE: f32 = 0.015625;
pub const GYRO_UNSTABLE_THRESHOLD: u8 = 50;
pub const GYRO_LEVEL_THRESHOLD: u8 = 95;
pub const GYRO_DISTURBANCE_DELTA_OMEGA_CAP: f64 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const UP: Self = Self { x: 0.0, y: 1.0, z: 0.0 };

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn length_sq(self) -> f64 {
        self.dot(self)
    }

    pub fn scale(self, s: f64) -> Self {
        Self { x: self.x * s, y: self.y * s, z: self.z * s }
    }

    pub fn add(self, other: Self) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y, z: self.z + other.z }
    }

    pub fn sub(self, other: Self) -> Self {
        Self { x: self.x - other.x, y: self.y - other.y, z: self.z - other.z }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GyroStatus {
    Off,
    Unstable,
    Underpowered(u8),
    Steady,
    Level,
}

impl GyroStatus {
    pub fn format(self) -> String {
        match self {
            Self::Off => "Off".to_string(),
            Self::Unstable => "Unstable".to_string(),
            Self::Underpowered(pct) => format!("Underpowered ({pct}%)"),
            Self::Steady => "Steady".to_string(),
            Self::Level => "Level".to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GyroGains {
    pub kp: f64,
    pub kd: f64,
    pub authority_scale: f64,
}

/// Exact port of `GyroscopeController.computeGains`.
pub fn compute_gyro_gains(avg_inertia: f64, total_authority: f64, max_scale: f64, config: &AeroworksConfig) -> GyroGains {
    let authority_scale = if avg_inertia <= 0.0 {
        0.0
    } else {
        max_scale.min(total_authority / avg_inertia)
    };
    let w = config.gyro_omega_target;
    let z = config.gyro_damping_ratio;
    let kp_full = w * w * avg_inertia;
    let kd_full = 2.0 * z * w * avg_inertia;
    GyroGains {
        kp: authority_scale * kp_full,
        kd: authority_scale * kd_full,
        authority_scale,
    }
}

/// Exact port of `GyroscopeController.gyroAuthority`.
pub fn gyro_authority(rpm_scale: f64, config: &AeroworksConfig) -> f64 {
    rpm_scale * config.gyro_authority_per_unit
}

/// Exact port of `GyroscopeBlockEntity.currentRpmScale`.
pub fn gyro_rpm_scale(effective_rpm: f32, config: &AeroworksConfig) -> f64 {
    ((effective_rpm.abs() as f64) / config.gyro_reference_rpm).min(1.0)
}

/// Exact port of `GyroscopeController.clampingFactor`.
pub fn gyro_clamping_factor(error: Vec3, omega: Vec3) -> f64 {
    let neg_dot = -error.dot(omega);
    let err_sq = error.length_sq();
    if neg_dot < 0.0 {
        return 0.0;
    }
    if 10.0 * neg_dot < err_sq {
        return 1.0 - neg_dot / (2.0 * err_sq);
    }
    if err_sq < 1.0e-10 {
        return err_sq / (neg_dot + 1.0e-10);
    }
    err_sq / (neg_dot + err_sq)
}

#[derive(Debug, Clone, PartialEq)]
pub struct GyroscopeState {
    pub target_rpm: f32,
    pub effective_rpm: f32,
    pub stabilized_percent: u8,
    pub capacity_percent: u8,
    pub gyro_count: u32,
    pub gyros_needed: u32,
    pub own_signal_x: u8,
    pub own_signal_z: u8,
    pub filtered_disturbance: Vec3,
}

impl Default for GyroscopeState {
    fn default() -> Self {
        Self {
            target_rpm: 0.0,
            effective_rpm: 0.0,
            stabilized_percent: 0,
            capacity_percent: 0,
            gyro_count: 1,
            gyros_needed: 1,
            own_signal_x: 0,
            own_signal_z: 0,
            filtered_disturbance: Vec3::ZERO,
        }
    }
}

impl GyroscopeState {
    pub fn tick(&mut self, config: &AeroworksConfig) {
        self.effective_rpm += (self.target_rpm - self.effective_rpm) * GYRO_CHASE_RATE;
        if (self.target_rpm - self.effective_rpm).abs() < 0.01 {
            self.effective_rpm = self.target_rpm;
        }
        let scale = gyro_rpm_scale(self.effective_rpm, config);
        self.capacity_percent = (scale * 100.0).round().clamp(0.0, 100.0) as u8;
        if self.effective_rpm.abs() < 0.5 {
            self.stabilized_percent = 0;
        } else {
            self.stabilized_percent = self.capacity_percent;
        }
    }

    pub fn status(&self) -> GyroStatus {
        if self.effective_rpm.abs() < 0.5 {
            GyroStatus::Off
        } else if self.stabilized_percent < GYRO_UNSTABLE_THRESHOLD {
            GyroStatus::Unstable
        } else if self.capacity_percent < 100 {
            GyroStatus::Underpowered(self.capacity_percent)
        } else if self.stabilized_percent >= GYRO_LEVEL_THRESHOLD {
            GyroStatus::Level
        } else {
            GyroStatus::Steady
        }
    }

    pub fn stress_applied(&self, config: &AeroworksConfig) -> f64 {
        (self.effective_rpm.abs() as f64) * config.gyro_stress_impact
    }

    pub fn analog_output(&self) -> u8 {
        ((self.stabilized_percent as f32 / 100.0) * 15.0).round().clamp(0.0, 15.0) as u8
    }

    /// Update EMA disturbance estimate clamped to `GYRO_DISTURBANCE_DELTA_OMEGA_CAP`.
    pub fn observe_disturbance(&mut self, measured: Vec3, config: &AeroworksConfig) {
        let len_sq = measured.length_sq();
        let clamped = if len_sq > GYRO_DISTURBANCE_DELTA_OMEGA_CAP * GYRO_DISTURBANCE_DELTA_OMEGA_CAP {
            measured.scale(GYRO_DISTURBANCE_DELTA_OMEGA_CAP / len_sq.sqrt())
        } else {
            measured
        };
        let a = config.gyro_feed_forward_smoothing;
        self.filtered_disturbance = self
            .filtered_disturbance
            .scale(1.0 - a)
            .add(clamped.scale(a * config.gyro_feed_forward_gain));
    }
}

/// Compute fleet capacity metrics across all active gyroscopes in a dimension.
pub fn compute_gyro_fleet_capacity(effective_rpms: &[f32], ship_inertia: f64, config: &AeroworksConfig) -> (u8, u32, u32) {
    let count = effective_rpms.len() as u32;
    let total_auth: f64 = effective_rpms
        .iter()
        .map(|&rpm| gyro_authority(gyro_rpm_scale(rpm, config), config))
        .sum();
    let needed = if ship_inertia <= 0.0 {
        0
    } else {
        (ship_inertia / config.gyro_authority_per_unit).ceil() as u32
    };
    let cap_pct = if ship_inertia <= 0.0 {
        if total_auth > 0.0 { 100 } else { 0 }
    } else {
        ((total_auth / ship_inertia) * 100.0).round().clamp(0.0, 100.0) as u8
    };
    (cap_pct, count, needed)
}

// ---------------------------------------------------------------------------
// Controls: ChannelTravel, ChannelNumber, ChannelTuning, ConsoleState, JoystickState
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelTravel {
    Full,
    Negative,
    Positive,
}

impl ChannelTravel {
    pub fn clamp_low(self) -> i8 {
        match self {
            Self::Positive => 0,
            Self::Full | Self::Negative => -15,
        }
    }

    pub fn clamp_high(self) -> i8 {
        match self {
            Self::Negative => 0,
            Self::Full | Self::Positive => 15,
        }
    }

    pub fn clamp(self, raw: i8) -> i8 {
        raw.clamp(self.clamp_low(), self.clamp_high())
    }

    pub fn next(self) -> Self {
        match self {
            Self::Full => Self::Negative,
            Self::Negative => Self::Positive,
            Self::Positive => Self::Full,
        }
    }

    pub fn display(self, raw: f32) -> f32 {
        match self {
            Self::Full => (raw / 15.0).clamp(-1.0, 1.0),
            Self::Negative => (raw / 15.0).clamp(-1.0, 0.0),
            Self::Positive => (raw / 15.0).clamp(0.0, 1.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelNumber {
    OutputMin,
    OutputMax,
    Deadzone,
    Sensitivity,
    SpringDelay,
    SpringSpeed,
    StepSize,
}

impl ChannelNumber {
    pub fn min(self) -> i32 {
        match self {
            Self::OutputMin | Self::OutputMax | Self::Deadzone | Self::SpringDelay => 0,
            Self::Sensitivity => 10,
            Self::SpringSpeed => 25,
            Self::StepSize => 1,
        }
    }

    pub fn max(self) -> i32 {
        match self {
            Self::OutputMin | Self::OutputMax | Self::StepSize => 15,
            Self::Deadzone => 20,
            Self::Sensitivity => 400,
            Self::SpringDelay => 5000,
            Self::SpringSpeed => 2000,
        }
    }
}

/// Exact port of `ModuleConfig.ChannelTuning`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelTuning {
    pub deadzone: i32,
    pub sensitivity: i32,
    pub output_min: i32,
    pub output_max: i32,
    pub spring_delay_ms: i32,
    pub spring_speed: i32,
    pub step_size: i32,
}

impl Default for ChannelTuning {
    fn default() -> Self {
        Self {
            deadzone: 0,
            sensitivity: 100,
            output_min: 0,
            output_max: 15,
            spring_delay_ms: 300,
            spring_speed: 100,
            step_size: 1,
        }
    }
}

impl ChannelTuning {
    pub fn clamped(self) -> Self {
        Self {
            deadzone: self.deadzone.clamp(0, 20),
            sensitivity: self.sensitivity.clamp(10, 400),
            output_min: self.output_min.clamp(0, 15),
            output_max: self.output_max.clamp(0, 15),
            spring_delay_ms: self.spring_delay_ms.clamp(0, 5000),
            spring_speed: self.spring_speed.clamp(25, 2000),
            step_size: self.step_size.clamp(1, 15),
        }
    }

    /// Exact port of `ChannelTuning.outputFor(int raw)`.
    pub fn output_for(self, raw_mag: i32) -> i32 {
        self.output_min + (((raw_mag * (self.output_max - self.output_min)) as f32) / 15.0).round() as i32
    }

    /// Exact port of `ChannelTuning.stepMagnitude(int rawMag, boolean up)`.
    pub fn step_magnitude(self, raw_mag: i32, up: bool) -> i32 {
        let delta = if up { self.step_size } else { -self.step_size };
        let dir = (self.output_max - self.output_min).signum();
        let cur = dir * self.output_for(raw_mag);
        if dir == 0 {
            return raw_mag;
        }
        let target_scaled = (cur + delta).clamp(dir * self.output_min, dir * self.output_max);
        let target = target_scaled * dir;
        self.smallest_raw_for(target, dir)
    }

    pub fn smallest_raw_for(self, target: i32, dir: i32) -> i32 {
        for r in 0..=15 {
            if dir * self.output_for(r) >= dir * target {
                return r;
            }
        }
        15
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountedModule {
    pub module_id: String,
    pub travel: ChannelTravel,
    pub tuning: ChannelTuning,
    pub channel_values: BTreeMap<String, i8>,
}

impl MountedModule {
    pub fn new(module_id: String) -> Self {
        let mut channel_values = BTreeMap::new();
        if let Some(spec) = lookup_module(&module_id) {
            for &ch in spec.kind.channel_ids() {
                channel_values.insert(ch.to_string(), 0);
            }
        }
        Self {
            module_id,
            travel: ChannelTravel::Full,
            tuning: ChannelTuning::default(),
            channel_values,
        }
    }

    pub fn primary_output(&self) -> u8 {
        let raw = self.channel_values.values().next().copied().unwrap_or(0);
        self.tuning.output_for(self.travel.clamp(raw).unsigned_abs() as i32).clamp(0, 15) as u8
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleState {
    pub block_id: String,
    pub mounted: BTreeMap<usize, MountedModule>,
    pub active_player: Option<u128>,
}

impl ConsoleState {
    pub fn new(block_id: impl Into<String>) -> Self {
        Self {
            block_id: block_id.into(),
            mounted: BTreeMap::new(),
            active_player: None,
        }
    }

    pub fn sockets(&self) -> &'static [ConsoleSocketSpec] {
        console_sockets(&self.block_id)
    }

    pub fn is_socket_blocked(&self, idx: usize) -> bool {
        let sockets = self.sockets();
        let Some(spec) = sockets.get(idx) else {
            return true;
        };
        self.mounted.keys().any(|&other| {
            sockets
                .get(other)
                .is_some_and(|o| (o.blockers & (1 << idx)) != 0)
                || (spec.blockers & (1 << other)) != 0
        })
    }

    /// Mount `module_id` into the first free compatible unblocked socket.
    pub fn try_mount(&mut self, module_id: &str) -> Option<usize> {
        let spec = lookup_module(module_id)?;
        let sockets = self.sockets();
        for (idx, socket) in sockets.iter().enumerate() {
            if self.mounted.contains_key(&idx) || self.is_socket_blocked(idx) {
                continue;
            }
            if spec.kind.fits_socket(socket.socket_type) {
                self.mounted.insert(idx, MountedModule::new(module_id.to_string()));
                return Some(idx);
            }
        }
        None
    }

    pub fn try_mount_at(&mut self, idx: usize, module_id: &str) -> bool {
        let Some(spec) = lookup_module(module_id) else {
            return false;
        };
        let Some(socket) = self.sockets().get(idx) else {
            return false;
        };
        if self.mounted.contains_key(&idx) || self.is_socket_blocked(idx) {
            return false;
        }
        if !spec.kind.fits_socket(socket.socket_type) {
            return false;
        }
        self.mounted.insert(idx, MountedModule::new(module_id.to_string()));
        true
    }

    pub fn unmount(&mut self, idx: usize) -> Option<MountedModule> {
        self.mounted.remove(&idx)
    }

    pub fn set_channel(&mut self, idx: usize, ch_id: &str, raw: i8) -> Option<i8> {
        let m = self.mounted.get_mut(&idx)?;
        let clamped = m.travel.clamp(raw);
        m.channel_values.insert(ch_id.to_string(), clamped);
        Some(clamped)
    }

    pub fn set_primary_channel(&mut self, idx: usize, raw: i8) -> Option<i8> {
        let m = self.mounted.get_mut(&idx)?;
        let first_key = m.channel_values.keys().next()?.clone();
        let clamped = m.travel.clamp(raw);
        m.channel_values.insert(first_key, clamped);
        Some(clamped)
    }

    pub fn enter_session(&mut self, player: u128) -> Result<(), &'static str> {
        if self.mounted.is_empty() {
            return Err("No modules mounted");
        }
        if let Some(cur) = self.active_player {
            if cur != player {
                return Err("Console is already in use");
            }
        }
        self.active_player = Some(player);
        Ok(())
    }

    pub fn exit_session(&mut self, player: u128) -> bool {
        if self.active_player == Some(player) {
            self.active_player = None;
            true
        } else {
            false
        }
    }

    pub fn analog_output(&self) -> u8 {
        self.mounted.values().map(MountedModule::primary_output).max().unwrap_or(0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoystickState {
    pub x: i8,
    pub y: i8,
    pub spring_back: bool,
    pub active_player: Option<u128>,
}

impl Default for JoystickState {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            spring_back: true,
            active_player: None,
        }
    }
}

impl JoystickState {
    pub fn set_axes(&mut self, x: i8, y: i8) {
        self.x = x.clamp(-15, 15);
        self.y = y.clamp(-15, 15);
    }

    pub fn tick(&mut self) {
        if self.spring_back && self.active_player.is_none() {
            if self.x > 0 {
                self.x -= 1;
            } else if self.x < 0 {
                self.x += 1;
            }
            if self.y > 0 {
                self.y -= 1;
            } else if self.y < 0 {
                self.y += 1;
            }
        }
    }

    pub fn analog_output(&self) -> u8 {
        self.x.unsigned_abs().max(self.y.unsigned_abs()).min(15)
    }
}

// ---------------------------------------------------------------------------
// Deterministic WorldState + Compact Serialization
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum BlockStateEntry {
    Console(ConsoleState),
    Gyroscope(GyroscopeState),
    Joystick(JoystickState),
    MechanicalServo(MechanicalServoState),
    StepperServo(StepperServoState),
}

impl BlockStateEntry {
    pub fn for_block(block_id: &str) -> Option<Self> {
        match block_id {
            b if is_console_block(b) => Some(Self::Console(ConsoleState::new(b))),
            BLOCK_GYROSCOPE => Some(Self::Gyroscope(GyroscopeState::default())),
            BLOCK_JOYSTICK => Some(Self::Joystick(JoystickState::default())),
            BLOCK_MECHANICAL_SERVO => Some(Self::MechanicalServo(MechanicalServoState::default())),
            BLOCK_STEPPER_SERVO => Some(Self::StepperServo(StepperServoState::default())),
            _ => None,
        }
    }

    pub fn analog_output(&self) -> u8 {
        match self {
            Self::Console(c) => c.analog_output(),
            Self::Gyroscope(g) => g.analog_output(),
            Self::Joystick(j) => j.analog_output(),
            Self::MechanicalServo(s) => s.analog_output(),
            Self::StepperServo(s) => s.analog_output(),
        }
    }
}

pub type BlockKey = (String, [i32; 3]);

#[derive(Debug, Default, Clone)]
pub struct WorldState {
    pub config: AeroworksConfig,
    pub blocks: BTreeMap<BlockKey, BlockStateEntry>,
}

impl WorldState {
    pub fn release_player(&mut self, player: u128) -> usize {
        let mut released = 0;
        for entry in self.blocks.values_mut() {
            match entry {
                BlockStateEntry::Console(c) => {
                    if c.exit_session(player) {
                        released += 1;
                    }
                }
                BlockStateEntry::Joystick(j) if j.active_player == Some(player) => {
                    j.active_player = None;
                    released += 1;
                }
                _ => {}
            }
        }
        released
    }

    /// Tick all placed Aeroworks blocks and recompute gyroscope fleet status per dimension.
    pub fn tick_all(&mut self) {
        let mut gyros_by_dim: BTreeMap<String, Vec<f32>> = BTreeMap::new();
        for ((dim, _), entry) in &mut self.blocks {
            match entry {
                BlockStateEntry::MechanicalServo(s) => {
                    s.tick();
                }
                BlockStateEntry::StepperServo(s) => {
                    s.tick();
                }
                BlockStateEntry::Joystick(j) => {
                    j.tick();
                }
                BlockStateEntry::Gyroscope(g) => {
                    g.tick(&self.config);
                    gyros_by_dim.entry(dim.clone()).or_default().push(g.effective_rpm);
                }
                BlockStateEntry::Console(_) => {}
            }
        }
        for ((dim, _), entry) in &mut self.blocks {
            if let BlockStateEntry::Gyroscope(g) = entry {
                if let Some(rpms) = gyros_by_dim.get(dim) {
                    let (cap, count, needed) =
                        compute_gyro_fleet_capacity(rpms, self.config.gyro_authority_per_unit, &self.config);
                    g.capacity_percent = cap;
                    g.gyro_count = count;
                    g.gyros_needed = needed.max(1);
                }
            }
        }
    }

    /// Deterministic line-based persistence format (no external serde dependency).
    pub fn encode(&self) -> String {
        let mut out = String::from("AEROWORKS_V1\n");
        for ((dim, [x, y, z]), entry) in &self.blocks {
            match entry {
                BlockStateEntry::Gyroscope(g) => {
                    out.push_str(&format!("G|{dim}|{x}|{y}|{z}|{:.4}|{:.4}\n", g.target_rpm, g.effective_rpm));
                }
                BlockStateEntry::Joystick(j) => {
                    out.push_str(&format!("J|{dim}|{x}|{y}|{z}|{}|{}|{}\n", j.x, j.y, u8::from(j.spring_back)));
                }
                BlockStateEntry::MechanicalServo(s) => {
                    let dir = if s.direction == SweepDirection::Cw { "CW" } else { "CCW" };
                    out.push_str(&format!(
                        "M|{dim}|{x}|{y}|{z}|{:.3}|{:.3}|{dir}|{:.4}|{:.3}|{:.3}\n",
                        s.start_angle, s.end_angle, s.signal_fraction, s.current_angle, s.input_rpm
                    ));
                }
                BlockStateEntry::StepperServo(s) => {
                    out.push_str(&format!(
                        "S|{dim}|{x}|{y}|{z}|{}|{}|{}|{:.3}|{:.3}\n",
                        s.step_degrees, s.left_signal, s.right_signal, s.current_angle, s.input_rpm
                    ));
                }
                BlockStateEntry::Console(c) => {
                    out.push_str(&format!(
                        "C|{dim}|{x}|{y}|{z}|{}|{}\n",
                        c.block_id,
                        encode_console_contents(c)
                    ));
                }
            }
        }
        out
    }

    pub fn decode(data: &str) -> Self {
        let mut ws = Self::default();
        let mut lines = data.lines();
        if lines.next() != Some("AEROWORKS_V1") {
            return ws;
        }
        for line in lines {
            let parts: Vec<&str> = line.split('|').collect();
            if parts.len() < 6 {
                continue;
            }
            let (Ok(x), Ok(y), Ok(z)) = (parts[2].parse(), parts[3].parse(), parts[4].parse()) else {
                continue;
            };
            let key = (parts[1].to_string(), [x, y, z]);
            match parts[0] {
                "G" if parts.len() >= 7 => {
                    if let (Ok(t), Ok(e)) = (parts[5].parse(), parts[6].parse()) {
                        let mut g = GyroscopeState { target_rpm: t, effective_rpm: e, ..Default::default() };
                        g.tick(&ws.config);
                        ws.blocks.insert(key, BlockStateEntry::Gyroscope(g));
                    }
                }
                "J" if parts.len() >= 8 => {
                    if let (Ok(jx), Ok(jy), Ok(sb)) = (parts[5].parse::<i8>(), parts[6].parse::<i8>(), parts[7].parse::<u8>()) {
                        ws.blocks.insert(
                            key,
                            BlockStateEntry::Joystick(JoystickState {
                                x: jx.clamp(-15, 15),
                                y: jy.clamp(-15, 15),
                                spring_back: sb != 0,
                                active_player: None,
                            }),
                        );
                    }
                }
                "M" if parts.len() >= 11 => {
                    if let (Ok(st), Ok(en), Ok(sf), Ok(cur), Ok(rpm)) = (
                        parts[5].parse::<f32>(),
                        parts[6].parse::<f32>(),
                        parts[8].parse::<f32>(),
                        parts[9].parse::<f32>(),
                        parts[10].parse::<f32>(),
                    ) {
                        let dir = if parts[7] == "CCW" { SweepDirection::Ccw } else { SweepDirection::Cw };
                        let mut s = MechanicalServoState::default();
                        s.apply_config(st, en, dir);
                        s.signal_fraction = sf.clamp(0.0, 1.0);
                        s.recompute_resting_target();
                        s.current_angle = SweepDirection::wrap(cur);
                        s.input_rpm = rpm;
                        ws.blocks.insert(key, BlockStateEntry::MechanicalServo(s));
                    }
                }
                "S" if parts.len() >= 10 => {
                    if let (Ok(step), Ok(l), Ok(r), Ok(cur), Ok(rpm)) = (
                        parts[5].parse::<i32>(),
                        parts[6].parse::<u8>(),
                        parts[7].parse::<u8>(),
                        parts[8].parse::<f32>(),
                        parts[9].parse::<f32>(),
                    ) {
                        let mut s = StepperServoState::default();
                        s.set_step_degrees(step);
                        s.set_signals(l, r);
                        s.current_angle = cur;
                        s.input_rpm = rpm;
                        ws.blocks.insert(key, BlockStateEntry::StepperServo(s));
                    }
                }
                "C" if parts.len() >= 7 => {
                    let mut c = ConsoleState::new(parts[5]);
                    decode_console_contents(&mut c, parts[6]);
                    ws.blocks.insert(key, BlockStateEntry::Console(c));
                }
                _ => {}
            }
        }
        ws
    }
}
