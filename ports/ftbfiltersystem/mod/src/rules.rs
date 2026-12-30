//! Pure domain rules for FTB Filter System (`ftbfiltersystem`).
//!
//! Clean-room Rust implementation matching FTB Filter System 21.1.4 filter
//! grammar, AST evaluation, numeric comparisons, SNBT component matching,
//! tree dumping, and LRU parse cache. Zero Horizon types; unit-tested in
//! `tests/logic/`.

use std::collections::BTreeMap;
use std::fmt;

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "ftbfiltersystem";

/// Item identifier for the Smart Filter item.
pub const SMART_FILTER_ID: &str = "ftbfiltersystem:smart_filter";

/// Key used inside `minecraft:custom_data` to persist the filter string.
/// (Horizon 0342a42 has no custom `DataComponentType` registration API.)
pub const FILTER_DATA_KEY: &str = "ftbfiltersystem:filter";

/// Maximum number of entries cached in [`FilterCache`] (matches upstream `MAX_SIZE = 1000`).
pub const FILTER_CACHE_MAX_SIZE: usize = 1000;

/// Command usages registered with Horizon's server command dispatcher.
/// Longer literal subcommands precede shorter prefixes so literal dispatch
/// never shadows `get_filter pretty` or `dump_components all`.
pub const COMMAND_USAGES: &[(&str, u8)] = &[
    ("ftbfiltersystem parse <expr:text>", 0),
    ("ftbfiltersystem get_filter pretty", 0),
    ("ftbfiltersystem get_filter", 0),
    ("ftbfiltersystem set_filter <expr:text>", 0),
    ("ftbfiltersystem try_match", 0),
    ("ftbfiltersystem dump_components all", 2),
    ("ftbfiltersystem dump_components", 2),
    ("ftbfiltersystem cache clear", 2),
];

/// Validate a Horizon / Minecraft identifier character set.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':'))
}

/// Validate a resource location (`path` or `namespace:path`) matching vanilla rules.
pub fn is_valid_resource_location(raw: &str) -> bool {
    if raw.is_empty() {
        return false;
    }
    let (ns, path) = match raw.split_once(':') {
        Some((ns, path)) => {
            if path.contains(':') {
                return false;
            }
            (ns, path)
        }
        None => ("minecraft", raw),
    };
    let valid_ns = !ns.is_empty()
        && ns
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.'));
    let valid_path = !path.is_empty()
        && path
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b'/'));
    valid_ns && valid_path
}

/// Normalize a resource location, defaulting omitted namespace to `minecraft`.
pub fn normalize_minecraft_id(raw: &str) -> Option<String> {
    if !is_valid_resource_location(raw) {
        return None;
    }
    match raw.split_once(':') {
        Some((ns, path)) => Some(format!("{ns}:{path}")),
        None => Some(format!("minecraft:{raw}")),
    }
}

/// Normalize a filter id, defaulting omitted namespace to `ftbfiltersystem`
/// (matches `FTBFilterSystemAPI.modDefaultedRL`).
pub fn mod_defaulted_id(raw: &str) -> Option<String> {
    if !is_valid_resource_location(raw) {
        return None;
    }
    match raw.split_once(':') {
        Some((ns, path)) => Some(format!("{ns}:{path}")),
        None => Some(format!("{MOD_ID}:{raw}")),
    }
}

/// Strip the `ftbfiltersystem:` prefix when serializing built-in filters
/// (matches `FTBFilterSystemAPI.modDefaultedString`).
pub fn mod_defaulted_string(id: &str) -> &str {
    id.strip_prefix("ftbfiltersystem:").unwrap_or(id)
}

/// Return the namespace portion of a normalized `ns:path` id.
pub fn id_namespace(id: &str) -> &str {
    id.split_once(':').map(|(ns, _)| ns).unwrap_or("minecraft")
}

/// Error returned when parsing or validating a filter expression fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterError {
    pub message: String,
}

impl FilterError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for FilterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for FilterError {}

/// Numeric comparison operator matching upstream `NumericComparison.ComparisonOp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComparisonOp {
    Eq,
    Ne,
    Gt,
    Lt,
    Le,
    Ge,
}

impl ComparisonOp {
    /// Parse an operator symbol (`=`, `!=`, `>`, `<`, `<=`, `>=`).
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "=" => Some(Self::Eq),
            "!=" => Some(Self::Ne),
            ">" => Some(Self::Gt),
            "<" => Some(Self::Lt),
            "<=" => Some(Self::Le),
            ">=" => Some(Self::Ge),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::Ne => "!=",
            Self::Gt => ">",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Ge => ">=",
        }
    }

    pub fn test(self, lhs: i32, rhs: i32) -> bool {
        match self {
            Self::Eq => lhs == rhs,
            Self::Ne => lhs != rhs,
            Self::Gt => lhs > rhs,
            Self::Lt => lhs < rhs,
            Self::Le => lhs <= rhs,
            Self::Ge => lhs >= rhs,
        }
    }
}

