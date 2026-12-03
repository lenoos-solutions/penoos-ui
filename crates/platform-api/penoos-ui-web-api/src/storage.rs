use penoos_ui_platform::{KeyValueStore, StorageError};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::DomException;

/// [`KeyValueStore`] over `localStorage` or `sessionStorage`.
#[derive(Debug, Clone)]
pub struct WebStorage {
    inner: web_sys::Storage,
}

impl WebStorage {
    /// Opens `localStorage`, which persists across sessions.
    pub fn local() -> Result<Self, StorageError> {
        let window = web_sys::window().ok_or_else(no_window)?;
        Self::from_lookup(window.local_storage())
    }

    /// Opens `sessionStorage`, which is scoped to the current tab.
    pub fn session() -> Result<Self, StorageError> {
        let window = web_sys::window().ok_or_else(no_window)?;
        Self::from_lookup(window.session_storage())
    }

    fn from_lookup(
        lookup: Result<Option<web_sys::Storage>, JsValue>,
    ) -> Result<Self, StorageError> {
        match lookup {
            Ok(Some(inner)) => Ok(Self { inner }),
            Ok(None) => Err(StorageError::Unavailable("storage is not present".into())),
            Err(error) => Err(StorageError::Unavailable(describe(&error))),
        }
    }
}

impl KeyValueStore for WebStorage {
    fn get(&self, key: &str) -> Option<String> {
        self.inner.get_item(key).ok().flatten()
    }

    fn set(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.inner.set_item(key, value).map_err(|error| {
            if is_quota_error(&error) {
                StorageError::QuotaExceeded
            } else {
                StorageError::Unavailable(describe(&error))
            }
        })
    }

    fn remove(&self, key: &str) {
        // The port cannot report a failed removal, and a missing key is already the goal.
        let _ = self.inner.remove_item(key);
    }

    fn keys(&self) -> Vec<String> {
        let length = self.inner.length().unwrap_or(0);
        (0..length)
            .filter_map(|index| self.inner.key(index).ok().flatten())
            .collect()
    }
}

fn no_window() -> StorageError {
    StorageError::Unavailable("no window".into())
}

/// Browsers report quota failures as a `DOMException` with one of these names.
fn is_quota_error(error: &JsValue) -> bool {
    error.dyn_ref::<DomException>().is_some_and(|exception| {
        matches!(
            exception.name().as_str(),
            "QuotaExceededError" | "NS_ERROR_DOM_QUOTA_REACHED"
        )
    })
}

fn describe(error: &JsValue) -> String {
    error
        .dyn_ref::<DomException>()
        .map(|exception| exception.message())
        .or_else(|| error.as_string())
        .unwrap_or_else(|| "unknown storage error".into())
}
