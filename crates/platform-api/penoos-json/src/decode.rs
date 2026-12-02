//! Conversion from the JSON value model into Rust types, with paths in errors.

use crate::value::{Value, lookup};
use std::fmt;

/// Largest integer that an `f64` holds exactly (2^53 - 1).
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// One step in the location of a decode error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    /// An object member.
    Field(String),
    /// An array element.
    Index(usize),
}

/// A decode failure with the path from the root to the offending value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError {
    path: Vec<Segment>,
    expected: &'static str,
    found: &'static str,
}

impl DecodeError {
    /// Creates an error with an empty path.
    pub fn new(expected: &'static str, found: &'static str) -> Self {
        Self {
            path: Vec::new(),
            expected,
            found,
        }
    }

    /// Creates an error for a value whose JSON type does not match.
    pub fn mismatch(expected: &'static str, found: &Value) -> Self {
        Self::new(expected, found.kind())
    }

    /// Creates an error for a required field that is absent.
    pub fn missing(name: &str) -> Self {
        Self::new("a value", "missing").in_field(name)
    }

    /// Prepends an object member to the path.
    #[must_use]
    pub fn in_field(mut self, name: &str) -> Self {
        self.path.insert(0, Segment::Field(name.to_owned()));
        self
    }

    /// Prepends an array index to the path.
    #[must_use]
    pub fn in_index(mut self, index: usize) -> Self {
        self.path.insert(0, Segment::Index(index));
        self
    }

    /// The path from the root to the failing value.
    pub fn path(&self) -> &[Segment] {
        &self.path
    }

    /// The JSON type that was expected or the description of what was expected.
    pub fn expected(&self) -> &'static str {
        self.expected
    }

    /// The JSON type that was found.
    pub fn found(&self) -> &'static str {
        self.found
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("$")?;
        for segment in &self.path {
            match segment {
                Segment::Field(name) if is_identifier(name) => write!(f, ".{name}")?,
                Segment::Field(name) => write!(f, "[{name:?}]")?,
                Segment::Index(i) => write!(f, "[{i}]")?,
            }
        }
        write!(f, ": expected {}, found {}", self.expected, self.found)
    }
}

impl std::error::Error for DecodeError {}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Builds a Rust value from a [`Value`], returning path-aware errors.
pub trait Decode: Sized {
    /// Decodes `value`.
    fn decode(value: &Value) -> Result<Self, DecodeError>;
}

impl Value {
    /// Decodes a required object member. The error path names the member.
    pub fn decode_field<T: Decode>(&self, name: &str) -> Result<T, DecodeError> {
        let members = self
            .as_object()
            .ok_or_else(|| DecodeError::mismatch("object", self))?;
        let value = lookup(members, name).ok_or_else(|| DecodeError::missing(name))?;
        T::decode(value).map_err(|e| e.in_field(name))
    }

    /// Decodes an object member that may be absent or `null`.
    pub fn decode_optional_field<T: Decode>(&self, name: &str) -> Result<Option<T>, DecodeError> {
        let members = self
            .as_object()
            .ok_or_else(|| DecodeError::mismatch("object", self))?;
        match lookup(members, name) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => T::decode(value).map(Some).map_err(|e| e.in_field(name)),
        }
    }
}

impl Decode for Value {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        Ok(value.clone())
    }
}

impl Decode for bool {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        value
            .as_bool()
            .ok_or_else(|| DecodeError::mismatch("boolean", value))
    }
}

impl Decode for f64 {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        value
            .as_f64()
            .ok_or_else(|| DecodeError::mismatch("number", value))
    }
}

impl Decode for i64 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let n = value
            .as_f64()
            .ok_or_else(|| DecodeError::mismatch("integer", value))?;
        if n.fract() == 0.0 && n.abs() <= MAX_SAFE_INTEGER {
            Ok(n as i64)
        } else {
            Err(DecodeError::new("safe integer", "number"))
        }
    }
}

impl Decode for String {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| DecodeError::mismatch("string", value))
    }
}

impl<T: Decode> Decode for Option<T> {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        match value {
            Value::Null => Ok(None),
            other => T::decode(other).map(Some),
        }
    }
}

impl<T: Decode> Decode for Vec<T> {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        let items = value
            .as_array()
            .ok_or_else(|| DecodeError::mismatch("array", value))?;
        items
            .iter()
            .enumerate()
            .map(|(i, item)| T::decode(item).map_err(|e| e.in_index(i)))
            .collect()
    }
}