impl fmt::Display for ComparisonOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Numeric comparison predicate matching upstream `NumericComparison`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NumericComparison {
    pub op: ComparisonOp,
    pub value: i32,
    pub percentage: bool,
}

impl NumericComparison {
    pub const fn new(op: ComparisonOp, value: i32, percentage: bool) -> Self {
        Self {
            op,
            value,
            percentage,
        }
    }

    /// Parse a comparison like `>=32`, `=1`, or `>50%`.
    pub fn parse(raw: &str, allow_percentage: bool) -> Result<Self, FilterError> {
        let mut s = raw;
        let percentage = if let Some(stripped) = s.strip_suffix('%') {
            if !allow_percentage {
                return Err(FilterError::new(format!(
                    "Percentage values are not allowed here: '{raw}'"
                )));
            }
            s = stripped;
            true
        } else {
            false
        };

        let Some(first_digit) = s.char_indices().find(|(_, c)| c.is_ascii_digit()).map(|(i, _)| i)
        else {
            return Err(FilterError::new(format!("No numeric value in comparison: '{raw}'")));
        };

        let op_str = &s[..first_digit];
        let num_str = &s[first_digit..];
        let value = num_str
            .parse::<i32>()
            .map_err(|_| FilterError::new(format!("Invalid integer value: '{num_str}'")))?;
        let op = ComparisonOp::parse(op_str)
            .ok_or_else(|| FilterError::new(format!("Invalid comparison operator: '{op_str}'")))?;

        Ok(Self {
            op,
            value,
            percentage,
        })
    }

    pub fn test(&self, lhs: i32) -> bool {
        self.op.test(lhs, self.value)
    }
}

impl fmt::Display for NumericComparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.percentage {
            write!(f, "{}{}%", self.op, self.value)
        } else {
            write!(f, "{}{}", self.op, self.value)
        }
    }
}

/// Pure-Rust representation of SNBT/NBT values for `component(...)` filters.
#[derive(Clone, Debug, PartialEq)]
pub enum SnbtValue {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    String(String),
    List(Vec<SnbtValue>),
    ByteArray(Vec<i8>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
    Compound(BTreeMap<String, SnbtValue>),
}

impl SnbtValue {
    /// Extract an integer value regardless of exact NBT integer width.
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Byte(v) => Some(*v as i64),
            Self::Short(v) => Some(*v as i64),
            Self::Int(v) => Some(*v as i64),
            Self::Long(v) => Some(*v),
            _ => None,
        }
    }

    /// Extract a string value.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    /// Semantic equality matching NBT component comparison (handles `-0.0` == `0.0`, NaN safely).
    pub fn nbt_eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Byte(a), Self::Byte(b)) => a == b,
            (Self::Short(a), Self::Short(b)) => a == b,
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Long(a), Self::Long(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a.to_bits() == b.to_bits() || (*a == *b),
            (Self::Double(a), Self::Double(b)) => a.to_bits() == b.to_bits() || (*a == *b),
            (Self::String(a), Self::String(b)) => a == b,
            (Self::ByteArray(a), Self::ByteArray(b)) => a == b,
            (Self::IntArray(a), Self::IntArray(b)) => a == b,
            (Self::LongArray(a), Self::LongArray(b)) => a == b,
            (Self::List(a), Self::List(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.nbt_eq(y))
            }
            (Self::Compound(a), Self::Compound(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .all(|(k, v)| b.get(k).is_some_and(|ov| v.nbt_eq(ov)))
            }
            _ => false,
        }
    }
}

fn needs_snbt_quotes(s: &str) -> bool {
    s.is_empty()
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'+'))
}

fn write_snbt_string(f: &mut fmt::Formatter<'_>, s: &str) -> fmt::Result {
    f.write_str("\"")?;
    for ch in s.chars() {
        match ch {
            '\\' => f.write_str("\\\\")?,
            '"' => f.write_str("\\\"")?,
            _ => write!(f, "{ch}")?,
        }
    }
    f.write_str("\"")
}

impl fmt::Display for SnbtValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Byte(v) => write!(f, "{v}b"),
            Self::Short(v) => write!(f, "{v}s"),
            Self::Int(v) => write!(f, "{v}"),
            Self::Long(v) => write!(f, "{v}L"),
            Self::Float(v) => write!(f, "{v}f"),
            Self::Double(v) => write!(f, "{v}d"),
            Self::String(s) => write_snbt_string(f, s),
            Self::ByteArray(vals) => {
                f.write_str("[B;")?;
                for (i, v) in vals.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{v}B")?;
                }
                f.write_str("]")
            }
            Self::IntArray(vals) => {
                f.write_str("[I;")?;
                for (i, v) in vals.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{v}")?;
                }
                f.write_str("]")
            }
            Self::LongArray(vals) => {
                f.write_str("[L;")?;
                for (i, v) in vals.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{v}L")?;
                }
                f.write_str("]")
            }
            Self::List(items) => {
                f.write_str("[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        f.write_str(",")?;
                    }
                    write!(f, "{item}")?;
                }
                f.write_str("]")
            }
            Self::Compound(map) => format_snbt_compound(map, f),
        }
    }
}

