//! A client-side counter that renders through the DOM backend.
//!
//! The view is built once with `view!`. Clicking the button updates only the
//! text binding. The element nodes are never rebuilt.
#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;

use penoos_ui_backend_web::WebRenderer;
use penoos_ui_macros::view;
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Mounted, mount};
use wasm_bindgen::prelude::*;
use web_sys::Element;

thread_local! {
    // Keeps the app alive for the page lifetime. Dropping it would drop the click
    // listeners that the DOM still calls.
    static APP: RefCell<Option<Mounted<WebRenderer>>> = const { RefCell::new(None) };
}

/// Mounts the counter into `host` and returns the mounted view.
///
/// Keep the returned value alive while the page uses it. Dropping it releases the
/// click listener.
pub fn mount_counter(host: &Element) -> Mounted<WebRenderer> {
    let count = Signal::new(0);
    let mounted = mount(
        view! {
            <button on:click={move || count.update(|c| *c += 1)}>
                {count.get()}
            </button>
        },
        WebRenderer::new().expect("a browser document is available"),
    );
    host.append_child(&mounted.root.clone())
        .expect("host accepts the counter button");
    mounted
}

/// Browser entry point. It mounts the counter into `document.body`.
#[wasm_bindgen(start)]
pub fn start() {
    let document = web_sys::window()
        .and_then(|w| w.document())
        .expect("a browser document is available");
    let body = document.body().expect("the document has a body");
    let mounted = mount_counter(&body);
    APP.with(|app| *app.borrow_mut() = Some(mounted));
}
