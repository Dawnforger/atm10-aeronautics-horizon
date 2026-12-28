//! Clean-room lightweight SNBT parser for FTB Quests `.snbt` files.
//!
//! Pure Rust, zero external crates, zero Horizon types. Uses `BTreeMap` for
//! deterministic ordering across platforms and runs.

use std::collections::BTreeMap;

/// A parsed SNBT value.
#[derive(Debug, Clone, PartialEq)]
pub enum SnbtValue {
    Compound(BTreeMap<String, SnbtValue>),
    List(Vec<SnbtValue>),
    ByteArray(Vec<i8>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
    String(String),
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Bool(bool),
}

impl SnbtValue {
    pub fn as_compound(&self) -> Option<&BTreeMap<String, SnbtValue>> {
        match self {
            Self::Compound(m) => Some(m),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[SnbtValue]> {
        match self {
            Self::List(v) => Some(v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Byte(v) => Some(i64::from(*v)),
            Self::Short(v) => Some(i64::from(*v)),
            Self::Int(v) => Some(i64::from(*v)),
            Self::Long(v) => Some(*v),
            Self::Bool(b) => Some(i64::from(*b)),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Float(v) => Some(f64::from(*v)),
            Self::Double(v) => Some(*v),
            Self::Byte(v) => Some(f64::from(*v)),
            Self::Short(v) => Some(f64::from(*v)),
            Self::Int(v) => Some(f64::from(*v)),
            Self::Long(v) => Some(*v as f64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            Self::Byte(v) => Some(*v != 0),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&SnbtValue> {
        self.as_compound()?.get(key)
    }

    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.get(key)?.as_str()
    }

    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.get(key)?.as_i64()
    }

    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.get(key)?.as_f64()
    }

    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key)?.as_bool()
    }

    pub fn get_list(&self, key: &str) -> Option<&[SnbtValue]> {
        self.get(key)?.as_list()
    }
}

/// Error returned when parsing invalid SNBT.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnbtError {
    pub pos: usize,
    pub message: String,
}

impl std::fmt::Display for SnbtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SNBT parse error at byte {}: {}", self.pos, self.message)
    }
}

impl std::error::Error for SnbtError {}

