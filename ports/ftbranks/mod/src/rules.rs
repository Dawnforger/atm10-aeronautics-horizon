//! Pure domain rules for FTB Ranks (`ftbranks`).
//!
//! Zero Horizon types; unit-tested standalone in `tests/logic`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ftbranks";

/// Permission handler ID registered with Horizon's permission service.
pub const HANDLER_ID: &str = "ftbranks:ranks";

/// Permission node controlling player display name formatting.
pub const NODE_NAME_FORMAT: &str = "ftbranks.name_format";

/// Permission nodes controlling chat message styling.
pub const NODE_CHAT_COLOR: &str = "ftbranks.chat_text.color";
pub const NODE_CHAT_BOLD: &str = "ftbranks.chat_text.bold";
pub const NODE_CHAT_ITALIC: &str = "ftbranks.chat_text.italic";
pub const NODE_CHAT_UNDERLINED: &str = "ftbranks.chat_text.underlined";
pub const NODE_CHAT_STRIKETHROUGH: &str = "ftbranks.chat_text.strikethrough";
pub const NODE_CHAT_OBFUSCATED: &str = "ftbranks.chat_text.obfuscated";

/// Prefix for command-permission nodes (`command.<root>[.<subcmd>...]`).
pub const NODE_COMMAND_PREFIX: &str = "command.";

/// Check whether a string is a valid namespaced or simple identifier.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Strip legacy trailing `.*` wildcard suffixes matching upstream FTB Ranks
/// (`RankImpl.fromSNBT` / `PlayerRankData.fromSNBT`). Returns `(canonical, stripped)`.
pub fn strip_wildcard_suffix(node: &str) -> (&str, bool) {
    let mut cur = node;
    let mut changed = false;
    while let Some(prefix) = cur.strip_suffix(".*") {
        cur = prefix;
        changed = true;
    }
    (cur, changed)
}

/// Reserved top-level rank fields matching upstream `RankImpl.SPECIAL_FIELDS`.
pub fn is_reserved_rank_field(node: &str) -> bool {
    matches!(node, "name" | "power" | "condition")
}

/// Normalize a display name into a rank ID matching FTB Ranks:
/// lowercase, `+` -> `_plus`, `[^a-z0-9_]` -> `_`, collapse repeated `_`.
pub fn normalize_rank_name(name: &str) -> String {
    let lowered = name.to_ascii_lowercase().replace('+', "_plus");
    let mut out = String::with_capacity(lowered.len());
    let mut prev_underscore = false;
    for ch in lowered.chars() {
        let mapped = if ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_' {
            ch
        } else {
            '_'
        };
        if mapped == '_' {
            if !prev_underscore {
                out.push('_');
            }
            prev_underscore = true;
        } else {
            out.push(mapped);
            prev_underscore = false;
        }
    }
    out
}

/// Format a UUID (`u128`) as lowercase hyphenated hex (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`).
pub fn format_uuid(uuid: u128) -> String {
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        (uuid >> 96) as u32,
        ((uuid >> 80) & 0xffff) as u16,
        ((uuid >> 64) & 0xffff) as u16,
        ((uuid >> 48) & 0xffff) as u16,
        (uuid & 0x0000_ffff_ffff_ffff) as u64,
    )
}

/// Parse a UUID from hyphenated or compact hex.
pub fn parse_uuid(s: &str) -> Option<u128> {
    let clean: String = s.chars().filter(|c| *c != '-').collect();
    if clean.len() != 32 {
        return None;
    }
    u128::from_str_radix(&clean, 16).ok()
}

/// Generate a deterministic offline-style UUID (`u128`) from a player name when no real profile exists.
pub fn offline_uuid_from_name(name: &str) -> u128 {
    // Simple deterministic FNV-1a 128-bit hash so offline lookups stay stable without extra crates.
    let mut hash: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    for b in name.to_ascii_lowercase().bytes() {
        hash ^= u128::from(b);
        hash = hash.wrapping_mul(PRIME);
    }
    // Set version 3 / variant bits (RFC 4122).
    (hash & 0xffff_ffff_ffff_0fff_3fff_ffff_ffff_ffff) | 0x0000_0000_0000_3000_8000_0000_0000_0000
}

// ---------------------------------------------------------------------------
// Permission values
// ---------------------------------------------------------------------------

/// Typed permission value stored in ranks and player overrides.
#[derive(Clone, Debug, PartialEq)]
pub enum PermValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Missing,
}

impl PermValue {
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Missing)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            Self::Int(i) => Some(*i != 0),
            Self::Float(f) => Some(*f != 0.0 && !f.is_nan()),
            Self::Str(s) => {
                if s.eq_ignore_ascii_case("true") {
                    Some(true)
                } else if s.eq_ignore_ascii_case("false") {
                    Some(false)
                } else {
                    None
                }
            }
            Self::Missing => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(i) => Some(*i),
            Self::Float(f) => f.is_finite().then_some(*f as i64),
            Self::Bool(b) => Some(i64::from(*b)),
            Self::Str(s) => s.trim().parse::<i64>().ok(),
            Self::Missing => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Float(f) => Some(*f),
            Self::Int(i) => Some(*i as f64),
            Self::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            Self::Str(s) => s.trim().parse::<f64>().ok(),
            Self::Missing => None,
        }
    }

    pub fn as_str(&self) -> Option<String> {
        match self {
            Self::Str(s) => Some(s.clone()),
            Self::Bool(b) => Some(b.to_string()),
            Self::Int(i) => Some(i.to_string()),
            Self::Float(f) => Some(format_float(*f)),
            Self::Missing => None,
        }
    }

    /// Format value cleanly for command feedback / config display.
    pub fn to_display_string(&self) -> String {
        match self {
            Self::Bool(b) => b.to_string(),
            Self::Int(i) => i.to_string(),
            Self::Float(f) => format_float(*f),
            Self::Str(s) => s.clone(),
            Self::Missing => String::new(),
        }
    }

    fn to_json(&self) -> JsonValue {
        match self {
            Self::Bool(b) => JsonValue::Bool(*b),
            Self::Int(i) => JsonValue::Int(*i),
            Self::Float(f) => JsonValue::Float(*f),
            Self::Str(s) => JsonValue::Str(s.clone()),
            Self::Missing => JsonValue::Null,
        }
    }

    fn from_json(val: &JsonValue) -> Self {
        match val {
            JsonValue::Bool(b) => Self::Bool(*b),
            JsonValue::Int(i) => Self::Int(*i),
            JsonValue::Float(f) => Self::Float(*f),
            JsonValue::Str(s) => Self::Str(s.clone()),
            JsonValue::Null | JsonValue::Array(_) | JsonValue::Object(_) => Self::Missing,
        }
    }
}

fn format_float(f: f64) -> String {
    if f.fract() == 0.0 && f.is_finite() {
        format!("{f:.1}")
    } else {
        format!("{f}")
    }
}

