//! A small TOML reader for theme, catalog, and manifest files.
//!
//! It has no dependencies (ADR-003). Themes, message catalogs, and registry manifests all use it.
//!
//! It reads the subset a theme needs and nothing more: comments, `[table.path]` headers, bare
//! and quoted keys (with dots), string, integer, float, and boolean values, and one-line arrays of
//! those. Nested arrays, inline tables, multi-line strings, dates, and `[[array]]` tables are
//! errors, so a file cannot hide structure from the validator. Every error carries its line number.
//!
//! The result is a flat list of `(path, value)` pairs, such as `theme.light.color.accent`, in
//! file order. Duplicate paths are an error.

use std::fmt;

/// A TOML scalar value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A string.
    String(String),
    /// An integer.
    Integer(i64),
    /// A float.
    Float(f64),
    /// A boolean.
    Bool(bool),
    /// An array of scalars on one line. Nested arrays are not supported.
    Array(Vec<Value>),
}

impl Value {
    /// The value as it is written in CSS or in a token file: strings as they are, numbers in
    /// their shortest form.
    pub fn render(&self) -> String {
        match self {
            Self::String(s) => s.clone(),
            Self::Integer(i) => i.to_string(),
            Self::Float(f) => f.to_string(),
            Self::Bool(b) => b.to_string(),
            Self::Array(items) => {
                let parts: Vec<String> = items.iter().map(Value::render).collect();
                format!("[{}]", parts.join(", "))
            }
        }
    }
}

/// A syntax error with its position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TomlError {
    /// The 1-based line.
    pub line: usize,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for TomlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for TomlError {}

/// The most nesting levels a path may have, so a hostile file cannot build a huge key.
const MAX_PATH_PARTS: usize = 16;
/// The longest line accepted.
const MAX_LINE: usize = 4096;

/// Parses `source` into `(path, value)` pairs in file order.
///
/// # Errors
///
/// Returns a [`TomlError`] for unsupported syntax, a malformed line, or a duplicate key.
pub fn parse(source: &str) -> Result<Vec<(String, Value)>, TomlError> {
    let mut out: Vec<(String, Value)> = Vec::new();
    let mut table: Vec<String> = Vec::new();
    for (index, raw) in source.lines().enumerate() {
        let line = index + 1;
        let fail = |message: &str| TomlError {
            line,
            message: message.to_owned(),
        };
        if raw.len() > MAX_LINE {
            return Err(fail("the line is too long"));
        }
        let text = strip_comment(raw).map_err(&fail)?;
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        if text.starts_with("[[") {
            return Err(fail("arrays of tables are not supported"));
        }
        if let Some(header) = text.strip_prefix('[') {
            let header = header
                .strip_suffix(']')
                .ok_or_else(|| fail("a table header must end with `]`"))?;
            table = parse_key(header).map_err(|m| fail(&m))?;
            continue;
        }
        let (key, value) = split_pair(text).ok_or_else(|| fail("expected `key = value`"))?;
        let mut path = table.clone();
        path.extend(parse_key(key).map_err(|m| fail(&m))?);
        if path.len() > MAX_PATH_PARTS {
            return Err(fail("the key is nested too deeply"));
        }
        let value = parse_value(value.trim()).map_err(|m| fail(&m))?;
        let joined = path.join(".");
        if out.iter().any(|(existing, _)| *existing == joined) {
            return Err(fail(&format!("`{joined}` is defined twice")));
        }
        out.push((joined, value));
    }
    Ok(out)
}

/// Removes a trailing `# comment`, ignoring a `#` inside a string.
fn strip_comment(line: &str) -> Result<&str, &'static str> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match quote {
            Some(q) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' && q == '"' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                '#' => return Ok(&line[..i]),
                _ => {}
            },
        }
    }
    if quote.is_some() {
        return Err("a string is not closed on its line");
    }
    Ok(line)
}

/// Splits at the first `=` outside quotes.
fn split_pair(text: &str) -> Option<(&str, &str)> {
    let mut quote: Option<char> = None;
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '=') => return Some((text[..i].trim(), &text[i + 1..])),
            _ => {}
        }
    }
    None
}