/// Parse an SNBT document into a [`SnbtValue`].
pub fn parse(input: &str) -> Result<SnbtValue, SnbtError> {
    let mut p = Parser {
        src: input.as_bytes(),
        pos: 0,
    };
    p.skip_ws();
    let val = p.parse_value()?;
    p.skip_ws();
    if p.pos < p.src.len() {
        return Err(p.err("unexpected trailing content"));
    }
    Ok(val)
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn err(&self, msg: impl Into<String>) -> SnbtError {
        SnbtError {
            pos: self.pos,
            message: msg.into(),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.src.get(self.pos + offset).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else if b == b'#' {
                // FTB SNBT allows # line comments
                while let Some(c) = self.peek() {
                    self.pos += 1;
                    if c == b'\n' {
                        break;
                    }
                }
            } else if b == b'/' && self.peek_at(1) == Some(b'/') {
                // Also tolerate // line comments
                while let Some(c) = self.peek() {
                    self.pos += 1;
                    if c == b'\n' {
                        break;
                    }
                }
            } else {
                break;
            }
        }
    }

    fn parse_value(&mut self) -> Result<SnbtValue, SnbtError> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_compound(),
            Some(b'[') => self.parse_list_or_array(),
            Some(b'"') | Some(b'\'') => self.parse_quoted_string().map(SnbtValue::String),
            Some(_) => self.parse_scalar(),
            None => Err(self.err("unexpected end of input")),
        }
    }

    fn parse_compound(&mut self) -> Result<SnbtValue, SnbtError> {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(SnbtValue::Compound(map));
            }
            let key = match self.peek() {
                Some(b'"') | Some(b'\'') => self.parse_quoted_string()?,
                Some(_) => self.parse_unquoted_key()?,
                None => return Err(self.err("unterminated compound")),
            };
            if key.is_empty() {
                return Err(self.err("empty compound key"));
            }
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.err(format!("expected ':' after key '{key}'")));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.pos += 1;
            }
        }
    }

    fn parse_list_or_array(&mut self) -> Result<SnbtValue, SnbtError> {
        self.pos += 1; // '['
        self.skip_ws();
        if let (Some(kind @ (b'B' | b'I' | b'L')), Some(b';')) = (self.peek(), self.peek_at(1)) {
            self.pos += 2;
            return self.parse_typed_array(kind);
        }
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(SnbtValue::List(items));
            }
            let val = self.parse_value()?;
            items.push(val);
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.pos += 1;
            }
        }
    }

    fn parse_typed_array(&mut self, kind: u8) -> Result<SnbtValue, SnbtError> {
        let mut bytes = Vec::new();
        let mut ints = Vec::new();
        let mut longs = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(match kind {
                    b'B' => SnbtValue::ByteArray(bytes),
                    b'I' => SnbtValue::IntArray(ints),
                    _ => SnbtValue::LongArray(longs),
                });
            }
            let val = self.parse_scalar()?;
            let n = val
                .as_i64()
                .ok_or_else(|| self.err("non-integer in typed array"))?;
            match kind {
                b'B' => bytes.push(n as i8),
                b'I' => ints.push(n as i32),
                _ => longs.push(n),
            }
            self.skip_ws();
            if self.peek() == Some(b',') {
                self.pos += 1;
            }
        }
    }

    fn parse_quoted_string(&mut self) -> Result<String, SnbtError> {
        let quote = self.peek().ok_or_else(|| self.err("expected quote"))?;
        self.pos += 1;
        let mut out = String::new();
        while let Some(b) = self.peek() {
            self.pos += 1;
            if b == b'\\' {
                let esc = self.peek().ok_or_else(|| self.err("unterminated escape"))?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\'' => out.push('\''),
                    b'\\' => out.push('\\'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    other => out.push(other as char),
                }
            } else if b == quote {
                return Ok(out);
            } else {
                // Re-read full UTF-8 char if high bit set
                if b < 0x80 {
                    out.push(b as char);
                } else {
                    let start = self.pos - 1;
                    let width = if b & 0xE0 == 0xC0 {
                        2
                    } else if b & 0xF0 == 0xE0 {
                        3
                    } else if b & 0xF8 == 0xF0 {
                        4
                    } else {
                        return Err(self.err("invalid UTF-8 lead byte"));
                    };
                    if start + width > self.src.len() {
                        return Err(self.err("truncated UTF-8 sequence"));
                    }
                    let s = std::str::from_utf8(&self.src[start..start + width])
                        .map_err(|_| self.err("invalid UTF-8 sequence"))?;
                    out.push_str(s);
                    self.pos = start + width;
                }
            }
        }
        Err(self.err("unterminated quoted string"))
    }

    fn parse_unquoted_key(&mut self) -> Result<String, SnbtError> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'+') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.src[start..self.pos])
            .map_err(|_| self.err("invalid UTF-8 in key"))?;
        Ok(s.to_owned())
    }

    fn parse_unquoted_token(&mut self) -> Result<String, SnbtError> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'+' | b':' | b'/') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.src[start..self.pos])
            .map_err(|_| self.err("invalid UTF-8 in token"))?;
        Ok(s.to_owned())
    }

    fn parse_scalar(&mut self) -> Result<SnbtValue, SnbtError> {
        let tok = self.parse_unquoted_token()?;
        if tok.is_empty() {
            return Err(self.err("unexpected character"));
        }
        match tok.as_str() {
            "true" => return Ok(SnbtValue::Bool(true)),
            "false" => return Ok(SnbtValue::Bool(false)),
            _ => {}
        }
        if let Some(v) = try_parse_number(&tok) {
            return Ok(v);
        }
        Ok(SnbtValue::String(tok))
    }
}

fn try_parse_number(tok: &str) -> Option<SnbtValue> {
    let bytes = tok.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let last = bytes[bytes.len() - 1];
    let body = &tok[..tok.len() - 1];
    match last {
        b'b' | b'B' => {
            return body.parse::<i8>().ok().map(SnbtValue::Byte);
        }
        b's' | b'S' => {
            return body.parse::<i16>().ok().map(SnbtValue::Short);
        }
        b'l' | b'L' => {
            return body.parse::<i64>().ok().map(SnbtValue::Long);
        }
        b'f' | b'F' => {
            return body.parse::<f32>().ok().map(SnbtValue::Float);
        }
        b'd' | b'D' => {
            return body.parse::<f64>().ok().map(SnbtValue::Double);
        }
        _ => {}
    }
    if tok.contains('.') || tok.contains('e') || tok.contains('E') {
        tok.parse::<f64>().ok().map(SnbtValue::Double)
    } else {
        tok.parse::<i32>()
            .ok()
            .map(SnbtValue::Int)
            .or_else(|| tok.parse::<i64>().ok().map(SnbtValue::Long))
    }
}
