//! `matchMedia` as a [`MediaSource`], for `use_media_query` and the responsive providers.

use js_sys::Function;
use penoos_ui_providers::{MediaSource, Unsubscribe};
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{EventTarget, MediaQueryList};

/// A [`MediaSource`] backed by the browser's `matchMedia`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WebMedia;

fn list(query: &str) -> Option<MediaQueryList> {
    web_sys::window()?.match_media(query).ok().flatten()
}

impl MediaSource for WebMedia {
    fn matches(&self, query: &str) -> bool {
        list(query).is_some_and(|l| l.matches())
    }

    fn listen(&self, query: &str, mut on_change: Box<dyn FnMut(bool)>) -> Unsubscribe {
        let Some(list) = list(query) else {
            return Box::new(|| {});
        };
        let reader = list.clone();
        let closure: Closure<dyn FnMut()> = Closure::new(move || on_change(reader.matches()));
        let target: &EventTarget = list.as_ref();
        let _ = target.add_event_listener_with_callback(
            "change",
            closure.as_ref().unchecked_ref::<Function>(),
        );
        let target = list.clone();
        Box::new(move || {
            let target: &EventTarget = target.as_ref();
            let _ = target.remove_event_listener_with_callback(
                "change",
                closure.as_ref().unchecked_ref::<Function>(),
            );
            drop(closure);
        })
    }
}
