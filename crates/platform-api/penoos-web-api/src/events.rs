//! Event listeners that remove themselves when dropped.

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Event, EventTarget};

use crate::error::WebError;

/// A registered event listener. Dropping it removes the listener, so no callback runs after its owner is gone.
pub struct Listener {
    target: EventTarget,
    event: String,
    callback: Closure<dyn FnMut(Event)>,
}

impl Listener {
    /// Adds `handler` for `event` on `target`.
    ///
    /// # Errors
    ///
    /// Returns [`WebError::Js`] when the browser rejects the registration.
    pub fn attach<T: AsRef<EventTarget>>(
        target: &T,
        event: &str,
        handler: impl FnMut(Event) + 'static,
    ) -> Result<Self, WebError> {
        let target = target.as_ref().clone();
        let callback = Closure::<dyn FnMut(Event)>::new(handler);
        target
            .add_event_listener_with_callback(event, callback.as_ref().unchecked_ref())
            .map_err(WebError::from_js)?;
        Ok(Self {
            target,
            event: event.to_owned(),
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        // The listener may already be gone from the target, and removing it again is harmless.
        let _ = self.target.remove_event_listener_with_callback(
            &self.event,
            self.callback.as_ref().unchecked_ref(),
        );
    }
}
