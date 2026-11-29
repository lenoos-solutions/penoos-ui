//! Serialises a [`Value`] to compact JSON text.

use crate::value::Value;
use std::fmt;

/// Deepest nesting the writer accepts. This protects the stack from values built in code.
const MAX_WRITE_DEPTH: usize = 512;

/// Why a value cannot be written as JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeError {
    /// JSON has no representation for `NaN` or infinity.
    NonFiniteNumber,
    /// Nesting is deeper than the writer's limit.
    DepthExceeded,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EncodeError::NonFiniteNumber => {
                f.write_str("NaN and infinity cannot be encoded as JSON")
            }
            EncodeError::DepthExceeded => f.write_str("nesting exceeds the encoder depth limit"),
        }
    }
}

impl std::error::Error for EncodeError {}

/// Writes `value` as compact JSON.
pub fn to_json_string(value: &Value) -> Result<String, EncodeError> {
    let mut out = String::new();
    write_value(value, 0, &mut out)?;
    Ok(out)
}

fn write_value(value: &Value, depth: usize, out: &mut String) -> Result<(), EncodeError> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(n) => {
            if !n.is_finite() {
                return Err(EncodeError::NonFiniteNumber);
            }
            // Rust's float formatting never uses an exponent for finite values, so it is valid JSON.
            out.push_str(&n.to_string());
        }
        Value::String(s) => write_string(s, out),
        Value::Array(items) => {
            let depth = enter(depth)?;
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(item, depth, out)?;
            }
            out.push(']');
        }
        Value::Object(members) => {
            let depth = enter(depth)?;
            out.push('{');
            for (i, (key, item)) in members.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(key, out);
                out.push(':');
                write_value(item, depth, out)?;
            }
            out.push('}');
        }
    }
    Ok(())
}

fn enter(depth: usize) -> Result<usize, EncodeError> {
    if depth >= MAX_WRITE_DEPTH {
        Err(EncodeError::DepthExceeded)
    } else {
        Ok(depth + 1)
    }
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}