/// Parse a permission value string matching FTB Ranks' `FTBRanksAPIImpl.parsePermissionValue`:
/// - `"..."` (matching outer quotes) forces `Str` with quotes removed
/// - `true` / `false` (ASCII case-insensitive) -> `Bool`
/// - integer literal -> `Int`
/// - finite float literal -> `Float`
/// - anything else -> `Str`
pub fn parse_permission_value(raw: &str) -> PermValue {
    let s = raw.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        return PermValue::Str(s[1..s.len() - 1].to_owned());
    }
    if s.eq_ignore_ascii_case("true") {
        return PermValue::Bool(true);
    }
    if s.eq_ignore_ascii_case("false") {
        return PermValue::Bool(false);
    }
    if let Ok(i) = s.parse::<i64>() {
        return PermValue::Int(i);
    }
    if let Ok(f) = s.parse::<f64>()
        && f.is_finite()
        && !s.is_empty()
        && s.bytes()
            .next()
            .is_some_and(|b| b.is_ascii_digit() || b == b'-' || b == b'+' || b == b'.')
    {
        return PermValue::Float(f);
    }
    PermValue::Str(s.to_owned())
}

// ---------------------------------------------------------------------------
// Conditions (all 15 FTB Ranks built-in types)
// ---------------------------------------------------------------------------

/// Time unit for the `playtime` condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeUnit {
    Ticks,
    Seconds,
    Minutes,
    Hours,
    Days,
    Weeks,
}

impl TimeUnit {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "ticks" | "tick" => Some(Self::Ticks),
            "seconds" | "second" | "s" => Some(Self::Seconds),
            "minutes" | "minute" | "m" => Some(Self::Minutes),
            "hours" | "hour" | "h" => Some(Self::Hours),
            "days" | "day" | "d" => Some(Self::Days),
            "weeks" | "week" | "w" => Some(Self::Weeks),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ticks => "ticks",
            Self::Seconds => "seconds",
            Self::Minutes => "minutes",
            Self::Hours => "hours",
            Self::Days => "days",
            Self::Weeks => "weeks",
        }
    }

    /// Tick multiplier matching FTB Ranks `PlaytimeCondition`.
    pub fn ticks_multiplier(self) -> i64 {
        match self {
            Self::Ticks => 1,
            Self::Seconds => 20,
            Self::Minutes => 1_200,
            Self::Hours => 72_000,
            Self::Days => 1_728_000,
            Self::Weeks => 12_096_000,
        }
    }
}

/// Comparison operator for the `stat` condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueCheck {
    Eq,
    Ne,
    Gt,
    Ge,
    Lt,
    Le,
}

impl ValueCheck {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "==" | "equals" | "equal" | "=" => Some(Self::Eq),
            "!=" | "not_equals" | "not" => Some(Self::Ne),
            ">" | "greater" => Some(Self::Gt),
            ">=" | "greater_or_equal" => Some(Self::Ge),
            "<" | "lesser" => Some(Self::Lt),
            "<=" | "lesser_or_equal" => Some(Self::Le),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "==",
            Self::Ne => "!=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::Lt => "<",
            Self::Le => "<=",
        }
    }

    pub fn matches(self, actual: i64, expected: i64) -> bool {
        match self {
            Self::Eq => actual == expected,
            Self::Ne => actual != expected,
            Self::Gt => actual > expected,
            Self::Ge => actual >= expected,
            Self::Lt => actual < expected,
            Self::Le => actual <= expected,
        }
    }
}

/// All 15 built-in FTB Ranks rank conditions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    Default,
    AlwaysActive,
    Op,
    CreativeMode,
    FakePlayer,
    Spawn,
    Dimension(String),
    Playtime {
        time: i64,
        unit: TimeUnit,
    },
    Stat {
        stat: String,
        value: i64,
        check: ValueCheck,
    },
    RankAdded(String),
    RankApplies(String),
    Not(Box<Condition>),
    And(Vec<Condition>),
    Or(Vec<Condition>),
    Xor(Box<Condition>, Box<Condition>),
}

