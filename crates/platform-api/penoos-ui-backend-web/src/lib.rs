//! DOM backend for `penoos-ui-view`.
//!
//! `WebRenderer` implements `Renderer` over `web-sys`, so the output of `view!` and the
//! blocks (`show`, `switch`, `for_each`) run in the browser with fine-grained updates. The
//! crate compiles to nothing outside `wasm32`.
//!
//! Event handlers take no arguments. That keeps the `Renderer` trait portable to native
//! backends. Event payloads will be added through a web-only API in a later step.
//!
//! The renderer owns the event closures. Keep the `penoos_ui_view::Mounted` value alive while
//! its nodes are in the page, otherwise a listener that fires after the drop will fail.
#![cfg(target_arch = "wasm32")]

mod history;
mod hydrate;
mod media;

pub use history::{BrowserHistory, PopListener, follow_popstate};
pub use hydrate::{Hydrated, Mismatch, Mode, View, hydrate, read_data};
pub use media::WebMedia;

use js_sys::{Function, Reflect};
use penoos_ui_view::{FileInfo, KeyEvent, ListenerId, ListenerOptions, Renderer, ScrollMetrics};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    AddEventListenerOptions, Document, Element, Event, EventTarget, HtmlElement, HtmlInputElement,
    HtmlSelectElement, HtmlTextAreaElement, KeyboardEvent, Node,
};

/// Elements a Tab press can reach. Disabled controls and `tabindex="-1"` are left out, as in the
/// test renderer.
const FOCUSABLE_SELECTOR: &str = "a[href]:not([tabindex='-1']), \
    button:not([disabled]):not([tabindex='-1']), \
    input:not([disabled]):not([type=hidden]):not([tabindex='-1']), \
    select:not([disabled]):not([tabindex='-1']), \
    textarea:not([disabled]):not([tabindex='-1']), \
    [tabindex]:not([tabindex='-1'])";

/// An event listener that the renderer keeps alive until its target leaves the page.
struct Listener {
    id: ListenerId,
    target: Node,
    event: String,
    closure: Closure<dyn FnMut(Event)>,
}

/// A [`Renderer`] that builds nodes in a browser document.
pub struct WebRenderer {
    document: Document,
    listeners: Vec<Listener>,
    next_listener: u64,
}

impl WebRenderer {
    /// Returns a renderer for the current document, or `None` when there is no window or
    /// document (for example in a worker).
    pub fn new() -> Option<Self> {
        let document = web_sys::window()?.document()?;
        Some(Self {
            document,
            listeners: Vec::new(),
            next_listener: 0,
        })
    }

    /// The number of event listeners this renderer keeps alive.
    pub fn listener_count(&self) -> usize {
        self.listeners.len()
    }

    /// Removes the listeners of every target inside `removed`, including `removed` itself.
    fn drop_listeners_within(&mut self, removed: &Node) {
        self.listeners.retain(|listener| {
            if !removed.contains(Some(&listener.target)) {
                return true;
            }
            let target: &EventTarget = listener.target.unchecked_ref();
            let function: &Function = listener.closure.as_ref().unchecked_ref();
            let _ = target.remove_event_listener_with_callback(&listener.event, function);
            false
        });
    }
}

fn element(node: &Node) -> &Element {
    node.dyn_ref::<Element>()
        .expect("attributes and classes apply only to element nodes")
}

/// Reads a `FileList`-like value (an array of `File`s) into file infos. A missing or
/// non-list value gives no files.
fn file_infos(list: &JsValue) -> Vec<FileInfo> {
    let length = Reflect::get(list, &"length".into())
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0) as u32;
    (0..length)
        .filter_map(|index| Reflect::get_u32(list, index).ok())
        .map(|file| FileInfo {
            name: string_prop(&file, "name"),
            size: Reflect::get(&file, &"size".into())
                .ok()
                .and_then(|value| value.as_f64())
                .unwrap_or(0.0) as u64,
            mime: string_prop(&file, "type"),
        })
        .collect()
}

fn string_prop(value: &JsValue, name: &str) -> String {
    Reflect::get(value, &name.into())
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_default()
}