/// Format an SNBT compound map canonically with sorted keys.
pub fn format_snbt_compound(map: &BTreeMap<String, SnbtValue>, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("{")?;
    for (i, (k, v)) in map.iter().enumerate() {
        if i > 0 {
            f.write_str(",")?;
        }
        if needs_snbt_quotes(k) {
            write_snbt_string(f, k)?;
        } else {
            f.write_str(k)?;
        }
        f.write_str(":")?;
        write!(f, "{v}")?;
    }
    f.write_str("}")
}

/// Format an SNBT compound map into a `String`.
pub fn snbt_compound_to_string(map: &BTreeMap<String, SnbtValue>) -> String {
    struct Wrapper<'a>(&'a BTreeMap<String, SnbtValue>);
    impl fmt::Display for Wrapper<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            format_snbt_compound(self.0, f)
        }
    }
    Wrapper(map).to_string()
}

/// Parse an SNBT compound map. If `raw` is not wrapped in `{...}`, wraps it first
/// (matching upstream `ComponentFilter.parseNBT`).
pub fn parse_snbt_compound(raw: &str) -> Result<BTreeMap<String, SnbtValue>, FilterError> {
    let trimmed = raw.trim();
    let owned;
    let src = if !trimmed.starts_with('{') && !trimmed.ends_with('}') {
        owned = format!("{{{trimmed}}}");
        owned.as_str()
    } else {
        trimmed
    };
    let mut parser = SnbtParser::new(src);
    let map = parser.parse_compound()?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(FilterError::new(format!(
            "Trailing characters in SNBT at byte {}: '{}'",
            parser.pos,
            &parser.src[parser.pos..]
        )));
    }
    Ok(map)
}