impl Condition {
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::AlwaysActive => "always_active",
            Self::Op => "op",
            Self::CreativeMode => "creative_mode",
            Self::FakePlayer => "fake_player",
            Self::Spawn => "spawn",
            Self::Dimension(_) => "dimension",
            Self::Playtime { .. } => "playtime",
            Self::Stat { .. } => "stat",
            Self::RankAdded(_) => "rank_added",
            Self::RankApplies(_) => "rank_applies",
            Self::Not(_) => "not",
            Self::And(_) => "and",
            Self::Or(_) => "or",
            Self::Xor(_, _) => "xor",
        }
    }

    pub fn is_default(&self) -> bool {
        matches!(self, Self::Default)
    }

    /// Whether it, or a condition in it, asks for one of the player's statistics.
    pub fn reads_stats(&self) -> bool {
        match self {
            Self::Stat { .. } => true,
            Self::Not(c) => c.reads_stats(),
            Self::And(cs) | Self::Or(cs) => cs.iter().any(Self::reads_stats),
            Self::Xor(a, b) => a.reads_stats() || b.reads_stats(),
            _ => false,
        }
    }

    pub fn is_simple(&self) -> bool {
        matches!(
            self,
            Self::Default
                | Self::AlwaysActive
                | Self::Op
                | Self::CreativeMode
                | Self::FakePlayer
                | Self::Spawn
        )
    }

    /// Human-readable summary for `/ftbranks show_rank`.
    pub fn describe(&self) -> String {
        match self {
            Self::Default => "(empty — assign members manually)".to_owned(),
            Self::AlwaysActive => "always_active".to_owned(),
            Self::Op => "op".to_owned(),
            Self::CreativeMode => "creative_mode".to_owned(),
            Self::FakePlayer => "fake_player".to_owned(),
            Self::Spawn => "spawn".to_owned(),
            Self::Dimension(d) => format!("dimension({d})"),
            Self::Playtime { time, unit } => format!("playtime({time} {})", unit.as_str()),
            Self::Stat { stat, value, check } => format!("stat({stat} {} {value})", check.as_str()),
            Self::RankAdded(r) => format!("rank_added({r})"),
            Self::RankApplies(r) => format!("rank_applies({r})"),
            Self::Not(c) => format!("not({})", c.describe()),
            Self::And(cs) => {
                let inner: Vec<String> = cs.iter().map(Self::describe).collect();
                format!("and({})", inner.join(", "))
            }
            Self::Or(cs) => {
                let inner: Vec<String> = cs.iter().map(Self::describe).collect();
                format!("or({})", inner.join(", "))
            }
            Self::Xor(a, b) => format!("xor({}, {})", a.describe(), b.describe()),
        }
    }

    pub fn to_json(&self) -> JsonValue {
        if self.is_simple() {
            return JsonValue::Str(self.kind_name().to_owned());
        }
        let mut obj = BTreeMap::new();
        obj.insert("type".to_owned(), JsonValue::Str(self.kind_name().to_owned()));
        match self {
            Self::Dimension(dim) => {
                obj.insert("dimension".to_owned(), JsonValue::Str(dim.clone()));
            }
            Self::Playtime { time, unit } => {
                obj.insert("time".to_owned(), JsonValue::Int(*time));
                obj.insert("time_unit".to_owned(), JsonValue::Str(unit.as_str().to_owned()));
            }
            Self::Stat { stat, value, check } => {
                obj.insert("stat".to_owned(), JsonValue::Str(stat.clone()));
                obj.insert("value".to_owned(), JsonValue::Int(*value));
                obj.insert("value_check".to_owned(), JsonValue::Str(check.as_str().to_owned()));
            }
            Self::RankAdded(r) | Self::RankApplies(r) => {
                obj.insert("rank".to_owned(), JsonValue::Str(r.clone()));
            }
            Self::Not(c) => {
                obj.insert("condition".to_owned(), c.to_json());
            }
            Self::And(cs) | Self::Or(cs) => {
                obj.insert(
                    "conditions".to_owned(),
                    JsonValue::Array(cs.iter().map(Self::to_json).collect()),
                );
            }
            Self::Xor(a, b) => {
                obj.insert(
                    "conditions".to_owned(),
                    JsonValue::Array(vec![a.to_json(), b.to_json()]),
                );
            }
            Self::Default
            | Self::AlwaysActive
            | Self::Op
            | Self::CreativeMode
            | Self::FakePlayer
            | Self::Spawn => {}
        }
        JsonValue::Object(obj)
    }

    pub fn from_json(val: &JsonValue) -> Result<Self, String> {
        match val {
            JsonValue::Str(s) => match s.trim().to_ascii_lowercase().as_str() {
                "default" | "" => Ok(Self::Default),
                "always_active" => Ok(Self::AlwaysActive),
                "op" => Ok(Self::Op),
                "creative_mode" => Ok(Self::CreativeMode),
                "fake_player" => Ok(Self::FakePlayer),
                "spawn" => Ok(Self::Spawn),
                other => Err(format!("unknown or parameterized condition '{other}'")),
            },
            JsonValue::Object(map) => {
                let kind = map
                    .get("type")
                    .and_then(JsonValue::as_str)
                    .ok_or_else(|| "condition object missing 'type' field".to_owned())?;
                match kind.trim().to_ascii_lowercase().as_str() {
                    "default" => Ok(Self::Default),
                    "always_active" => Ok(Self::AlwaysActive),
                    "op" => Ok(Self::Op),
                    "creative_mode" => Ok(Self::CreativeMode),
                    "fake_player" => Ok(Self::FakePlayer),
                    "spawn" => Ok(Self::Spawn),
                    "dimension" => {
                        let dim = map
                            .get("dimension")
                            .and_then(JsonValue::as_str)
                            .ok_or_else(|| "dimension condition missing 'dimension'".to_owned())?;
                        Ok(Self::Dimension(dim.to_owned()))
                    }
                    "playtime" => {
                        let time = map
                            .get("time")
                            .and_then(JsonValue::as_i64)
                            .ok_or_else(|| "playtime condition missing integer 'time'".to_owned())?;
                        let unit = match map.get("time_unit").and_then(JsonValue::as_str) {
                            Some(u) => TimeUnit::parse(u)
                                .ok_or_else(|| format!("unknown playtime time_unit '{u}'"))?,
                            None => TimeUnit::Ticks,
                        };
                        Ok(Self::Playtime { time, unit })
                    }
                    "stat" => {
                        let stat = map
                            .get("stat")
                            .and_then(JsonValue::as_str)
                            .ok_or_else(|| "stat condition missing 'stat'".to_owned())?;
                        let value = map
                            .get("value")
                            .and_then(JsonValue::as_i64)
                            .ok_or_else(|| "stat condition missing integer 'value'".to_owned())?;
                        let check = match map.get("value_check").and_then(JsonValue::as_str) {
                            Some(c) => ValueCheck::parse(c)
                                .ok_or_else(|| format!("unknown stat value_check '{c}'"))?,
                            None => ValueCheck::Eq,
                        };
                        Ok(Self::Stat {
                            stat: stat.to_owned(),
                            value,
                            check,
                        })
                    }
                    "rank_added" => {
                        let r = map
                            .get("rank")
                            .and_then(JsonValue::as_str)
                            .ok_or_else(|| "rank_added condition missing 'rank'".to_owned())?;
                        Ok(Self::RankAdded(normalize_rank_name(r)))
                    }
                    "rank_applies" => {
                        let r = map
                            .get("rank")
                            .and_then(JsonValue::as_str)
                            .ok_or_else(|| "rank_applies condition missing 'rank'".to_owned())?;
                        Ok(Self::RankApplies(normalize_rank_name(r)))
                    }
                    "not" => {
                        let inner = map
                            .get("condition")
                            .ok_or_else(|| "not condition missing 'condition'".to_owned())?;
                        Ok(Self::Not(Box::new(Self::from_json(inner)?)))
                    }
                    "and" => {
                        let list = map
                            .get("conditions")
                            .and_then(JsonValue::as_array)
                            .ok_or_else(|| "and condition missing 'conditions' array".to_owned())?;
                        let mut out = Vec::with_capacity(list.len());
                        for item in list {
                            out.push(Self::from_json(item)?);
                        }
                        Ok(Self::And(out))
                    }
                    "or" => {
                        let list = map
                            .get("conditions")
                            .and_then(JsonValue::as_array)
                            .ok_or_else(|| "or condition missing 'conditions' array".to_owned())?;
                        let mut out = Vec::with_capacity(list.len());
                        for item in list {
                            out.push(Self::from_json(item)?);
                        }
                        Ok(Self::Or(out))
                    }
                    "xor" => {
                        let list = map
                            .get("conditions")
                            .and_then(JsonValue::as_array)
                            .ok_or_else(|| "xor condition missing 'conditions' array".to_owned())?;
                        if list.len() != 2 {
                            return Err(
                                "XOR requires precisely 2 child predicates".to_owned()
                            );
                        }
                        let a = Self::from_json(&list[0])?;
                        let b = Self::from_json(&list[1])?;
                        Ok(Self::Xor(Box::new(a), Box::new(b)))
                    }
                    other => Err(format!("unknown condition type '{other}'")),
                }
            }
            _ => Err("condition must be a string or JSON object".to_owned()),
        }
    }
}

/// Parse a condition argument from `/ftbranks condition <rank> <value>`.
/// Accepts either a simple condition keyword (`always_active`, `op`, `default`, `""`, ...)
/// or a JSON object string (`{"type":"playtime","time":10,"time_unit":"minutes"}`).
pub fn parse_condition(raw: &str) -> Result<Condition, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "\"\"" || trimmed.eq_ignore_ascii_case("default") {
        return Ok(Condition::Default);
    }
    if trimmed.starts_with('{') {
        let json = parse_json(trimmed)?;
        return Condition::from_json(&json);
    }
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        return Condition::from_json(&JsonValue::Str(trimmed[1..trimmed.len() - 1].to_owned()));
    }
    Condition::from_json(&JsonValue::Str(trimmed.to_owned()))
}

// ---------------------------------------------------------------------------
// Player snapshot for pure condition evaluation
// ---------------------------------------------------------------------------

/// Pure snapshot of a player's world state used to evaluate rank conditions.
#[derive(Clone, Debug, Default)]
pub struct PlayerSnapshot {
    pub uuid: u128,
    pub name: String,
    pub op_level: u8,
    pub is_creative: bool,
    pub is_fake: bool,
    pub dimension: String,
    pub pos: [f64; 3],
    pub spawn_pos: [i32; 3],
    pub spawn_protection_radius: i32,
    pub playtime_ticks: i64,
    pub stats: BTreeMap<String, i64>,
}

impl PlayerSnapshot {
    pub fn is_op(&self) -> bool {
        self.op_level >= 1
    }

