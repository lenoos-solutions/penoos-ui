//! Browser history for `penoos-ui-router`: `pushState`, `replaceState`, and `popstate`.
//!
//! The browser cannot say which URL lies one step back, so [`BrowserHistory`] mirrors the
//! entries the router has pushed in a `MemoryHistory`. Entries from before the page loaded are
//! unknown to the mirror, so going back past them is left to the browser.

use js_sys::Function;
use penoos_ui_router::{History, Location, MemoryHistory, Router};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{EventTarget, Window};

/// A [`History`] backed by the window's session history.
pub struct BrowserHistory {
    window: Window,
    mirror: MemoryHistory,
}

/// The current URL of the window as `path?query#hash`.
fn current_url(window: &Window) -> String {
    let location = window.location();
    let part = |value: Result<String, JsValue>| value.unwrap_or_default();
    format!(
        "{}{}{}",
        part(location.pathname()),
        part(location.search()),
        part(location.hash())
    )
}

impl BrowserHistory {
    /// Binds to the current window, or `None` without one.
    pub fn new() -> Option<Self> {
        let window = web_sys::window()?;
        let mirror = MemoryHistory::new(&current_url(&window));
        Some(Self { window, mirror })
    }

    fn raw(&self) -> web_sys::History {
        self.window
            .history()
            .expect("the window has a history object")
    }
}

impl History for BrowserHistory {
    fn current(&self) -> String {
        self.mirror.current()
    }

    fn push(&mut self, url: &str) {
        self.mirror.push(url);
        let _ = self
            .raw()
            .push_state_with_url(&JsValue::NULL, "", Some(url));
    }

    fn replace(&mut self, url: &str) {
        self.mirror.replace(url);
        let _ = self
            .raw()
            .replace_state_with_url(&JsValue::NULL, "", Some(url));
    }

    fn peek(&self, delta: i32) -> Option<String> {
        self.mirror.peek(delta)
    }

    fn go(&mut self, delta: i32) {
        self.mirror.go(delta);
        let _ = self.raw().go_with_delta(delta);
    }

    fn sync_external(&mut self, url: &str) -> i32 {
        self.mirror.sync_external(url)
    }
}

/// Keeps a `popstate` listener alive and removes it on drop.
pub struct PopListener {
    window: Window,
    closure: Closure<dyn FnMut()>,
}

impl Drop for PopListener {
    fn drop(&mut self) {
        let target: &EventTarget = self.window.as_ref();
        let function: &Function = self.closure.as_ref().unchecked_ref();
        let _ = target.remove_event_listener_with_callback("popstate", function);
    }
}

/// Sends the browser's back and forward moves to `router`.
///
/// A `popstate` for the location the router already shows is ignored, because the router's own
/// `go` raises one too.
pub fn follow_popstate<M: Clone + 'static>(router: &Router<M>) -> Option<PopListener> {
    let window = web_sys::window()?;
    let router = router.clone();
    let reader = window.clone();
    let closure: Closure<dyn FnMut()> = Closure::new(move || {
        let url = current_url(&reader);
        let shown = router.signal().with(|c| c.location.clone());
        if Location::parse(&url) != shown {
            router.handle_external(&url);
        }
    });
    let target: &EventTarget = window.as_ref();
    target
        .add_event_listener_with_callback("popstate", closure.as_ref().unchecked_ref::<Function>())
        .ok()?;
    Some(PopListener { window, closure })
}
