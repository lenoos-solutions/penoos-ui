//! Catalogs: the messages of one locale and namespace, read from TOML.
//!
//! ```toml
//! "posts.delete.confirm" = "Delete {title}?"
//! "posts.count" = "{count, plural, one {# post} other {# posts}}"
//!
//! [account]
//! welcome = "Welcome back, {name}."   # the key is `account.welcome`
//! ```
//!
//! Every value must be a string and must parse as a message. Errors name the key.

use std::collections::BTreeMap;
use std::fmt;

use penoos_ui_toml::{Value, parse};

use crate::message::{Message, MessageError};

/// A catalog entry that did not load.
#[derive(Clone, Debug, PartialEq)]
pub enum CatalogError {
    /// The TOML is malformed.
    Syntax(String),
    /// A value is not a string.
    NotAString(String),
    /// A key has characters other than letters, digits, `.`, `-`, and `_`.
    BadKey(String),
    /// A message does not parse.
    Message {
        /// The key.
        key: String,
        /// The parse error.
        error: MessageError,
    },
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(e) => write!(f, "catalog: {e}"),
            Self::NotAString(key) => write!(f, "`{key}` must be a string"),
            Self::BadKey(key) => write!(f, "`{key}` is not a valid message key"),
            Self::Message { key, error } => write!(f, "`{key}`: {error}"),
        }
    }
}

impl std::error::Error for CatalogError {}

/// The messages of one locale and namespace.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Catalog {
    messages: BTreeMap<String, Message>,
}

impl Catalog {
    /// An empty catalog.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads a catalog from TOML text.
    ///
    /// # Errors
    ///
    /// Returns the first [`CatalogError`].
    pub fn from_toml(source: &str) -> Result<Self, CatalogError> {
        let entries = parse(source).map_err(|e| CatalogError::Syntax(e.to_string()))?;
        let mut catalog = Self::new();
        for (key, value) in entries {
            let Value::String(text) = value else {
                return Err(CatalogError::NotAString(key));
            };
            catalog.insert(&key, &text)?;
        }
        Ok(catalog)
    }

    /// Adds one message.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogError::BadKey`] for a bad key and [`CatalogError::Message`] when `text`
    /// does not parse.
    pub fn insert(&mut self, key: &str, text: &str) -> Result<(), CatalogError> {
        let valid = !key.is_empty()
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
        if !valid {
            return Err(CatalogError::BadKey(key.to_owned()));
        }
        let message = Message::parse(text).map_err(|error| CatalogError::Message {
            key: key.to_owned(),
            error,
        })?;
        self.messages.insert(key.to_owned(), message);
        Ok(())
    }

    /// Adds every message of `other`. A key that is in both takes the value from `other`.
    pub fn extend(&mut self, other: Catalog) {
        self.messages.extend(other.messages);
    }

    /// The message for `key`.
    pub fn get(&self, key: &str) -> Option<&Message> {
        self.messages.get(key)
    }

    /// The keys, in order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.messages.keys().map(String::as_str)
    }

    /// The number of messages.
    pub fn len(&self) -> usize {
        self.messages.len()
    }

    /// Returns true when there are no messages.
    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }
}

/// Rust source with one constant per key of `catalog`, so code refers to keys by name and a typo
/// is a compile error. `posts.delete.confirm` becomes `POSTS_DELETE_CONFIRM`.
pub fn typed_keys(catalog: &Catalog) -> String {
    let mut out =
        String::from("//! Message keys of the default locale. Generated: do not edit.\n\n");
    for key in catalog.keys() {
        let name: String = key
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_uppercase()
                } else {
                    '_'
                }
            })
            .collect();
        out.push_str(&format!(
            "/// `{key}`\npub const {name}: &str = \"{key}\";\n"
        ));
    }
    out
}
