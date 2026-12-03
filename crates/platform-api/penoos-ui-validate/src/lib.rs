//! Schema-based validation shared by client and server.
//!
//! Rules collect every problem instead of stopping at the first one. Results
//! are addressed by path and rendered as a tree that mirrors the data.
//!
//! ```
//! use penoos_ui_json::{parse, Segment};
//! use penoos_ui_validate::{integer, string, Schema};
//!
//! let schema = Schema::new()
//!     .required("email", string().email())
//!     .optional("age", integer().range(18..=120));
//! let input = parse(r#"{"email":"nope","age":5}"#).unwrap();
//! let errors = schema.validate(&input).unwrap_err();
//! assert_eq!(errors.len(), 2);
//! assert_eq!(errors.at(&[Segment::Field("age".into())])[0].code, "VAL-RANGE");
//! ```

mod errors;
mod rule;
mod schema;

pub use errors::{FieldError, ValidationErrors};
pub use penoos_ui_json::Segment;
pub use rule::{
    ArrayRule, BooleanRule, CustomRule, IntegerRule, Issue, Rule, RuleKind, StringRule, array,
    boolean, custom, integer, string,
};
pub use schema::{FieldSpec, Schema};
