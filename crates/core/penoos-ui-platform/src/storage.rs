//! Key-value storage port. Backends map it to local storage, session storage,
//! IndexedDB, or files. Values are strings. Structured data is encoded by the caller.

use std::fmt;

/// Failure reported by a storage backend, such as a quota or a disabled store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    /// The backend has no room for the value.
    QuotaExceeded,
    /// The backend is unavailable, for example because the user disabled storage.
    Unavailable(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::QuotaExceeded => f.write_str("storage quota exceeded"),
            StorageError::Unavailable(reason) => write!(f, "storage unavailable: {reason}"),
        }
    }
}

impl std::error::Error for StorageError {}

/// A synchronous string key-value store.
pub trait KeyValueStore {
    /// Returns the value for `key`, if any.
    fn get(&self, key: &str) -> Option<String>;

    /// Stores `value` under `key`, replacing any previous value.
    fn set(&self, key: &str, value: &str) -> Result<(), StorageError>;

    /// Removes `key`. Removing a missing key is not an error.
    fn remove(&self, key: &str);

    /// Returns all keys in ascending order.
    fn keys(&self) -> Vec<String>;
}