impl WebRenderer {
    /// Attaches `handler` to `event` on `node`. The closure is kept until the listener is removed.
    fn register(
        &mut self,
        node: &Node,
        event: &str,
        options: ListenerOptions,
        mut handler: Box<dyn FnMut(&Event)>,
    ) -> ListenerId {
        assert!(
            !(options.passive && options.prevent_default),
            "a passive listener cannot prevent the default action"
        );
        let id = ListenerId(self.next_listener);
        self.next_listener += 1;
        let target: &EventTarget = node.unchecked_ref();
        let closure: Closure<dyn FnMut(Event)> = Closure::new(move |e: Event| {
            if options.prevent_default {
                e.prevent_default();
            }
            if options.stop_propagation {
                e.stop_propagation();
            }
            handler(&e);
        });
        let add = AddEventListenerOptions::new();
        add.set_once(options.once);
        add.set_passive(options.passive);
        target
            .add_event_listener_with_callback_and_add_event_listener_options(
                event,
                closure.as_ref().unchecked_ref::<Function>(),
                &add,
            )
            .expect("add_event_listener: event name is valid");
        self.listeners.push(Listener {
            id,
            target: node.clone(),
            event: event.to_owned(),
            closure,
        });
        id
    }
}

impl Renderer for WebRenderer {
    type Node = Node;

    fn create_element(&mut self, tag: &str) -> Node {
        self.document
            .create_element(tag)
            .expect("create_element: tag name is valid")
            .into()
    }

    fn create_text(&mut self, text: &str) -> Node {
        self.document.create_text_node(text).into()
    }

    fn set_text(&mut self, node: &Node, text: &str) {
        node.set_node_value(Some(text));
    }

    fn set_attribute(&mut self, node: &Node, name: &str, value: &str) {
        element(node)
            .set_attribute(name, value)
            .expect("set_attribute: attribute name is valid");
    }

    fn remove_attribute(&mut self, node: &Node, name: &str) {
        element(node)
            .remove_attribute(name)
            .expect("remove_attribute: attribute name is valid");
    }

    fn set_class(&mut self, node: &Node, class: &str, enabled: bool) {
        let list = element(node).class_list();
        let result = if enabled {
            list.add_1(class)
        } else {
            list.remove_1(class)
        };
        result.expect("set_class: class name has no whitespace");
    }

    fn set_style(&mut self, node: &Node, property: &str, value: &str) {
        let style = node
            .dyn_ref::<HtmlElement>()
            .expect("styles apply only to HTML elements")
            .style();
        let result = if value.is_empty() {
            style.remove_property(property).map(|_| ())
        } else {
            style.set_property(property, value)
        };
        result.expect("set_style: property name is valid");
    }

    fn read_value(&self, node: &Node) -> String {
        if let Some(input) = node.dyn_ref::<HtmlInputElement>() {
            input.value()
        } else if let Some(area) = node.dyn_ref::<HtmlTextAreaElement>() {
            area.value()
        } else if let Some(select) = node.dyn_ref::<HtmlSelectElement>() {
            select.value()
        } else {
            String::new()
        }
    }

    fn write_value(&mut self, node: &Node, value: &str) {
        if let Some(input) = node.dyn_ref::<HtmlInputElement>() {
            input.set_value(value);
        } else if let Some(area) = node.dyn_ref::<HtmlTextAreaElement>() {
            area.set_value(value);
        } else if let Some(select) = node.dyn_ref::<HtmlSelectElement>() {
            select.set_value(value);
        }
    }

    fn add_listener(&mut self, node: &Node, event: &str, handler: Box<dyn FnMut()>) -> ListenerId {
        self.add_listener_with(node, event, handler, ListenerOptions::default())
    }

    fn add_listener_with(
        &mut self,
        node: &Node,
        event: &str,
        handler: Box<dyn FnMut()>,
        options: ListenerOptions,
    ) -> ListenerId {
        let mut handler = handler;
        self.register(node, event, options, Box::new(move |_: &Event| handler()))
    }

    fn focus(&mut self, node: &Node) {
        if let Some(element) = node.dyn_ref::<HtmlElement>() {
            let _ = element.focus();
        }
    }

    fn active_element(&self) -> Option<Node> {
        self.document
            .active_element()
            .map(|element| element.unchecked_into::<Node>())
    }

