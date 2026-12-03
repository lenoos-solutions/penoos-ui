//! Error type shared by the browser adapters.

use std::fmt;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::DomException;

/// Errors from browser APIs that have no more specific type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebError {
    /// A browser object the call needs is absent, such as `window` or `indexedDB`.
    Missing(&'static str),
    /// A browser call threw or rejected. The message comes from the JavaScript value.
    Js(String),
}

impl WebError {
    pub(crate) fn from_js(value: JsValue) -> Self {
        Self::Js(describe(&value))
    }
}

impl fmt::Display for WebError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(what) => write!(f, "browser API is not available: {what}"),
            Self::Js(message) => write!(f, "browser call failed: {message}"),
        }
    }
}

impl std::error::Error for WebError {}

pub(crate) fn describe(value: &JsValue) -> String {
    value
        .dyn_ref::<DomException>()
        .map(DomException::message)
        .or_else(|| value.as_string())
        .unwrap_or_else(|| format!("{value:?}"))
}
