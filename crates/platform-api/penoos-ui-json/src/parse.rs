//! A strict RFC 8259 parser with depth and size limits.

use crate::value::Value;
use std::collections::HashSet;
use std::fmt;

/// Limits applied while parsing untrusted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseOptions {
    /// Maximum nesting depth of arrays and objects.
    pub max_depth: usize,
    /// Maximum input size in bytes.
    pub max_bytes: usize,
}

impl Default for ParseOptions {
    fn default() -> Self {
        Self {
            max_depth: 64,
            max_bytes: 16 * 1024 * 1024,
        }
    }
}

/// The reason a parse failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseErrorKind {
    /// The input is larger than `max_bytes`.
    TooLarge,
    /// Nesting is deeper than `max_depth`.
    DepthExceeded,
    /// The input ended in the middle of a value.
    UnexpectedEnd,
    /// A character cannot start or continue the value at this position.
    UnexpectedChar(char),
    /// The number does not match the JSON grammar.
    InvalidNumber,
    /// The number overflows `f64`.
    NumberOutOfRange,
    /// A backslash is followed by an unknown escape character.
    InvalidEscape,
    /// A `\u` escape is not four hex digits or names an invalid code point.
    InvalidUnicodeEscape,
    /// A UTF-16 surrogate is not part of a valid surrogate pair.
    LoneSurrogate,
    /// A raw control character (below U+0020) appears inside a string.
    ControlCharacter,
    /// An object repeats a key. The key is reported.
    DuplicateKey(String),
    /// Non-whitespace input follows the top-level value.
    TrailingCharacters,
}

/// A parse failure with its byte offset in the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// The failure reason.
    pub kind: ParseErrorKind,
    /// The byte offset where the failure was detected.
    pub offset: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match &self.kind {
            ParseErrorKind::TooLarge => "input exceeds the size limit".to_owned(),
            ParseErrorKind::DepthExceeded => "nesting exceeds the depth limit".to_owned(),
            ParseErrorKind::UnexpectedEnd => "unexpected end of input".to_owned(),
            ParseErrorKind::UnexpectedChar(c) => format!("unexpected character {c:?}"),
            ParseErrorKind::InvalidNumber => "invalid number".to_owned(),
            ParseErrorKind::NumberOutOfRange => "number is out of range".to_owned(),
            ParseErrorKind::InvalidEscape => "invalid escape sequence".to_owned(),
            ParseErrorKind::InvalidUnicodeEscape => "invalid unicode escape".to_owned(),
            ParseErrorKind::LoneSurrogate => "unpaired UTF-16 surrogate".to_owned(),
            ParseErrorKind::ControlCharacter => "unescaped control character in string".to_owned(),
            ParseErrorKind::DuplicateKey(key) => format!("duplicate object key {key:?}"),
            ParseErrorKind::TrailingCharacters => "trailing characters after value".to_owned(),
        };
        write!(f, "{message} at byte {}", self.offset)
    }
}

impl std::error::Error for ParseError {}

/// Parses `src` with the default limits.
pub fn parse(src: &str) -> Result<Value, ParseError> {
    parse_with(src, &ParseOptions::default())
}

/// Parses `src` with explicit limits.
pub fn parse_with(src: &str, opts: &ParseOptions) -> Result<Value, ParseError> {
    if src.len() > opts.max_bytes {
        return Err(ParseError {
            kind: ParseErrorKind::TooLarge,
            offset: 0,
        });
    }
    let mut parser = Parser {
        src,
        bytes: src.as_bytes(),
        pos: 0,
        depth: 0,
        max_depth: opts.max_depth,
    };
    parser.skip_ws();
    let value = parser.value()?;
    parser.skip_ws();
    if parser.pos < parser.bytes.len() {
        return Err(parser.error(ParseErrorKind::TrailingCharacters));
    }
    Ok(value)
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
    max_depth: usize,
}