    pub fn in_spawn_protection(&self) -> bool {
        if self.dimension != "minecraft:overworld" || self.spawn_protection_radius <= 0 {
            return false;
        }
        let dx = (self.pos[0].floor() as i32).saturating_sub(self.spawn_pos[0]).saturating_abs();
        let dz = (self.pos[2].floor() as i32).saturating_sub(self.spawn_pos[2]).saturating_abs();
        dx.max(dz) <= self.spawn_protection_radius
    }

    pub fn stat_value(&self, stat_id: &str) -> i64 {
        if let Some(v) = self.stats.get(stat_id) {
            return *v;
        }
        if !stat_id.contains(':') {
            let prefixed = format!("minecraft:{stat_id}");
            if let Some(v) = self.stats.get(&prefixed) {
                return *v;
            }
        }
        0
    }
}

// ---------------------------------------------------------------------------
// Ranks, PlayerData, RankStore
// ---------------------------------------------------------------------------

/// One rank definition.
#[derive(Clone, Debug, PartialEq)]
pub struct Rank {
    pub id: String,
    pub name: String,
    pub power: i32,
    pub condition: Condition,
    pub permissions: BTreeMap<String, PermValue>,
}

impl Rank {
    pub fn new(id: impl Into<String>, name: impl Into<String>, power: i32) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            power,
            condition: Condition::Default,
            permissions: BTreeMap::new(),
        }
    }

    pub fn with_condition(mut self, condition: Condition) -> Self {
        self.condition = condition;
        self
    }

    pub fn set_permission(&mut self, node: impl Into<String>, value: PermValue) {
        if value.is_empty() {
            self.permissions.remove(&node.into());
        } else {
            self.permissions.insert(node.into(), value);
        }
    }

    pub fn remove_permission(&mut self, node: &str) -> bool {
        self.permissions.remove(node).is_some()
    }

    pub fn get_permission(&self, node: &str) -> &PermValue {
        self.permissions.get(node).unwrap_or(&PermValue::Missing)
    }
}

/// Per-player rank assignments and direct permission overrides.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerData {
    pub uuid: u128,
    pub name: String,
    /// Map of rank ID -> unix epoch seconds when added (0 if unknown).
    pub added_ranks: BTreeMap<String, i64>,
    pub permissions: BTreeMap<String, PermValue>,
}

impl PlayerData {
    pub fn new(uuid: u128, name: impl Into<String>) -> Self {
        Self {
            uuid,
            name: name.into(),
            added_ranks: BTreeMap::new(),
            permissions: BTreeMap::new(),
        }
    }

    pub fn get_permission(&self, node: &str) -> &PermValue {
        self.permissions.get(node).unwrap_or(&PermValue::Missing)
    }
}

/// Complete FTB Ranks state with dirty tracking.
#[derive(Clone, Debug)]
pub struct RankStore {
    ranks: BTreeMap<String, Rank>,
    players: BTreeMap<u128, PlayerData>,
    ranks_dirty: bool,
    players_dirty: bool,
}

impl Default for RankStore {
    fn default() -> Self {
        let mut store = Self {
            ranks: BTreeMap::new(),
            players: BTreeMap::new(),
            ranks_dirty: false,
            players_dirty: false,
        };
        store.create_default_ranks();
        store
    }
}

impl RankStore {
    pub fn new_empty() -> Self {
        Self {
            ranks: BTreeMap::new(),
            players: BTreeMap::new(),
            ranks_dirty: false,
            players_dirty: false,
        }
    }

    /// Create FTB Ranks' exact built-in default ranks (`member`, `vip`, `admin`).
    pub fn create_default_ranks(&mut self) {
        self.ranks.clear();
        let member = Rank::new("member", "Member", 1).with_condition(Condition::AlwaysActive);
        let mut vip = Rank::new("vip", "VIP", 50).with_condition(Condition::Default);
        vip.set_permission(NODE_NAME_FORMAT, PermValue::Str("&bVIP {name}".to_owned()));
        let mut admin = Rank::new("admin", "Admin", 1000).with_condition(Condition::Op);
        admin.set_permission(NODE_NAME_FORMAT, PermValue::Str("&2{name}".to_owned()));

        self.ranks.insert(member.id.clone(), member);
        self.ranks.insert(vip.id.clone(), vip);
        self.ranks.insert(admin.id.clone(), admin);
        self.ranks_dirty = true;
    }

    pub fn is_ranks_dirty(&self) -> bool {
        self.ranks_dirty
    }

    pub fn is_players_dirty(&self) -> bool {
        self.players_dirty
    }

    pub fn clear_ranks_dirty(&mut self) {
        self.ranks_dirty = false;
    }

    pub fn clear_players_dirty(&mut self) {
        self.players_dirty = false;
    }

    pub fn get_rank(&self, id: &str) -> Option<&Rank> {
        let norm = normalize_rank_name(id);
        self.ranks.get(&norm)
    }

    pub fn get_rank_mut(&mut self, id: &str) -> Option<&mut Rank> {
        let norm = normalize_rank_name(id);
        self.ranks.get_mut(&norm)
    }

    /// Ranks sorted by descending `power`, tie-broken by ascending `id`.
    pub fn sorted_ranks(&self) -> Vec<&Rank> {
        let mut list: Vec<&Rank> = self.ranks.values().collect();
        list.sort_by(|a, b| b.power.cmp(&a.power).then_with(|| a.id.cmp(&b.id)));
        list
    }

    /// Whether a rank's condition asks for a player's statistics, which are a large file to read.
    pub fn reads_stats(&self) -> bool {
        self.ranks.values().any(|rank| rank.condition.reads_stats())
    }