struct SnbtParser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> SnbtParser<'a> {
    fn new(src: &'a str) -> Self {
        Self { src, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.src.len()
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn skip_ws(&mut self) {
        while let Some(c) = self.peek() {
            if c.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect(&mut self, expected: char) -> Result<(), FilterError> {
        self.skip_ws();
        match self.bump() {
            Some(c) if c == expected => Ok(()),
            Some(c) => Err(FilterError::new(format!(
                "Expected '{expected}' at byte {}, found '{c}'",
                self.pos - c.len_utf8()
            ))),
            None => Err(FilterError::new(format!(
                "Expected '{expected}', found end of SNBT"
            ))),
        }
    }

    fn parse_compound(&mut self) -> Result<BTreeMap<String, SnbtValue>, FilterError> {
        self.expect('{')?;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some('}') {
            self.bump();
            return Ok(map);
        }
        loop {
            self.skip_ws();
            let key = self.parse_key()?;
            self.expect(':')?;
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.bump();
                    self.skip_ws();
                    if self.peek() == Some('}') {
                        self.bump();
                        break;
                    }
                }
                Some('}') => {
                    self.bump();
                    break;
                }
                other => {
                    return Err(FilterError::new(format!(
                        "Expected ',' or '}}' in SNBT compound at byte {}, found {:?}",
                        self.pos, other
                    )));
                }
            }
        }
        Ok(map)
    }

    fn parse_key(&mut self) -> Result<String, FilterError> {
        self.skip_ws();
        match self.peek() {
            Some('"') | Some('\'') => self.parse_quoted_string(),
            Some(_) => {
                let start = self.pos;
                while let Some(c) = self.peek() {
                    if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '+') {
                        self.bump();
                    } else {
                        break;
                    }
                }
                if self.pos == start {
                    return Err(FilterError::new(format!(
                        "Empty SNBT key at byte {}",
                        self.pos
                    )));
                }
                Ok(self.src[start..self.pos].to_owned())
            }
            None => Err(FilterError::new("Unexpected end of SNBT while reading key")),
        }
    }

    fn parse_quoted_string(&mut self) -> Result<String, FilterError> {
        let quote = self
            .bump()
            .ok_or_else(|| FilterError::new("Expected quote"))?;
        let mut out = String::new();
        while let Some(c) = self.bump() {
            if c == '\\' {
                let esc = self
                    .bump()
                    .ok_or_else(|| FilterError::new("Unterminated escape in SNBT string"))?;
                match esc {
                    '\\' | '\'' | '"' => out.push(esc),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    other => out.push(other),
                }
            } else if c == quote {
                return Ok(out);
            } else {
                out.push(c);
            }
        }
        Err(FilterError::new("Unterminated quoted string in SNBT"))
    }

    fn parse_value(&mut self) -> Result<SnbtValue, FilterError> {
        self.skip_ws();
        match self.peek() {
            Some('{') => Ok(SnbtValue::Compound(self.parse_compound()?)),
            Some('[') => self.parse_list_or_array(),
            Some('"') | Some('\'') => Ok(SnbtValue::String(self.parse_quoted_string()?)),
            Some(_) => self.parse_scalar(),
            None => Err(FilterError::new("Unexpected end of SNBT value")),
        }
    }

    fn parse_list_or_array(&mut self) -> Result<SnbtValue, FilterError> {
        self.expect('[')?;
        self.skip_ws();
        if self.peek() == Some(']') {
            self.bump();
            return Ok(SnbtValue::List(Vec::new()));
        }

        // Check for typed array prefix: B; I; L;
        let rest = &self.src[self.pos..];
        if rest.len() >= 2 && rest.as_bytes()[1] == b';' {
            let prefix = rest.as_bytes()[0];
            if matches!(prefix, b'B' | b'I' | b'L') {
                self.pos += 2;
                let mut items = Vec::new();
                self.skip_ws();
                if self.peek() == Some(']') {
                    self.bump();
                } else {
                    loop {
                        items.push(self.parse_value()?);
                        self.skip_ws();
                        match self.peek() {
                            Some(',') => {
                                self.bump();
                                self.skip_ws();
                                if self.peek() == Some(']') {
                                    self.bump();
                                    break;
                                }
                            }
                            Some(']') => {
                                self.bump();
                                break;
                            }
                            other => {
                                return Err(FilterError::new(format!(
                                    "Expected ',' or ']' in SNBT array, found {:?}",
                                    other
                                )));
                            }
                        }
                    }
                }
                return match prefix {
                    b'B' => {
                        let mut out = Vec::with_capacity(items.len());
                        for v in items {
                            match v {
                                SnbtValue::Byte(b) => out.push(b),
                                other => {
                                    return Err(FilterError::new(format!(
                                        "Expected byte in [B;...] array, got {other}"
                                    )));
                                }
                            }
                        }
                        Ok(SnbtValue::ByteArray(out))
                    }
                    b'I' => {
                        let mut out = Vec::with_capacity(items.len());
                        for v in items {
                            match v {
                                SnbtValue::Int(i) => out.push(i),
                                other => {
                                    return Err(FilterError::new(format!(
                                        "Expected int in [I;...] array, got {other}"
                                    )));
                                }
                            }
                        }
                        Ok(SnbtValue::IntArray(out))
                    }
                    b'L' => {
                        let mut out = Vec::with_capacity(items.len());
                        for v in items {
                            match v {
                                SnbtValue::Long(l) => out.push(l),
                                other => {
                                    return Err(FilterError::new(format!(
                                        "Expected long in [L;...] array, got {other}"
                                    )));
                                }
                            }
                        }
                        Ok(SnbtValue::LongArray(out))
                    }
                    _ => unreachable!(),
                };
            }
        }

        let mut items = Vec::new();
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.bump();
                    self.skip_ws();
                    if self.peek() == Some(']') {
                        self.bump();
                        break;
                    }
                }
                Some(']') => {
                    self.bump();
                    break;
                }
                other => {
                    return Err(FilterError::new(format!(
                        "Expected ',' or ']' in SNBT list at byte {}, found {:?}",
                        self.pos, other
                    )));
                }
            }
        }
        Ok(SnbtValue::List(items))
    }

    fn parse_scalar(&mut self) -> Result<SnbtValue, FilterError> {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '+' | ':') {
                self.bump();
            } else {
                break;
            }
        }
        let token = &self.src[start..self.pos];
        if token.is_empty() {
            return Err(FilterError::new(format!(
                "Invalid SNBT token at byte {}",
                self.pos
            )));
        }
        if token.eq_ignore_ascii_case("true") {
            return Ok(SnbtValue::Byte(1));
        }
        if token.eq_ignore_ascii_case("false") {
            return Ok(SnbtValue::Byte(0));
        }
        if let Some(last) = token.as_bytes().last().copied() {
            let body = &token[..token.len() - 1];
            match last {
                b'b' | b'B' => {
                    if let Ok(v) = body.parse::<i8>() {
                        return Ok(SnbtValue::Byte(v));
                    }
                }
                b's' | b'S' => {
                    if let Ok(v) = body.parse::<i16>() {
                        return Ok(SnbtValue::Short(v));
                    }
                }
                b'l' | b'L' => {
                    if let Ok(v) = body.parse::<i64>() {
                        return Ok(SnbtValue::Long(v));
                    }
                }
                b'f' | b'F' => {
                    if let Ok(v) = body.parse::<f32>() {
                        return Ok(SnbtValue::Float(v));
                    }
                }
                b'd' | b'D' => {
                    if let Ok(v) = body.parse::<f64>() {
                        return Ok(SnbtValue::Double(v));
                    }
                }
                _ => {}
            }
        }
        if let Ok(v) = token.parse::<i32>() {
            return Ok(SnbtValue::Int(v));
        }
        if token.contains('.') || token.contains('e') || token.contains('E') {
            if let Ok(v) = token.parse::<f64>() {
                return Ok(SnbtValue::Double(v));
            }
        }
        Ok(SnbtValue::String(token.to_owned()))
    }
}

