//! Conversion from Rust types into the JSON value model.

use crate::value::Value;
use crate::write::{to_json_string, EncodeError};

/// Converts a Rust value into a [`Value`].
pub trait Encode {
    /// Builds the JSON representation of `self`.
    fn encode(&self) -> Value;
}

/// Encodes `value` directly to compact JSON text.
pub fn encode_json<T: Encode + ?Sized>(value: &T) -> Result<String, EncodeError> {
    to_json_string(&value.encode())
}

impl Encode for Value {
    fn encode(&self) -> Value {
        self.clone()
    }
}

impl Encode for bool {
    fn encode(&self) -> Value {
        Value::Bool(*self)
    }
}

impl Encode for f64 {
    fn encode(&self) -> Value {
        Value::Number(*self)
    }
}

// Integers above 2^53 lose precision as JSON numbers. Send such values as strings.
impl Encode for i64 {
    #[allow(clippy::cast_precision_loss)]
    fn encode(&self) -> Value {
        Value::Number(*self as f64)
    }
}

impl Encode for str {
    fn encode(&self) -> Value {
        Value::String(self.to_owned())
    }
}

impl Encode for String {
    fn encode(&self) -> Value {
        Value::String(self.clone())
    }
}

impl<T: Encode + ?Sized> Encode for &T {
    fn encode(&self) -> Value {
        (**self).encode()
    }
}

impl<T: Encode> Encode for Option<T> {
    fn encode(&self) -> Value {
        match self {
            Some(value) => value.encode(),
            None => Value::Null,
        }
    }
}

impl<T: Encode> Encode for Vec<T> {
    fn encode(&self) -> Value {
        Value::Array(self.iter().map(|item| item.encode()).collect())
    }
}