    pub fn rank_count(&self) -> usize {
        self.ranks.len()
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Create a rank. Returns error if normalized ID is empty or already exists.
    pub fn create_rank(&mut self, name: &str, power: i32) -> Result<Rank, String> {
        let id = normalize_rank_name(name);
        if id.is_empty() {
            return Err("Rank name cannot be empty".to_owned());
        }
        if self.ranks.contains_key(&id) {
            return Err(format!("Rank '{id}' already exists!"));
        }
        let rank = Rank::new(id.clone(), name.to_owned(), power);
        self.ranks.insert(id, rank.clone());
        self.ranks_dirty = true;
        Ok(rank)
    }

    /// Delete a rank by ID (and remove it from all players' `added_ranks`).
    pub fn delete_rank(&mut self, id: &str) -> Result<Rank, String> {
        let norm = normalize_rank_name(id);
        let removed = self
            .ranks
            .remove(&norm)
            .ok_or_else(|| format!("Unknown rank '{id}'!"))?;
        self.ranks_dirty = true;
        for p in self.players.values_mut() {
            if p.added_ranks.remove(&norm).is_some() {
                self.players_dirty = true;
            }
        }
        Ok(removed)
    }

    /// Ensure a player record exists and keep their latest known username.
    pub fn ensure_player(&mut self, uuid: u128, name: &str) -> &mut PlayerData {
        let entry = self
            .players
            .entry(uuid)
            .or_insert_with(|| PlayerData::new(uuid, name.to_owned()));
        if !name.is_empty() && entry.name != name {
            entry.name = name.to_owned();
            self.players_dirty = true;
        }
        entry
    }

    pub fn get_player(&self, uuid: u128) -> Option<&PlayerData> {
        self.players.get(&uuid)
    }

    pub fn find_player_by_name(&self, name: &str) -> Option<&PlayerData> {
        self.players
            .values()
            .find(|p| p.name.eq_ignore_ascii_case(name))
    }

    /// Assign a rank to a player. Returns `Ok(true)` if newly added, `Ok(false)` if already added.
    pub fn add_player_to_rank(
        &mut self,
        uuid: u128,
        player_name: &str,
        rank_id: &str,
        timestamp_secs: i64,
    ) -> Result<bool, String> {
        let norm = normalize_rank_name(rank_id);
        if !self.ranks.contains_key(&norm) {
            return Err(format!("Unknown rank '{rank_id}'!"));
        }
        let p = self.ensure_player(uuid, player_name);
        let inserted = p.added_ranks.insert(norm, timestamp_secs).is_none();
        if inserted {
            self.players_dirty = true;
        }
        Ok(inserted)
    }

    /// Remove a rank from a player. Returns `Ok(true)` if removed, `Ok(false)` if not present.
    pub fn remove_player_from_rank(
        &mut self,
        uuid: u128,
        rank_id: &str,
    ) -> Result<bool, String> {
        let norm = normalize_rank_name(rank_id);
        if !self.ranks.contains_key(&norm) {
            return Err(format!("Unknown rank '{rank_id}'!"));
        }
        let Some(p) = self.players.get_mut(&uuid) else {
            return Ok(false);
        };
        let removed = p.added_ranks.remove(&norm).is_some();
        if removed {
            self.players_dirty = true;
        }
        Ok(removed)
    }

    pub fn set_rank_permission(
        &mut self,
        rank_id: &str,
        node: &str,
        value: PermValue,
    ) -> Result<(), String> {
        let (canonical, _) = strip_wildcard_suffix(node);
        if canonical.is_empty() {
            return Err("Permission node cannot be empty".to_owned());
        }
        if canonical == "condition" {
            return Err("use '/ftbranks condition' to set conditions".to_owned());
        }
        if is_reserved_rank_field(canonical) {
            return Err(format!(
                "'{canonical}' is a reserved rank field and cannot be set as a permission node"
            ));
        }
        let rank = self
            .get_rank_mut(rank_id)
            .ok_or_else(|| format!("Unknown rank '{rank_id}'!"))?;
        rank.set_permission(canonical.to_owned(), value);
        self.ranks_dirty = true;
        Ok(())
    }

    pub fn remove_rank_permission(&mut self, rank_id: &str, node: &str) -> Result<bool, String> {
        let (canonical, _) = strip_wildcard_suffix(node);
        let rank = self
            .get_rank_mut(rank_id)
            .ok_or_else(|| format!("Unknown rank '{rank_id}'!"))?;
        let removed = rank.remove_permission(canonical);
        if removed {
            self.ranks_dirty = true;
        }
        Ok(removed)
    }

    pub fn set_rank_condition(
        &mut self,
        rank_id: &str,
        condition: Condition,
    ) -> Result<(), String> {
        let rank = self
            .get_rank_mut(rank_id)
            .ok_or_else(|| format!("Unknown rank '{rank_id}'!"))?;
        rank.condition = condition;
        self.ranks_dirty = true;
        Ok(())
    }

    pub fn set_player_permission(
        &mut self,
        uuid: u128,
        player_name: &str,
        node: &str,
        value: PermValue,
    ) {
        let (canonical, _) = strip_wildcard_suffix(node);
        if canonical.is_empty() {
            return;
        }
        let p = self.ensure_player(uuid, player_name);
        if value.is_empty() {
            p.permissions.remove(canonical);
        } else {
            p.permissions.insert(canonical.to_owned(), value);
        }
        self.players_dirty = true;
    }

    pub fn remove_player_permission(&mut self, uuid: u128, node: &str) -> bool {
        let (canonical, _) = strip_wildcard_suffix(node);
        let Some(p) = self.players.get_mut(&uuid) else {
            return false;
        };
        let removed = p.permissions.remove(canonical).is_some();
        if removed {
            self.players_dirty = true;
        }
        removed
    }

    /// Ranks explicitly added to `uuid`, sorted by descending power.
    pub fn list_ranks_of(&self, uuid: u128) -> Vec<&Rank> {
        let Some(p) = self.players.get(&uuid) else {
            return Vec::new();
        };
        self.sorted_ranks()
            .into_iter()
            .filter(|r| p.added_ranks.contains_key(&r.id))
            .collect()
    }

    /// Players who have `rank_id` explicitly added (sorted by name, then UUID).
    pub fn list_players_with(&self, rank_id: &str) -> Result<Vec<&PlayerData>, String> {
        let norm = normalize_rank_name(rank_id);
        if !self.ranks.contains_key(&norm) {
            return Err(format!("Unknown rank '{rank_id}'!"));
        }
        let mut out: Vec<&PlayerData> = self
            .players
            .values()
            .filter(|p| p.added_ranks.contains_key(&norm))
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.uuid.cmp(&b.uuid)));
        Ok(out)
    }

    /// Evaluate whether `rank_id` is currently active for `player` (with cycle protection).
    pub fn is_rank_active(&self, rank_id: &str, player: &PlayerSnapshot) -> bool {
        let norm = normalize_rank_name(rank_id);
        let mut visited = BTreeSet::new();
        self.is_rank_active_inner(&norm, player, &mut visited)
    }

    fn is_rank_active_inner(
        &self,
        rank_id: &str,
        player: &PlayerSnapshot,
        visited: &mut BTreeSet<String>,
    ) -> bool {
        let Some(rank) = self.ranks.get(rank_id) else {
            return false;
        };
        if !visited.insert(rank.id.clone()) {
            return false;
        }
        let result = self.eval_condition(&rank.id, &rank.condition, player, visited);
        visited.remove(&rank.id);
        result
    }

    fn eval_condition(
        &self,
        owner_rank_id: &str,
        cond: &Condition,
        player: &PlayerSnapshot,
        visited: &mut BTreeSet<String>,
    ) -> bool {
        match cond {
            Condition::Default => self
                .players
                .get(&player.uuid)
                .is_some_and(|p| p.added_ranks.contains_key(owner_rank_id)),
            Condition::AlwaysActive => true,
            Condition::Op => player.is_op(),
            Condition::CreativeMode => player.is_creative,
            Condition::FakePlayer => player.is_fake,
            Condition::Spawn => player.in_spawn_protection(),
            Condition::Dimension(dim) => {
                if player.dimension == *dim {
                    true
                } else if !dim.contains(':') {
                    player.dimension == format!("minecraft:{dim}")
                } else {
                    false
                }
            }
            Condition::Playtime { time, unit } => {
                let target_ticks = time.saturating_mul(unit.ticks_multiplier());
                player.playtime_ticks >= target_ticks
            }
            Condition::Stat { stat, value, check } => {
                let actual = player.stat_value(stat);
                check.matches(actual, *value)
            }
            Condition::RankAdded(r) => self
                .players
                .get(&player.uuid)
                .is_some_and(|p| p.added_ranks.contains_key(r)),
            Condition::RankApplies(r) => self.is_rank_active_inner(r, player, visited),
            Condition::Not(inner) => !self.eval_condition(owner_rank_id, inner, player, visited),
            Condition::And(list) => list
                .iter()
                .all(|c| self.eval_condition(owner_rank_id, c, player, visited)),
            Condition::Or(list) => list
                .iter()
                .any(|c| self.eval_condition(owner_rank_id, c, player, visited)),
            Condition::Xor(a, b) => {
                let la = self.eval_condition(owner_rank_id, a, player, visited);
                let rb = self.eval_condition(owner_rank_id, b, player, visited);
                la ^ rb
            }
        }
    }

    /// Active ranks for `player`, sorted by descending power.
    pub fn active_ranks(&self, player: &PlayerSnapshot) -> Vec<&Rank> {
        self.sorted_ranks()
            .into_iter()
            .filter(|r| self.is_rank_active(&r.id, player))
            .collect()
    }

    /// Exact FTB Ranks permission resolution:
    /// 1. Check player-specific override for `node`
    /// 2. Check active ranks sorted by descending `power`
    /// 3. If still `Missing` and `node` contains `.`, recurse on parent before last `.`.
    pub fn get_permission_value(&self, player: &PlayerSnapshot, node: &str) -> PermValue {
        if node.is_empty() {
            return PermValue::Missing;
        }
        let active = self.active_ranks(player);
        let pdata = self.players.get(&player.uuid);
        Self::resolve_node_recursive(pdata, &active, node)
    }

    fn resolve_node_recursive(
        pdata: Option<&PlayerData>,
        active: &[&Rank],
        node: &str,
    ) -> PermValue {
        if node.is_empty() {
            return PermValue::Missing;
        }
        if let Some(p) = pdata {
            let v = p.get_permission(node);
            if !v.is_empty() {
                return v.clone();
            }
        }
        for rank in active {
            let v = rank.get_permission(node);
            if !v.is_empty() {
                return v.clone();
            }
        }
        match node.rfind('.') {
            Some(dot) => Self::resolve_node_recursive(pdata, active, &node[..dot]),
            None => PermValue::Missing,
        }
    }

    /// Resolve a player command line (without leading `/`) against `command.<root>[.<sub>...]`.
    /// Returns `Some(true)` if explicitly allowed, `Some(false)` if explicitly denied,
    /// or `None` if no rule applies (caller keeps vanilla permission check).
    pub fn check_command_line(&self, player: &PlayerSnapshot, line: &str) -> Option<bool> {
        let trimmed = line.trim().trim_start_matches('/');
        if trimmed.is_empty() {
            return None;
        }
        let mut node = String::from("command");
        for part in trimmed.split_whitespace() {
            // Stop building command node path at arguments (selectors, numbers, quotes, coords).
            if part.starts_with(['@', '"', '\'', '-', '~', '^', '{', '['])
                || part.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                break;
            }
            node.push('.');
            if part.contains('*') {
                node.push_str(&part.replace('*', "all"));
            } else {
                node.push_str(part);
            }
        }
        self.get_permission_value(player, &node).as_bool()
    }

    /// Check whether a root command name should be visible to `player` in their command tree.
    pub fn is_root_command_allowed(&self, player: &PlayerSnapshot, root: &str) -> bool {
        let sanitized = root.replace('*', "all");
        let node = format!("{NODE_COMMAND_PREFIX}{sanitized}");
        self.get_permission_value(player, &node)
            .as_bool()
            .unwrap_or(true)
    }

    /// Compute the effective chat text decoration for `player`.
    pub fn chat_style_for(&self, player: &PlayerSnapshot) -> ChatStyle {
        let color = self
            .get_permission_value(player, NODE_CHAT_COLOR)
            .as_str()
            .and_then(|s| parse_chat_color(&s));
        ChatStyle {
            color,
            bold: self.get_permission_value(player, NODE_CHAT_BOLD).as_bool(),
            italic: self.get_permission_value(player, NODE_CHAT_ITALIC).as_bool(),
            underlined: self
                .get_permission_value(player, NODE_CHAT_UNDERLINED)
                .as_bool(),
            strikethrough: self
                .get_permission_value(player, NODE_CHAT_STRIKETHROUGH)
                .as_bool(),
            obfuscated: self
                .get_permission_value(player, NODE_CHAT_OBFUSCATED)
                .as_bool(),
        }
    }

    /// Serialize ranks to canonical JSON.
    pub fn ranks_to_json(&self) -> String {
        let mut root = BTreeMap::new();
        for rank in self.sorted_ranks() {
            let mut obj = BTreeMap::new();
            obj.insert("name".to_owned(), JsonValue::Str(rank.name.clone()));
            obj.insert("power".to_owned(), JsonValue::Int(i64::from(rank.power)));
            if !rank.condition.is_default() {
                obj.insert("condition".to_owned(), rank.condition.to_json());
            }
            for (k, v) in &rank.permissions {
                obj.insert(k.clone(), v.to_json());
            }
            root.insert(rank.id.clone(), JsonValue::Object(obj));
        }
        format_json(&JsonValue::Object(root))
    }

    /// Load ranks from JSON, replacing current ranks.
    /// Legacy trailing `.*` wildcard suffixes are stripped and mark `ranks_dirty` for migration.
    pub fn load_ranks_json(&mut self, text: &str) -> Result<usize, String> {
        let root = parse_json(text)?;
        let obj = root
            .as_object()
            .ok_or_else(|| "ranks.json root must be an object".to_owned())?;
        let mut loaded = BTreeMap::new();
        let mut migrated = false;
        for (id, val) in obj {
            let rmap = val
                .as_object()
                .ok_or_else(|| format!("rank '{id}' must be an object"))?;
            let norm = normalize_rank_name(id);
            if norm != *id {
                migrated = true;
            }
            let name = rmap
                .get("name")
                .and_then(JsonValue::as_str)
                .unwrap_or(&norm)
                .to_owned();
            let power = rmap
                .get("power")
                .and_then(JsonValue::as_i64)
                .unwrap_or(1) as i32;
            let condition = match rmap.get("condition") {
                Some(c) => Condition::from_json(c)?,
                None => Condition::Default,
            };
            let mut rank = Rank::new(norm.clone(), name, power).with_condition(condition);
            for (k, v) in rmap {
                if is_reserved_rank_field(k) {
                    continue;
                }
                let (canonical, stripped) = strip_wildcard_suffix(k);
                if stripped {
                    migrated = true;
                }
                if canonical.is_empty() || is_reserved_rank_field(canonical) {
                    continue;
                }
                let pv = PermValue::from_json(v);
                if !pv.is_empty() {
                    rank.permissions.insert(canonical.to_owned(), pv);
                }
            }
            loaded.insert(norm, rank);
        }
        let count = loaded.len();
        self.ranks = loaded;
        self.ranks_dirty = migrated;
        Ok(count)
    }

    /// Serialize player assignments and direct permissions to canonical JSON.
    pub fn players_to_json(&self) -> String {
        let mut root = BTreeMap::new();
        for p in self.players.values() {
            let mut obj = BTreeMap::new();
            obj.insert("name".to_owned(), JsonValue::Str(p.name.clone()));
            let mut ranks_obj = BTreeMap::new();
            for (rid, ts) in &p.added_ranks {
                ranks_obj.insert(rid.clone(), JsonValue::Int(*ts));
            }
            obj.insert("ranks".to_owned(), JsonValue::Object(ranks_obj));
            if !p.permissions.is_empty() {
                let mut perms_obj = BTreeMap::new();
                for (k, v) in &p.permissions {
                    perms_obj.insert(k.clone(), v.to_json());
                }
                obj.insert("permissions".to_owned(), JsonValue::Object(perms_obj));
            }
            root.insert(format_uuid(p.uuid), JsonValue::Object(obj));
        }
        format_json(&JsonValue::Object(root))
    }

    /// Load player data from JSON, replacing current player data.
    /// Legacy trailing `.*` wildcard suffixes are stripped and mark `players_dirty` for migration.
    pub fn load_players_json(&mut self, text: &str) -> Result<usize, String> {
        let root = parse_json(text)?;
        let obj = root
            .as_object()
            .ok_or_else(|| "players.json root must be an object".to_owned())?;
        let mut loaded = BTreeMap::new();
        let mut migrated = false;
        for (uuid_str, val) in obj {
            let Some(uuid) = parse_uuid(uuid_str) else {
                continue;
            };
            let pmap = val
                .as_object()
                .ok_or_else(|| format!("player '{uuid_str}' must be an object"))?;
            let name = pmap
                .get("name")
                .and_then(JsonValue::as_str)
                .unwrap_or("")
                .to_owned();
            let mut data = PlayerData::new(uuid, name);
            if let Some(ranks_map) = pmap.get("ranks").and_then(JsonValue::as_object) {
                for (rid, ts_val) in ranks_map {
                    let ts = ts_val.as_i64().unwrap_or(0);
                    let norm = normalize_rank_name(rid);
                    if norm != *rid {
                        migrated = true;
                    }
                    data.added_ranks.insert(norm, ts);
                }
            }
            if let Some(perms_map) = pmap.get("permissions").and_then(JsonValue::as_object) {
                for (k, v) in perms_map {
                    let (canonical, stripped) = strip_wildcard_suffix(k);
                    if stripped {
                        migrated = true;
                    }
                    if canonical.is_empty() {
                        continue;
                    }
                    let pv = PermValue::from_json(v);
                    if !pv.is_empty() {
                        data.permissions.insert(canonical.to_owned(), pv);
                    }
                }
            }
            loaded.insert(uuid, data);
        }
        let count = loaded.len();
        self.players = loaded;
        self.players_dirty = migrated;
        Ok(count)
    }
}