/// Abstract item view used to evaluate filters purely in Rust without Horizon types.
pub trait ItemSnapshot {
    /// Canonical namespaced item id (e.g. `minecraft:diamond_sword`).
    fn item_id(&self) -> &str;
    /// Stack count.
    fn count(&self) -> u32;
    /// Effective max stack size.
    fn max_stack_size(&self) -> u32;
    /// Current damage value (0 = pristine).
    fn damage(&self) -> u32;
    /// Maximum damage value (0 = not damageable).
    fn max_damage(&self) -> u32;
    /// Whether this item places a non-air block (`BlockItem` and not air).
    fn is_block_item(&self) -> bool;
    /// Whether this item belongs to the given normalized item tag id.
    fn in_item_tag(&self, tag_id: &str) -> bool;
    /// Nutrition value from `minecraft:food` (0 if not edible).
    fn food_nutrition(&self) -> i32;
    /// Whether this stack carries a non-empty data component patch.
    fn has_component_patch(&self) -> bool;
    /// Lookup an effective component value (patch over default) by id.
    fn component_value(&self, component_id: &str) -> Option<SnbtValue>;
    /// All components present in this stack's patch (used by `strict:` matching).
    fn patch_components(&self) -> BTreeMap<String, SnbtValue>;
    /// Evaluate a custom filter callback (`event_id`, `extra_data`).
    fn match_custom(&self, event_id: &str, extra_data: &str) -> bool;
}

/// Plain test/utility implementation of [`ItemSnapshot`].
#[derive(Clone, Debug, Default)]
pub struct SimpleItem {
    pub id: String,
    pub count: u32,
    pub max_stack_size: u32,
    pub damage: u32,
    pub max_damage: u32,
    pub is_block: bool,
    pub tags: Vec<String>,
    pub food_nutrition: i32,
    pub defaults: BTreeMap<String, SnbtValue>,
    pub patch: BTreeMap<String, SnbtValue>,
    pub custom_tags: Vec<(String, String)>,
}

impl SimpleItem {
    pub fn new(id: impl Into<String>, count: u32) -> Self {
        Self {
            id: id.into(),
            count,
            max_stack_size: 64,
            damage: 0,
            max_damage: 0,
            is_block: false,
            tags: Vec::new(),
            food_nutrition: 0,
            defaults: BTreeMap::new(),
            patch: BTreeMap::new(),
            custom_tags: Vec::new(),
        }
    }
}

impl ItemSnapshot for SimpleItem {
    fn item_id(&self) -> &str {
        &self.id
    }
    fn count(&self) -> u32 {
        self.count
    }
    fn max_stack_size(&self) -> u32 {
        self.max_stack_size
    }
    fn damage(&self) -> u32 {
        self.damage
    }
    fn max_damage(&self) -> u32 {
        self.max_damage
    }
    fn is_block_item(&self) -> bool {
        self.is_block
    }
    fn in_item_tag(&self, tag_id: &str) -> bool {
        self.tags.iter().any(|t| t == tag_id)
    }
    fn food_nutrition(&self) -> i32 {
        self.food_nutrition
    }
    fn has_component_patch(&self) -> bool {
        !self.patch.is_empty()
    }
    fn component_value(&self, component_id: &str) -> Option<SnbtValue> {
        if let Some(v) = self.patch.get(component_id) {
            return Some(v.clone());
        }
        self.defaults.get(component_id).cloned()
    }
    fn patch_components(&self) -> BTreeMap<String, SnbtValue> {
        self.patch.clone()
    }
    fn match_custom(&self, event_id: &str, extra_data: &str) -> bool {
        self.custom_tags
            .iter()
            .any(|(e, d)| e == event_id && d == extra_data)
    }
}

/// AST node representing all 16 built-in FTB Filter System filter types.
#[derive(Clone, Debug, PartialEq)]
pub enum Filter {
    /// Implicit root AND container (serializes without a `root(...)` wrapper).
    Root(Vec<Filter>),
    /// Matches when all children match.
    And(Vec<Filter>),
    /// Matches when at least one child matches.
    Or(Vec<Filter>),
    /// Negates its single child (false when empty, matching upstream `NotFilter`).
    Not(Option<Box<Filter>>),
    /// Matches when exactly one child matches (short-circuits after 2 matches).
    OnlyOne(Vec<Filter>),
    /// Matches items that place a non-air block.
    Block,
    /// Matches data components (`fuzzy:` subset match or `strict:` exact match).
    Component {
        fuzzy: bool,
        components: BTreeMap<String, SnbtValue>,
    },
    /// Delegates matching to a custom event callback (`event_id` + optional `/extra_data`).
    Custom {
        event_id: String,
        extra_data: String,
    },
    /// Compares remaining durability (absolute or percentage).
    Durability(NumericComparison),
    /// Parses and evaluates a nested expression with optional `/custom_name`.
    Expression {
        raw: String,
        custom_name: String,
        parsed: Box<Filter>,
    },
    /// Compares food nutrition (`minecraft:food.nutrition`).
    FoodValue(NumericComparison),
    /// Matches an exact normalized item id (`minecraft:stone`).
    Item(String),
    /// Matches membership in a normalized item tag (`minecraft:logs`, `c:ingots`).
    ItemTag(String),
    /// Compares effective max stack size.
    MaxStackSize(NumericComparison),
    /// Matches exact item namespace (`mod_id`).
    Mod(String),
    /// Compares current stack count.
    StackSize(NumericComparison),
}