/// Parses a dotted key such as `color.accent` or `"quoted key".x` into its parts.
fn parse_key(text: &str) -> Result<Vec<String>, String> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    if rest.is_empty() {
        return Err("a key is empty".to_owned());
    }
    loop {
        let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''));
        let (part, after) = if let Some(quote) = quote {
            let quoted = &rest[1..];
            let end = quoted.find(quote).ok_or("a quoted key is not closed")?;
            (quoted[..end].to_owned(), &quoted[end + 1..])
        } else {
            let end = rest.find('.').unwrap_or(rest.len());
            (rest[..end].trim().to_owned(), &rest[end..])
        };
        let bare_ok = |p: &str| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        };
        if part.is_empty() || (!bare_ok(&part) && quote.is_none()) {
            return Err(format!("`{part}` is not a valid key"));
        }
        parts.push(part);
        let after = after.trim_start();
        match after.strip_prefix('.') {
            Some(next) => rest = next.trim_start(),
            None if after.is_empty() => return Ok(parts),
            None => return Err("unexpected text after a key".to_owned()),
        }
    }
}

fn parse_value(text: &str) -> Result<Value, String> {
    if text.is_empty() {
        return Err("a value is missing".to_owned());
    }
    if let Some(body) = text.strip_prefix('"') {
        let body = body
            .strip_suffix('"')
            .ok_or("a string must end with a quote")?;
        return unescape(body).map(Value::String);
    }
    if let Some(body) = text.strip_prefix('\'') {
        let body = body
            .strip_suffix('\'')
            .ok_or("a string must end with a quote")?;
        return Ok(Value::String(body.to_owned()));
    }
    match text {
        "true" => return Ok(Value::Bool(true)),
        "false" => return Ok(Value::Bool(false)),
        _ => {}
    }
    if let Some(body) = text.strip_prefix('[') {
        let body = body.strip_suffix(']').ok_or("an array must end with `]`")?;
        return parse_array(body);
    }
    if text.starts_with('{') {
        return Err("inline tables are not supported".to_owned());
    }
    let digits = text.replace('_', "");
    if let Ok(i) = digits.parse::<i64>() {
        return Ok(Value::Integer(i));
    }
    match digits.parse::<f64>() {
        Ok(f) if f.is_finite() => Ok(Value::Float(f)),
        _ => Err(format!("`{text}` is not a string, number, or boolean")),
    }
}

/// Parses the inside of a one-line array of scalars.
fn parse_array(body: &str) -> Result<Value, String> {
    let mut items = Vec::new();
    let mut rest = body.trim();
    while !rest.is_empty() {
        let end = element_end(rest)?;
        let item = rest[..end].trim();
        if item.starts_with(['[', '{']) {
            return Err("nested arrays and inline tables are not supported".to_owned());
        }
        items.push(parse_value(item)?);
        rest = rest[end..].trim_start();
        match rest.strip_prefix(',') {
            Some(after) => rest = after.trim_start(),
            None if rest.is_empty() => {}
            None => return Err("array items must be separated by commas".to_owned()),
        }
    }
    Ok(Value::Array(items))
}

/// The end of the first array element: the first comma outside quotes, or the end of the text.
fn element_end(text: &str) -> Result<usize, String> {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in text.char_indices() {
        match quote {
            Some(q) => {
                if escaped {
                    escaped = false;
                } else if c == '\\' && q == '"' {
                    escaped = true;
                } else if c == q {
                    quote = None;
                }
            }
            None => match c {
                '"' | '\'' => quote = Some(c),
                ',' => return Ok(i),
                _ => {}
            },
        }
    }
    if quote.is_some() {
        return Err("a string in an array is not closed".to_owned());
    }
    Ok(text.len())
}

fn unescape(body: &str) -> Result<String, String> {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            return Err("an unescaped quote inside a string".to_owned());
        }
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some(other) => return Err(format!("the escape `\\{other}` is not supported")),
            None => return Err("a string ends with a lone backslash".to_owned()),
        }
    }
    Ok(out)
}