/// Generate FTB Ranks' `README.txt` listing all available command nodes.
pub fn generate_readme(command_names: &[String]) -> String {
    let mut lines = vec![
        "=== FTB Ranks ===".to_owned(),
        String::new(),
        "Wiki: https://docs.feed-the-beast.com/mod-docs/mods/suite/Ranks/".to_owned(),
        "Regenerate this reference with /ftbranks refresh_readme".to_owned(),
        String::new(),
        "=== Registered Command Permission Nodes ===".to_owned(),
    ];
    let mut sorted: Vec<String> = command_names
        .iter()
        .map(|s| s.replace('*', "all"))
        .collect();
    sorted.sort_unstable();
    sorted.dedup();
    for cmd in sorted {
        lines.push(format!("{NODE_COMMAND_PREFIX}{cmd}"));
    }
    lines.push(String::new());
    lines.push("= Built-in FTB Ranks permission nodes =".to_owned());
    lines.push(NODE_NAME_FORMAT.to_owned());
    lines.push(NODE_CHAT_COLOR.to_owned());
    lines.push(NODE_CHAT_BOLD.to_owned());
    lines.push(NODE_CHAT_ITALIC.to_owned());
    lines.push(NODE_CHAT_UNDERLINED.to_owned());
    lines.push(NODE_CHAT_STRIKETHROUGH.to_owned());
    lines.push(NODE_CHAT_OBFUSCATED.to_owned());
    lines.push(String::new());
    lines.join("\n")
}