impl Filter {
    /// Canonical namespaced filter id.
    pub fn id(&self) -> &'static str {
        match self {
            Self::Root(_) => "ftbfiltersystem:root",
            Self::And(_) => "ftbfiltersystem:and",
            Self::Or(_) => "ftbfiltersystem:or",
            Self::Not(_) => "ftbfiltersystem:not",
            Self::OnlyOne(_) => "ftbfiltersystem:only_one",
            Self::Block => "ftbfiltersystem:block",
            Self::Component { .. } => "ftbfiltersystem:component",
            Self::Custom { .. } => "ftbfiltersystem:custom",
            Self::Durability(_) => "ftbfiltersystem:durability",
            Self::Expression { .. } => "ftbfiltersystem:expression",
            Self::FoodValue(_) => "ftbfiltersystem:food_value",
            Self::Item(_) => "ftbfiltersystem:item",
            Self::ItemTag(_) => "ftbfiltersystem:item_tag",
            Self::MaxStackSize(_) => "ftbfiltersystem:max_stack_size",
            Self::Mod(_) => "ftbfiltersystem:mod",
            Self::StackSize(_) => "ftbfiltersystem:stack_size",
        }
    }

    /// Short display name for tree dumps (clean-room English).
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Root(_) => "Root",
            Self::And(_) => "All Of (AND)",
            Self::Or(_) => "Any Of (OR)",
            Self::Not(_) => "Not",
            Self::OnlyOne(_) => "Only One",
            Self::Block => "Block",
            Self::Component { .. } => "Component",
            Self::Custom { .. } => "Custom",
            Self::Durability(_) => "Durability",
            Self::Expression { .. } => "Expression",
            Self::FoodValue(_) => "Food Value",
            Self::Item(_) => "Item",
            Self::ItemTag(_) => "Item Tag",
            Self::MaxStackSize(_) => "Max Stack Size",
            Self::Mod(_) => "Mod",
            Self::StackSize(_) => "Stack Size",
        }
    }

    pub fn is_compound(&self) -> bool {
        matches!(
            self,
            Self::Root(_) | Self::And(_) | Self::Or(_) | Self::Not(_) | Self::OnlyOne(_)
        )
    }

    /// Evaluate this filter against an [`ItemSnapshot`].
    pub fn matches(&self, item: &dyn ItemSnapshot) -> bool {
        match self {
            Self::Root(children) | Self::And(children) => {
                children.iter().all(|c| c.matches(item))
            }
            Self::Or(children) => children.iter().any(|c| c.matches(item)),
            Self::Not(child) => match child {
                Some(c) => !c.matches(item),
                None => false,
            },
            Self::OnlyOne(children) => {
                let mut count = 0u32;
                for c in children {
                    if c.matches(item) {
                        count += 1;
                        if count > 1 {
                            return false;
                        }
                    }
                }
                count == 1
            }
            Self::Block => item.is_block_item() && item.item_id() != "minecraft:air",
            Self::Component { fuzzy, components } => {
                if !item.has_component_patch() {
                    return components.is_empty();
                }
                if *fuzzy {
                    components.iter().all(|(k, expected)| {
                        item.component_value(k)
                            .is_some_and(|actual| actual.nbt_eq(expected))
                    })
                } else {
                    let patch = item.patch_components();
                    patch.len() == components.len()
                        && components.iter().all(|(k, expected)| {
                            patch.get(k).is_some_and(|actual| actual.nbt_eq(expected))
                        })
                }
            }
            Self::Custom {
                event_id,
                extra_data,
            } => item.match_custom(event_id, extra_data),
            Self::Durability(cmp) => {
                let max = item.max_damage();
                let val = if max != 0 {
                    let remaining = max.saturating_sub(item.damage()) as i64;
                    if cmp.percentage {
                        ((remaining * 100) / max as i64) as i32
                    } else {
                        remaining as i32
                    }
                } else {
                    0
                };
                cmp.test(val)
            }
            Self::Expression { parsed, .. } => parsed.matches(item),
            Self::FoodValue(cmp) => cmp.test(item.food_nutrition()),
            Self::Item(target_id) => item.item_id() == target_id,
            Self::ItemTag(tag_id) => item.in_item_tag(tag_id),
            Self::MaxStackSize(cmp) => cmp.test(item.max_stack_size() as i32),
            Self::Mod(mod_id) => id_namespace(item.item_id()) == mod_id,
            Self::StackSize(cmp) => cmp.test(item.count() as i32),
        }
    }

    /// Return the serialized argument string (inside `name(...)`).
    pub fn string_arg(&self) -> String {
        match self {
            Self::Root(children)
            | Self::And(children)
            | Self::Or(children)
            | Self::OnlyOne(children) => children.iter().map(format_filter).collect::<String>(),
            Self::Not(child) => child.as_deref().map(format_filter).unwrap_or_default(),
            Self::Block => String::new(),
            Self::Component { fuzzy, components } => {
                let prefix = if *fuzzy { "fuzzy:" } else { "strict:" };
                format!("{prefix}{}", snbt_compound_to_string(components))
            }
            Self::Custom {
                event_id,
                extra_data,
            } => {
                if extra_data.is_empty() {
                    event_id.clone()
                } else {
                    format!("{event_id}/{extra_data}")
                }
            }
            Self::Durability(cmp)
            | Self::FoodValue(cmp)
            | Self::MaxStackSize(cmp)
            | Self::StackSize(cmp) => cmp.to_string(),
            Self::Expression { raw, custom_name, .. } => {
                if custom_name.is_empty() {
                    raw.clone()
                } else {
                    format!("{raw}/{custom_name}")
                }
            }
            Self::Item(id) | Self::ItemTag(id) | Self::Mod(id) => id.clone(),
        }
    }

    /// Argument shown in pretty tree dumps (uses `custom_name` for `Expression`).
    pub fn display_arg(&self) -> String {
        match self {
            Self::Expression { custom_name, .. } if !custom_name.is_empty() => custom_name.clone(),
            other => other.string_arg(),
        }
    }
}

