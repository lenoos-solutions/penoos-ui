//! The `Pointer` port on the document's `pointerdown` event.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_platform::{Pointer, PointerListenerId, PointerPress, PressHandler};
use wasm_bindgen::JsCast;
use web_sys::{Node, PointerEvent};

use crate::events::Listener;

type Handler = Rc<RefCell<PressHandler<Node>>>;

/// A `Pointer` implementation with one `pointerdown` listener on the document.
///
/// Targets are DOM nodes, so [`Pointer::contains`] is `Node::contains`. The document listener is
/// added on the first `listen` call and kept until the pointer is dropped.
#[derive(Default)]
pub struct WebPointer {
    next_id: Cell<u64>,
    handlers: Rc<RefCell<Vec<(u64, Handler)>>>,
    document_listener: RefCell<Option<Listener>>,
}

impl WebPointer {
    /// Creates a pointer with no listeners.
    pub fn new() -> Self {
        Self::default()
    }

    fn install_document_listener(&self) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        let handlers = Rc::clone(&self.handlers);
        let attached = Listener::attach(&document, "pointerdown", move |event| {
            let Some(press) = event.dyn_ref::<PointerEvent>() else {
                return;
            };
            let Some(target) = event.target().and_then(|t| t.dyn_into::<Node>().ok()) else {
                return;
            };
            let press = PointerPress {
                x: f64::from(press.client_x()),
                y: f64::from(press.client_y()),
                target,
            };
            let snapshot: Vec<Handler> = handlers
                .borrow()
                .iter()
                .map(|(_, handler)| Rc::clone(handler))
                .collect();
            for handler in snapshot {
                // A handler that presses while it runs is skipped for that press.
                if let Ok(mut call) = handler.try_borrow_mut() {
                    call(&press);
                }
            }
        });
        *self.document_listener.borrow_mut() = attached.ok();
    }
}

impl Pointer for WebPointer {
    type Target = Node;

    fn listen(&self, handler: PressHandler<Node>) -> PointerListenerId {
        if self.document_listener.borrow().is_none() {
            self.install_document_listener();
        }
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.handlers
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(handler))));
        PointerListenerId(id)
    }

    fn unlisten(&self, id: PointerListenerId) {
        self.handlers
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
    }

    fn contains(&self, container: &Node, node: &Node) -> bool {
        container.contains(Some(node))
    }
}
