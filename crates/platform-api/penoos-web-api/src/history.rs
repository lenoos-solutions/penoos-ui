//! Session history and location: `pushState`, `replaceState`, and `popstate`.

use wasm_bindgen::JsValue;

use crate::error::WebError;
use crate::events::Listener;

/// Access to the current window's history and location.
#[derive(Debug, Clone)]
pub struct History {
    window: web_sys::Window,
}

impl History {
    /// Binds to the current window.
    pub fn current() -> Result<Self, WebError> {
        let window = web_sys::window().ok_or(WebError::Missing("window"))?;
        Ok(Self { window })
    }

    /// Returns the current path, such as `/notes/1`.
    pub fn path(&self) -> Result<String, WebError> {
        self.window.location().pathname().map_err(WebError::from_js)
    }

    /// Adds a history entry for `url` without reloading the page.
    pub fn push(&self, url: &str) -> Result<(), WebError> {
        self.raw()?
            .push_state_with_url(&JsValue::NULL, "", Some(url))
            .map_err(WebError::from_js)
    }

    /// Replaces the current history entry with `url` without reloading the page.
    pub fn replace(&self, url: &str) -> Result<(), WebError> {
        self.raw()?
            .replace_state_with_url(&JsValue::NULL, "", Some(url))
            .map_err(WebError::from_js)
    }

    /// Calls `on_pop` when the user navigates back or forward.
    pub fn on_pop(&self, mut on_pop: impl FnMut() + 'static) -> Result<Listener, WebError> {
        Listener::attach(&self.window, "popstate", move |_| on_pop())
    }

    fn raw(&self) -> Result<web_sys::History, WebError> {
        self.window.history().map_err(WebError::from_js)
    }
}