/// Format a [`Filter`] using upstream canonical syntax (`Root` has no wrapper).
pub fn format_filter(filter: &Filter) -> String {
    match filter {
        Filter::Root(_) => filter.string_arg(),
        _ => format!("{}({})", mod_defaulted_string(filter.id()), filter.string_arg()),
    }
}

/// Parse a complete filter expression into a `Filter::Root`.
pub fn parse_filter(raw: &str) -> Result<Filter, FilterError> {
    let children = parse_filter_list(raw)?;
    Ok(Filter::Root(children))
}

/// Parse a sequence of adjacent `id(arg)` filter tokens.
pub fn parse_filter_list(raw: &str) -> Result<Vec<Filter>, FilterError> {
    let mut out = Vec::new();
    let mut rest = raw.trim();
    while !rest.is_empty() {
        let Some(open_idx) = rest.find('(') else {
            return Err(FilterError::new(format!(
                "Missing '(' in filter specification: '{rest}'"
            )));
        };
        if open_idx == 0 {
            return Err(FilterError::new(format!(
                "Missing filter type before '(' in: '{rest}'"
            )));
        }
        let close_idx = find_matching_paren_idx(rest, open_idx)?;
        let raw_id = rest[..open_idx].trim();
        let arg = unescape(rest[open_idx + 1..close_idx].trim());
        let Some(full_id) = mod_defaulted_id(raw_id) else {
            return Err(FilterError::new(format!("Invalid filter ID: '{raw_id}'")));
        };
        out.push(parse_single_filter(&full_id, &arg)?);
        rest = rest[close_idx + 1..].trim();
    }
    Ok(out)
}

fn parse_single_filter(full_id: &str, arg: &str) -> Result<Filter, FilterError> {
    match full_id {
        "ftbfiltersystem:and" => Ok(Filter::And(parse_filter_list(arg)?)),
        "ftbfiltersystem:or" => Ok(Filter::Or(parse_filter_list(arg)?)),
        "ftbfiltersystem:only_one" => Ok(Filter::OnlyOne(parse_filter_list(arg)?)),
        "ftbfiltersystem:not" => {
            let children = parse_filter_list(arg)?;
            if children.len() > 1 {
                return Err(FilterError::new(format!(
                    "ftbfiltersystem:not accepts at most 1 child filter, got {}",
                    children.len()
                )));
            }
            Ok(Filter::Not(children.into_iter().next().map(Box::new)))
        }
        "ftbfiltersystem:block" => Ok(Filter::Block),
        "ftbfiltersystem:component" => {
            let (fuzzy, body) = if let Some(s) = arg.strip_prefix("fuzzy:") {
                (true, s)
            } else if let Some(s) = arg.strip_prefix("strict:") {
                (false, s)
            } else {
                (true, arg)
            };
            let raw_components = parse_snbt_compound(body)?;
            let mut components = BTreeMap::new();
            for (k, v) in raw_components {
                let norm = normalize_minecraft_id(&k)
                    .ok_or_else(|| FilterError::new(format!("Invalid component ID: '{k}'")))?;
                components.insert(norm, v);
            }
            Ok(Filter::Component { fuzzy, components })
        }
        "ftbfiltersystem:custom" => {
            let mut parts = arg.split('/');
            let event_id = parts.next().unwrap_or("").to_owned();
            let extra_data = parts.next().unwrap_or("").to_owned();
            Ok(Filter::Custom {
                event_id,
                extra_data,
            })
        }
        "ftbfiltersystem:durability" => Ok(Filter::Durability(NumericComparison::parse(arg, true)?)),
        "ftbfiltersystem:expression" => {
            let (expr, custom_name) = match arg.split_once('/') {
                Some((e, name)) => (e, name),
                None => (arg, ""),
            };
            let parsed = if expr.is_empty() {
                Filter::Root(Vec::new())
            } else {
                parse_filter(expr)?
            };
            Ok(Filter::Expression {
                raw: expr.to_owned(),
                custom_name: custom_name.to_owned(),
                parsed: Box::new(parsed),
            })
        }
        "ftbfiltersystem:food_value" => Ok(Filter::FoodValue(NumericComparison::parse(arg, false)?)),
        "ftbfiltersystem:item" => {
            let norm = normalize_minecraft_id(arg)
                .ok_or_else(|| FilterError::new(format!("Invalid item ID: '{arg}'")))?;
            Ok(Filter::Item(norm))
        }
        "ftbfiltersystem:item_tag" => {
            let norm = normalize_minecraft_id(arg)
                .ok_or_else(|| FilterError::new(format!("Invalid item tag ID: '{arg}'")))?;
            Ok(Filter::ItemTag(norm))
        }
        "ftbfiltersystem:max_stack_size" => {
            Ok(Filter::MaxStackSize(NumericComparison::parse(arg, false)?))
        }
        "ftbfiltersystem:mod" => Ok(Filter::Mod(arg.to_owned())),
        "ftbfiltersystem:stack_size" => Ok(Filter::StackSize(NumericComparison::parse(arg, false)?)),
        unknown => Err(FilterError::new(format!("Unknown filter type: '{unknown}'"))),
    }
}