// ---------------------------------------------------------------------------
// Text formatting & chat styling
// ---------------------------------------------------------------------------

/// Chat styling extracted from `ftbranks.chat_text.*` permission nodes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChatStyle {
    pub color: Option<String>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underlined: Option<bool>,
    pub strikethrough: Option<bool>,
    pub obfuscated: Option<bool>,
}

impl ChatStyle {
    pub fn is_empty(&self) -> bool {
        self.color.is_none()
            && self.bold.is_none()
            && self.italic.is_none()
            && self.underlined.is_none()
            && self.strikethrough.is_none()
            && self.obfuscated.is_none()
    }
}

/// One styled span of formatted text (zero Horizon dependency).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StyledSpan {
    pub text: String,
    pub style: ChatStyle,
}

/// Map legacy color codes (`0`-`9`, `a`-`f`) and color names to canonical Minecraft color names.
pub fn legacy_color_name(code: char) -> Option<&'static str> {
    match code.to_ascii_lowercase() {
        '0' => Some("black"),
        '1' => Some("dark_blue"),
        '2' => Some("dark_green"),
        '3' => Some("dark_aqua"),
        '4' => Some("dark_red"),
        '5' => Some("dark_purple"),
        '6' => Some("gold"),
        '7' => Some("gray"),
        '8' => Some("dark_gray"),
        '9' => Some("blue"),
        'a' => Some("green"),
        'b' => Some("aqua"),
        'c' => Some("red"),
        'd' => Some("light_purple"),
        'e' => Some("yellow"),
        'f' => Some("white"),
        _ => None,
    }
}

/// Validate/normalize a chat color name or `#RRGGBB` hex string.
pub fn parse_chat_color(raw: &str) -> Option<String> {
    let s = raw.trim().to_ascii_lowercase();
    if s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(s);
    }
    match s.as_str() {
        "black" | "dark_blue" | "dark_green" | "dark_aqua" | "dark_red" | "dark_purple"
        | "gold" | "gray" | "dark_gray" | "blue" | "green" | "aqua" | "red" | "light_purple"
        | "yellow" | "white" => Some(s),
        _ => None,
    }
}

