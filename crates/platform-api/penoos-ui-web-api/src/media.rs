//! CSS media queries, such as `prefers-color-scheme` and `prefers-reduced-motion`.

use crate::error::WebError;
use crate::events::Listener;

/// A live media query. Use it to follow the user's theme or motion preferences.
#[derive(Debug, Clone)]
pub struct MediaQuery {
    list: web_sys::MediaQueryList,
}

impl MediaQuery {
    /// Compiles a media query such as `(prefers-color-scheme: dark)`.
    pub fn new(query: &str) -> Result<Self, WebError> {
        let window = web_sys::window().ok_or(WebError::Missing("window"))?;
        let list = window
            .match_media(query)
            .map_err(WebError::from_js)?
            .ok_or(WebError::Missing("matchMedia"))?;
        Ok(Self { list })
    }

    /// Returns whether the query matches right now.
    pub fn matches(&self) -> bool {
        self.list.matches()
    }

    /// Calls `on_change` with the new match state whenever it flips.
    pub fn on_change(
        &self,
        mut on_change: impl FnMut(bool) + 'static,
    ) -> Result<Listener, WebError> {
        let list = self.list.clone();
        Listener::attach(&self.list, "change", move |_| on_change(list.matches()))
    }
}