fn find_matching_paren_idx(s: &str, open_idx: usize) -> Result<usize, FilterError> {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    let mut i = open_idx;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    Err(FilterError::new(format!("Unmatched '(' in filter: '{s}'")))
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                out.push(next);
            } else {
                break;
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Flattened line from dumping a filter tree (matches upstream `DumpedFilter`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DumpedFilter {
    pub indent: usize,
    pub name: &'static str,
    pub is_compound: bool,
    pub display_arg: String,
}

/// Dump a filter AST into indented lines.
pub fn dump_filter(filter: &Filter) -> Vec<DumpedFilter> {
    fn walk(f: &Filter, indent: usize, out: &mut Vec<DumpedFilter>) {
        out.push(DumpedFilter {
            indent,
            name: f.display_name(),
            is_compound: f.is_compound(),
            display_arg: f.display_arg(),
        });
        match f {
            Filter::Root(children)
            | Filter::And(children)
            | Filter::Or(children)
            | Filter::OnlyOne(children) => {
                for c in children {
                    walk(c, indent + 1, out);
                }
            }
            Filter::Not(Some(c)) => walk(c, indent + 1, out),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(filter, 0, &mut out);
    out
}

/// Render a dumped filter tree with upstream-style box-drawing indentation.
pub fn format_dump_lines(filter: &Filter) -> Vec<String> {
    dump_filter(filter)
        .into_iter()
        .map(|d| {
            let prefix = if d.indent == 0 {
                String::new()
            } else {
                format!("{}┣ ", "┃".repeat(d.indent - 1))
            };
            if d.is_compound || d.display_arg.is_empty() {
                format!("{prefix}{}", d.name)
            } else {
                format!("{prefix}{} {}", d.name, d.display_arg)
            }
        })
        .collect()
}

/// Deterministic LRU cache of parsed filters (mirrors upstream `FilterCache`, `MAX_SIZE = 1000`).
pub struct FilterCache {
    max_size: usize,
    clock: u64,
    /// Maps raw filter string -> `(last_access_tick, cached_result)`.
    /// `None` caches a known parse failure just like upstream `FilterCache`.
    entries: BTreeMap<String, (u64, Option<Filter>)>,
}

impl FilterCache {
    pub fn new(max_size: usize) -> Self {
        Self {
            max_size: max_size.max(1),
            clock: 0,
            entries: BTreeMap::new(),
        }
    }

    pub fn with_default_capacity() -> Self {
        Self::new(FILTER_CACHE_MAX_SIZE)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.clock = 0;
    }

    /// Fetch a cached filter or parse & insert it (evicting least-recently-used entry when full).
    pub fn get_or_parse(&mut self, raw: &str) -> Result<Filter, FilterError> {
        self.clock = self.clock.wrapping_add(1);
        let tick = self.clock;
        if let Some((last_used, cached)) = self.entries.get_mut(raw) {
            *last_used = tick;
            return cached.clone().ok_or_else(|| {
                FilterError::new(format!("Invalid cached filter expression: '{raw}'"))
            });
        }
        let parsed = parse_filter(raw);
        let cached_val = parsed.as_ref().ok().cloned();
        if self.entries.len() >= self.max_size {
            if let Some(evict_key) = self
                .entries
                .iter()
                .min_by_key(|(_, (t, _))| *t)
                .map(|(k, _)| k.clone())
            {
                self.entries.remove(&evict_key);
            }
        }
        self.entries.insert(raw.to_owned(), (tick, cached_val));
        parsed
    }
}

impl Default for FilterCache {
    fn default() -> Self {
        Self::with_default_capacity()
    }
}