/// Parse an `ftbranks.name_format` template with `&`/`§` codes, `&#RRGGBB` hex, and `{name}`.
pub fn parse_formatted_name(template: &str, player_name: &str) -> Result<Vec<StyledSpan>, String> {
    let mut spans: Vec<StyledSpan> = Vec::new();
    let mut buf = String::new();
    let mut style = ChatStyle::default();
    let chars: Vec<char> = template.chars().collect();
    let mut i = 0;

    let flush = |buf: &mut String, style: &ChatStyle, spans: &mut Vec<StyledSpan>| {
        if !buf.is_empty() {
            spans.push(StyledSpan {
                text: std::mem::take(buf),
                style: style.clone(),
            });
        }
    };

    while i < chars.len() {
        let ch = chars[i];
        if ch == '\\' && i + 1 < chars.len() {
            let next = chars[i + 1];
            if matches!(next, '&' | '§' | '{' | '}' | '\\') {
                buf.push(next);
                i += 2;
                continue;
            }
        }
        if ch == '&' || ch == '§' {
            if i + 1 >= chars.len() {
                return Err("Invalid formatting! Can't end string with & or §!".to_owned());
            }
            let next = chars[i + 1];
            if next == '#' && i + 7 < chars.len() {
                let hex: String = chars[i + 2..i + 8].iter().collect();
                if hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                    flush(&mut buf, &style, &mut spans);
                    // TextColor.withColor preserves existing decorations (bold, italic, etc.).
                    style.color = Some(format!("#{}", hex.to_ascii_lowercase()));
                    i += 8;
                    continue;
                }
            }
            if let Some(color) = legacy_color_name(next) {
                flush(&mut buf, &style, &mut spans);
                style = ChatStyle {
                    color: Some(color.to_owned()),
                    ..ChatStyle::default()
                };
                i += 2;
                continue;
            }
            match next.to_ascii_lowercase() {
                'k' => {
                    flush(&mut buf, &style, &mut spans);
                    style.obfuscated = Some(true);
                    i += 2;
                }
                'l' => {
                    flush(&mut buf, &style, &mut spans);
                    style.bold = Some(true);
                    i += 2;
                }
                'm' => {
                    flush(&mut buf, &style, &mut spans);
                    style.strikethrough = Some(true);
                    i += 2;
                }
                'n' => {
                    flush(&mut buf, &style, &mut spans);
                    style.underlined = Some(true);
                    i += 2;
                }
                'o' => {
                    flush(&mut buf, &style, &mut spans);
                    style.italic = Some(true);
                    i += 2;
                }
                'r' => {
                    flush(&mut buf, &style, &mut spans);
                    style = ChatStyle::default();
                    i += 2;
                }
                _ => {
                    buf.push(ch);
                    i += 1;
                }
            }
        } else if ch == '{' {
            if i + 1 >= chars.len() {
                return Err("Invalid formatting! Can't end string with {".to_owned());
            }
            let mut end = i + 1;
            while end < chars.len() && chars[end] != '}' {
                if chars[end] == '{' {
                    return Err("Invalid formatting! Can't nest multiple substitutes!".to_owned());
                }
                end += 1;
            }
            if end >= chars.len() {
                return Err("Invalid formatting! Unclosed {".to_owned());
            }
            let key: String = chars[i + 1..end].iter().collect();
            if key == "name" {
                buf.push_str(player_name);
            } else {
                buf.push('{');
                buf.push_str(&key);
                buf.push('}');
            }
            i = end + 1;
        } else {
            buf.push(ch);
            i += 1;
        }
    }
    flush(&mut buf, &style, &mut spans);
    Ok(spans)
}

/// Flatten styled spans to plain text (useful for logging and tests).
pub fn spans_plain_text(spans: &[StyledSpan]) -> String {
    let mut out = String::new();
    for s in spans {
        out.push_str(&s.text);
    }
    out
}

// ---------------------------------------------------------------------------
// Minimal zero-dependency deterministic JSON codec
// ---------------------------------------------------------------------------

/// Minimal JSON value tree for deterministic persistence and condition parsing.
#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(i) => Some(*i),
            Self::Float(f) => f.is_finite().then_some(*f as i64),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(a) => Some(a.as_slice()),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            Self::Object(o) => Some(o),
            _ => None,
        }
    }
}

pub fn format_json(value: &JsonValue) -> String {
    let mut out = String::new();
    write_json(value, 0, &mut out);
    out.push('\n');
    out
}

fn write_json(value: &JsonValue, indent: usize, out: &mut String) {
    match value {
        JsonValue::Null => out.push_str("null"),
        JsonValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonValue::Int(i) => out.push_str(&i.to_string()),
        JsonValue::Float(f) => out.push_str(&format_float(*f)),
        JsonValue::Str(s) => write_json_string(s, out),
        JsonValue::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
                return;
            }
            out.push_str("[\n");
            for (idx, item) in items.iter().enumerate() {
                push_indent(indent + 2, out);
                write_json(item, indent + 2, out);
                if idx + 1 < items.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            push_indent(indent, out);
            out.push(']');
        }
        JsonValue::Object(map) => {
            if map.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push_str("{\n");
            for (idx, (k, v)) in map.iter().enumerate() {
                push_indent(indent + 2, out);
                write_json_string(k, out);
                out.push_str(": ");
                write_json(v, indent + 2, out);
                if idx + 1 < map.len() {
                    out.push(',');
                }
                out.push('\n');
            }
            push_indent(indent, out);
            out.push('}');
        }
    }
}

fn push_indent(n: usize, out: &mut String) {
    for _ in 0..n {
        out.push(' ');
    }
}

fn write_json_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

pub fn parse_json(input: &str) -> Result<JsonValue, String> {
    let mut p = JsonParser {
        bytes: input.as_bytes(),
        pos: 0,
    };
    p.skip_ws();
    let v = p.parse_value(0)?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(format!("trailing JSON input at byte {}", p.pos));
    }
    Ok(v)
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, String> {
        if depth > 64 {
            return Err("JSON nesting too deep".to_owned());
        }
        self.skip_ws();
        match self.peek() {
            Some(b'"') => self.parse_string().map(JsonValue::Str),
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b't') => self.expect_lit(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.expect_lit(b"false", JsonValue::Bool(false)),
            Some(b'n') => self.expect_lit(b"null", JsonValue::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(c) => Err(format!("unexpected byte '{}' at {}", c as char, self.pos)),
            None => Err("unexpected end of JSON".to_owned()),
        }
    }

    fn expect_lit(&mut self, lit: &[u8], val: JsonValue) -> Result<JsonValue, String> {
        if self.bytes[self.pos..].starts_with(lit) {
            self.pos += lit.len();
            Ok(val)
        } else {
            Err(format!("invalid literal at byte {}", self.pos))
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.pos += 1; // opening quote
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self
                    .bytes
                    .get(self.pos)
                    .ok_or_else(|| "unterminated escape".to_owned())?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'u' => {
                        let end = self.pos + 4;
                        let hex = std::str::from_utf8(
                            self.bytes
                                .get(self.pos..end)
                                .ok_or_else(|| "short unicode escape".to_owned())?,
                        )
                        .map_err(|_| "invalid unicode escape".to_owned())?;
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| "invalid unicode hex".to_owned())?;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                        self.pos = end;
                    }
                    _ => return Err(format!("unknown escape '\\{}'", esc as char)),
                }
            } else {
                // The run up to the next quote or escape, both ASCII, at once: checking the
                // whole rest for each character makes a large file quadratic.
                let rest = &self.bytes[self.pos..];
                let len = rest
                    .iter()
                    .position(|b| matches!(b, b'"' | b'\\'))
                    .unwrap_or(rest.len());
                out.push_str(
                    std::str::from_utf8(&rest[..len])
                        .map_err(|_| "invalid UTF-8 in JSON string".to_owned())?,
                );
                self.pos += len;
            }
        }
        Err("unterminated JSON string".to_owned())
    }

    fn parse_number(&mut self) -> Result<JsonValue, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        let mut is_float = false;
        while let Some(b) = self.peek() {
            match b {
                b'0'..=b'9' => self.pos += 1,
                b'.' | b'e' | b'E' | b'+' | b'-' if self.pos > start => {
                    is_float = true;
                    self.pos += 1;
                }
                _ => break,
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| "invalid number".to_owned())?;
        if is_float {
            s.parse::<f64>()
                .ok()
                .filter(|f| f.is_finite())
                .map(JsonValue::Float)
                .ok_or_else(|| format!("invalid float '{s}'"))
        } else {
            s.parse::<i64>()
                .map(JsonValue::Int)
                .map_err(|_| format!("invalid integer '{s}'"))
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, String> {
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value(depth)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => return Err(format!("expected ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, String> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(map));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(format!("expected object key string at byte {}", self.pos));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("expected ':' at byte {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value(depth)?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonValue::Object(map));
                }
                _ => return Err(format!("expected ',' or '}}' at byte {}", self.pos)),
            }
        }
    }
}

impl fmt::Display for PermValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_display_string())
    }
}