    fn focusable_within(&self, node: &Node) -> Vec<Node> {
        let Some(element) = node.dyn_ref::<Element>() else {
            return Vec::new();
        };
        let Ok(list) = element.query_selector_all(FOCUSABLE_SELECTOR) else {
            return Vec::new();
        };
        (0..list.length()).filter_map(|i| list.item(i)).collect()
    }

    fn same_node(&self, a: &Node, b: &Node) -> bool {
        a.is_same_node(Some(b))
    }

    fn add_key_listener(&mut self, node: &Node, handler: Box<dyn FnMut(&KeyEvent)>) -> ListenerId {
        let mut handler = handler;
        self.register(
            node,
            "keydown",
            ListenerOptions::default(),
            Box::new(move |event: &Event| {
                if let Some(key) = event.dyn_ref::<KeyboardEvent>() {
                    let mut pressed = KeyEvent::new(&key.key());
                    pressed.shift = key.shift_key();
                    pressed.ctrl = key.ctrl_key();
                    pressed.alt = key.alt_key();
                    pressed.meta = key.meta_key();
                    pressed.composing = key.is_composing();
                    handler(&pressed);
                    if pressed.is_default_prevented() {
                        event.prevent_default();
                    }
                }
            }),
        )
    }

    fn remove_listener(&mut self, id: ListenerId) {
        self.listeners.retain(|listener| {
            if listener.id != id {
                return true;
            }
            let target: &EventTarget = listener.target.unchecked_ref();
            let function: &Function = listener.closure.as_ref().unchecked_ref();
            let _ = target.remove_event_listener_with_callback(&listener.event, function);
            false
        });
    }

    fn scroll_metrics(&self, node: &Node) -> ScrollMetrics {
        let element = element(node);
        ScrollMetrics {
            top: f64::from(element.scroll_top()),
            client: f64::from(element.client_height()),
            height: f64::from(element.scroll_height()),
            scroll_left: f64::from(element.scroll_left()),
            client_width: f64::from(element.client_width()),
            scroll_width: f64::from(element.scroll_width()),
        }
    }

    fn set_scroll_top(&mut self, node: &Node, top: f64) {
        element(node).set_scroll_top(top.round() as i32);
    }

    /// The files of a file input, read from its `files` FileList. `web-sys` gates the FileList
    /// type behind extra features, so the list is read through `js_sys`.
    fn files(&self, node: &Node) -> Vec<FileInfo> {
        let Some(input) = node.dyn_ref::<HtmlInputElement>() else {
            return Vec::new();
        };
        let list: &JsValue = input.as_ref();
        file_infos(&Reflect::get(list, &"files".into()).unwrap_or(JsValue::UNDEFINED))
    }

    fn add_drop_listener(
        &mut self,
        node: &Node,
        handler: Box<dyn FnMut(Vec<FileInfo>)>,
    ) -> ListenerId {
        let mut handler = handler;
        self.register(
            node,
            "drop",
            ListenerOptions {
                prevent_default: true,
                ..ListenerOptions::default()
            },
            Box::new(move |event: &Event| {
                let event: &JsValue = event.as_ref();
                let transfer =
                    Reflect::get(event, &"dataTransfer".into()).unwrap_or(JsValue::UNDEFINED);
                handler(file_infos(
                    &Reflect::get(&transfer, &"files".into()).unwrap_or(JsValue::UNDEFINED),
                ));
            }),
        )
    }

    fn click(&mut self, node: &Node) {
        if let Some(element) = node.dyn_ref::<HtmlElement>() {
            element.click();
        }
    }

    fn append_child(&mut self, parent: &Node, child: &Node) {
        parent
            .append_child(child)
            .expect("append_child: hierarchy is valid");
    }

    /// `insertBefore` moves a node that already has a parent, so no explicit detach is needed.
    fn insert_before(&mut self, parent: &Node, child: &Node, anchor: Option<&Node>) {
        parent
            .insert_before(child, anchor)
            .expect("insert_before: hierarchy is valid");
    }

    /// Detaches `child` and drops the listeners of its subtree, so no closure outlives its node.
    fn remove_child(&mut self, parent: &Node, child: &Node) {
        parent
            .remove_child(child)
            .expect("remove_child: child belongs to parent");
        self.drop_listeners_within(child);
    }
}
