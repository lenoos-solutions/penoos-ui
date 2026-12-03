//! A searchable catalog of every penoos-ui component, with a live variant demo for each one.
//!
//! The catalog ([`catalog`]) lists the components in one place, [`search`] filters and sorts
//! them, and [`demos`] renders each component with several variants. The browser page is in
//! `page`. Everything except the page runs on the host, so the tests check the catalog and
//! every demo without a browser.
#![warn(missing_docs)]

pub mod catalog;
pub mod demos;
pub mod search;

#[cfg(target_arch = "wasm32")]
pub mod page;

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;

    use wasm_bindgen::prelude::*;

    use crate::page::{GalleryHandle, mount_gallery};

    thread_local! {
        // Keeps the gallery alive for the page lifetime. Dropping it disposes the search effect.
        static APP: RefCell<Option<GalleryHandle>> = const { RefCell::new(None) };
    }

    /// Browser entry point. It builds the gallery inside `#app`, or inside `body` when there is none.
    /// Anything already in `#app` (the loading message) is removed first.
    #[wasm_bindgen(start)]
    pub fn start() {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .expect("a browser document is available");
        let host: web_sys::Node = match document.get_element_by_id("app") {
            Some(app) => {
                app.set_text_content(None);
                app.into()
            }
            None => document.body().expect("the document has a body").into(),
        };
        let handle = mount_gallery(&host);
        APP.with(|app| *app.borrow_mut() = Some(handle));
    }
}
