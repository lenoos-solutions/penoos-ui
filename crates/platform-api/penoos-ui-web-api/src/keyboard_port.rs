//! The `Keyboard` port on the document's `keydown` event.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_platform::{KeyListenerId, KeyPress, Keyboard};
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

use crate::events::Listener;

type Handler = Rc<RefCell<Box<dyn FnMut(&KeyPress)>>>;

/// A `Keyboard` implementation with one `keydown` listener on the document.
///
/// The document listener is added on the first `listen` call and kept until the keyboard is
/// dropped. Each handler is a separate entry, so removing one does not free a closure that is
/// running.
#[derive(Default)]
pub struct WebKeyboard {
    next_id: Cell<u64>,
    handlers: Rc<RefCell<Vec<(u64, Handler)>>>,
    document_listener: RefCell<Option<Listener>>,
}

impl WebKeyboard {
    /// Creates a keyboard with no listeners.
    pub fn new() -> Self {
        Self::default()
    }

    fn install_document_listener(&self) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        let handlers = Rc::clone(&self.handlers);
        let attached = Listener::attach(&document, "keydown", move |event| {
            let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                return;
            };
            let press = KeyPress {
                key: key.key(),
                shift: key.shift_key(),
                ctrl: key.ctrl_key(),
                alt: key.alt_key(),
                meta: key.meta_key(),
                composing: key.is_composing(),
            };
            let snapshot: Vec<Handler> = handlers
                .borrow()
                .iter()
                .map(|(_, handler)| Rc::clone(handler))
                .collect();
            for handler in snapshot {
                // A handler that presses a key while it runs is skipped for that press.
                if let Ok(mut call) = handler.try_borrow_mut() {
                    call(&press);
                }
            }
        });
        *self.document_listener.borrow_mut() = attached.ok();
    }
}

impl Keyboard for WebKeyboard {
    fn listen(&self, handler: Box<dyn FnMut(&KeyPress)>) -> KeyListenerId {
        if self.document_listener.borrow().is_none() {
            self.install_document_listener();
        }
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.handlers
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(handler))));
        KeyListenerId(id)
    }

    fn unlisten(&self, id: KeyListenerId) {
        self.handlers
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
    }
}
