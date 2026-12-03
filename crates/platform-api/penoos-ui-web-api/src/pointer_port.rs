//! The `Pointer` port on the document's `pointerdown`, `pointermove`, and `pointerup` events.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use penoos_ui_platform::{
    Drag, DragHandler, FocusHandler, Pointer, PointerListenerId, PointerPress, PressHandler,
};
use wasm_bindgen::JsCast;
use web_sys::{Node, PointerEvent};

use crate::events::Listener;

type Handler = Rc<RefCell<PressHandler<Node>>>;
type DragShared = Rc<RefCell<DragHandler>>;
type FocusShared = Rc<RefCell<FocusHandler<Node>>>;

/// A `Pointer` implementation with one `pointerdown` listener on the document.
///
/// Targets are DOM nodes, so [`Pointer::contains`] is `Node::contains`. The document listener is
/// added on the first `listen` call and kept until the pointer is dropped.
#[derive(Default)]
pub struct WebPointer {
    next_id: Cell<u64>,
    handlers: Rc<RefCell<Vec<(u64, Handler)>>>,
    document_listener: RefCell<Option<Listener>>,
    drag_handlers: Rc<RefCell<Vec<(u64, DragShared)>>>,
    drag_listeners: RefCell<Option<(Listener, Listener)>>,
    focus_handlers: Rc<RefCell<Vec<(u64, FocusShared)>>>,
    focus_listener: RefCell<Option<Listener>>,
}

impl WebPointer {
    /// Attaches the document `pointermove` and `pointerup` listeners that feed the drag handlers.
    /// They stay attached until the pointer is dropped.
    fn install_drag_listeners(&self) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        let attach = |event: &str, end: bool| {
            let handlers = Rc::clone(&self.drag_handlers);
            Listener::attach(&document, event, move |raw| {
                let Some(pointer) = raw.dyn_ref::<PointerEvent>() else {
                    return;
                };
                let (x, y) = (f64::from(pointer.client_x()), f64::from(pointer.client_y()));
                let drag = if end {
                    Drag::End { x, y }
                } else {
                    Drag::Move { x, y }
                };
                let snapshot: Vec<DragShared> = handlers
                    .borrow()
                    .iter()
                    .map(|(_, handler)| Rc::clone(handler))
                    .collect();
                for handler in snapshot {
                    // A handler that moves the pointer while it runs misses that one event.
                    if let Ok(mut call) = handler.try_borrow_mut() {
                        call(&drag);
                    }
                }
            })
        };
        if let (Ok(moves), Ok(ends)) = (attach("pointermove", false), attach("pointerup", true)) {
            *self.drag_listeners.borrow_mut() = Some((moves, ends));
        }
    }

    /// Attaches the document `focusin` listener that feeds the focus handlers.
    fn install_focus_listener(&self) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        let handlers = Rc::clone(&self.focus_handlers);
        let attached = Listener::attach(&document, "focusin", move |event| {
            let Some(target) = event.target().and_then(|t| t.dyn_into::<Node>().ok()) else {
                return;
            };
            let snapshot: Vec<FocusShared> = handlers
                .borrow()
                .iter()
                .map(|(_, handler)| Rc::clone(handler))
                .collect();
            for handler in snapshot {
                if let Ok(mut call) = handler.try_borrow_mut() {
                    call(&target);
                }
            }
        });
        *self.focus_listener.borrow_mut() = attached.ok();
    }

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

    fn listen_drag(&self, handler: DragHandler) -> PointerListenerId {
        if self.drag_listeners.borrow().is_none() {
            self.install_drag_listeners();
        }
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.drag_handlers
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(handler))));
        PointerListenerId(id)
    }

    fn listen_focus(&self, handler: FocusHandler<Node>) -> PointerListenerId {
        if self.focus_listener.borrow().is_none() {
            self.install_focus_listener();
        }
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        self.focus_handlers
            .borrow_mut()
            .push((id, Rc::new(RefCell::new(handler))));
        PointerListenerId(id)
    }

    fn unlisten(&self, id: PointerListenerId) {
        self.handlers
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
        self.drag_handlers
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
        self.focus_handlers
            .borrow_mut()
            .retain(|(listener, _)| *listener != id.0);
    }

    fn contains(&self, container: &Node, node: &Node) -> bool {
        container.contains(Some(node))
    }
}