impl Parser<'_> {
    fn error(&self, kind: ParseErrorKind) -> ParseError {
        self.error_at(kind, self.pos)
    }

    fn error_at(&self, kind: ParseErrorKind, offset: usize) -> ParseError {
        ParseError { kind, offset }
    }

    /// Reports the character at the cursor, or end of input.
    fn error_here(&self) -> ParseError {
        match self.src.get(self.pos..).and_then(|s| s.chars().next()) {
            Some(c) => self.error(ParseErrorKind::UnexpectedChar(c)),
            None => self.error(ParseErrorKind::UnexpectedEnd),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn enter(&mut self) -> Result<(), ParseError> {
        self.depth += 1;
        if self.depth > self.max_depth {
            return Err(self.error(ParseErrorKind::DepthExceeded));
        }
        Ok(())
    }

    fn expect(&mut self, byte: u8) -> Result<(), ParseError> {
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err(self.error_here())
        }
    }

    fn value(&mut self) -> Result<Value, ParseError> {
        match self.peek() {
            None => Err(self.error(ParseErrorKind::UnexpectedEnd)),
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => self.string().map(Value::String),
            Some(b't') => self.literal("true", Value::Bool(true)),
            Some(b'f') => self.literal("false", Value::Bool(false)),
            Some(b'n') => self.literal("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error_here()),
        }
    }

    fn literal(&mut self, word: &str, value: Value) -> Result<Value, ParseError> {
        if self.bytes[self.pos..].starts_with(word.as_bytes()) {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(self.error_here())
        }
    }

    fn array(&mut self) -> Result<Value, ParseError> {
        self.enter()?;
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
        } else {
            loop {
                self.skip_ws();
                items.push(self.value()?);
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        break;
                    }
                    _ => return Err(self.error_here()),
                }
            }
        }
        self.depth -= 1;
        Ok(Value::Array(items))
    }

    fn object(&mut self) -> Result<Value, ParseError> {
        self.enter()?;
        self.pos += 1;
        let mut members = Vec::new();
        let mut seen = HashSet::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
        } else {
            loop {
                self.skip_ws();
                if self.peek() != Some(b'"') {
                    return Err(self.error_here());
                }
                let key_offset = self.pos;
                let key = self.string()?;
                if !seen.insert(key.clone()) {
                    return Err(self.error_at(ParseErrorKind::DuplicateKey(key), key_offset));
                }
                self.skip_ws();
                self.expect(b':')?;
                self.skip_ws();
                let value = self.value()?;
                members.push((key, value));
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        break;
                    }
                    _ => return Err(self.error_here()),
                }
            }
        }
        self.depth -= 1;
        Ok(Value::Object(members))
    }

    fn number(&mut self) -> Result<Value, ParseError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => self.skip_digits(),
            _ => return Err(self.error_at(ParseErrorKind::InvalidNumber, start)),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !self.digits() {
                return Err(self.error_at(ParseErrorKind::InvalidNumber, start));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !self.digits() {
                return Err(self.error_at(ParseErrorKind::InvalidNumber, start));
            }
        }
        match self.src[start..self.pos].parse::<f64>() {
            Ok(n) if n.is_finite() => Ok(Value::Number(n)),
            Ok(_) => Err(self.error_at(ParseErrorKind::NumberOutOfRange, start)),
            Err(_) => Err(self.error_at(ParseErrorKind::InvalidNumber, start)),
        }
    }

    /// Consumes one or more digits. Returns `false` if there were none.
    fn digits(&mut self) -> bool {
        let start = self.pos;
        self.skip_digits();
        self.pos > start
    }

    fn skip_digits(&mut self) {
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
    }

    fn string(&mut self) -> Result<String, ParseError> {
        // The caller has already checked for the opening quote.
        self.pos += 1;
        let mut out = String::new();
        // Runs are sliced only at ASCII delimiters, so the slices stay on UTF-8 boundaries.
        let mut run_start = self.pos;
        loop {
            match self.peek() {
                None => return Err(self.error(ParseErrorKind::UnexpectedEnd)),
                Some(b'"') => {
                    out.push_str(&self.src[run_start..self.pos]);
                    self.pos += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    out.push_str(&self.src[run_start..self.pos]);
                    let at = self.pos;
                    self.pos += 1;
                    out.push(self.escape(at)?);
                    run_start = self.pos;
                }
                Some(b) if b < 0x20 => return Err(self.error(ParseErrorKind::ControlCharacter)),
                Some(_) => self.pos += 1,
            }
        }
    }

    /// Decodes one escape sequence. `at` is the offset of its backslash.
    fn escape(&mut self, at: usize) -> Result<char, ParseError> {
        let Some(byte) = self.peek() else {
            return Err(self.error(ParseErrorKind::UnexpectedEnd));
        };
        self.pos += 1;
        let ch = match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => return self.unicode_escape(at),
            _ => return Err(self.error_at(ParseErrorKind::InvalidEscape, at)),
        };
        Ok(ch)
    }

    fn unicode_escape(&mut self, at: usize) -> Result<char, ParseError> {
        let high = self.hex4()?;
        let code = if (0xD800..0xDC00).contains(&high) {
            // A high surrogate must be followed by an escaped low surrogate.
            if self.bytes.get(self.pos..self.pos + 2) != Some(&b"\\u"[..]) {
                return Err(self.error_at(ParseErrorKind::LoneSurrogate, at));
            }
            self.pos += 2;
            let low = self.hex4()?;
            if !(0xDC00..0xE000).contains(&low) {
                return Err(self.error_at(ParseErrorKind::LoneSurrogate, at));
            }
            0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)
        } else if (0xDC00..0xE000).contains(&high) {
            return Err(self.error_at(ParseErrorKind::LoneSurrogate, at));
        } else {
            high
        };
        char::from_u32(code).ok_or_else(|| self.error_at(ParseErrorKind::InvalidUnicodeEscape, at))
    }

    fn hex4(&mut self) -> Result<u32, ParseError> {
        let mut value = 0;
        for _ in 0..4 {
            let digit = self
                .peek()
                .and_then(|b| (b as char).to_digit(16))
                .ok_or_else(|| self.error(ParseErrorKind::InvalidUnicodeEscape))?;
            value = value * 16 + digit;
            self.pos += 1;
        }
        Ok(value)
    }
}
