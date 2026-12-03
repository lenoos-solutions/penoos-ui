//! Strict JSON for Penoos UI: a value model, a bounded parser, a writer, and
//! path-aware encode and decode traits.
//!
//! The crate has no dependencies. Parsing enforces depth and size limits,
//! rejects duplicate keys, and rejects unpaired surrogates, so untrusted input
//! cannot panic or exhaust memory.
//!
//! ```
//! use penoos_ui_json::{parse, to_json_string, Value};
//!
//! let value = parse(r#"{"name":"penoos","tags":["ui"]}"#).unwrap();
//! assert_eq!(value.get("name").and_then(Value::as_str), Some("penoos"));
//! assert_eq!(to_json_string(&value).unwrap(), r#"{"name":"penoos","tags":["ui"]}"#);
//! ```

mod decode;
mod encode;
mod parse;
mod value;
mod write;

pub use decode::{Decode, DecodeError, Segment};
pub use encode::{Encode, encode_json};
pub use parse::{ParseError, ParseErrorKind, ParseOptions, parse, parse_with};
pub use value::Value;
pub use write::{EncodeError, to_json_string};
