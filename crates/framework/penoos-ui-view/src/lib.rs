//! Renderer-agnostic view runtime. It is the target of the `view!` macro.
//!
//! A view is a closure that builds the static node tree once through a [`Renderer`]. The
//! dynamic parts (text, attributes, classes) are bound to signals by effects that the macro
//! creates. Each binding updates only its own node, so there is no re-render of the tree.
//!
//! The runtime depends on no DOM. Backends such as `penoos-ui-backend-web` implement [`Renderer`],
//! and [`testing::RecordingRenderer`] implements it for host tests.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub mod block;
pub mod boundary;
pub mod directive;
mod mount;
pub mod prop;
pub mod props;
pub mod slot;
pub mod testing;

pub use block::{Branch, for_each, show, switch};
pub use boundary::boundary;
pub use directive::{Directive, NodeRef, UnsupportedCapability, use_directive};
pub use mount::on_mount;
pub use prop::{Model, Prop};
pub use props::PropsError;
pub use slot::{ScopedSlot, Slot};

/// A platform feature that a directive may need. A backend says which it supports, so a
/// directive that cannot work there is skipped instead of failing at run time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Capability {
    /// Moving keyboard focus to an element.
    Focus,
    /// Overlay layers above the page, for tooltips and popovers.
    Layers,
    /// Reading from and writing to the clipboard.
    Clipboard,
    /// A pointer device, such as a mouse or a touch screen.
    Pointer,
}

/// The scroll position and the sizes of a scrollable element, in CSS pixels. Backends that
/// report only the vertical axis leave the horizontal fields at zero.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollMetrics {
    /// How far the content is scrolled from its top edge.
    pub top: f64,
    /// The visible height of the box.
    pub client: f64,
    /// The full height of the content, including the part scrolled out of view.
    pub height: f64,
    /// How far the content is scrolled from its left edge.
    pub scroll_left: f64,
    /// The visible width of the box.
    pub client_width: f64,
    /// The full width of the content, including the part scrolled out of view.
    pub scroll_width: f64,
}

/// A file that the user picked or dropped, as the backend reports it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileInfo {
    /// The file name, such as `photo.png`.
    pub name: String,
    /// The size in bytes.
    pub size: u64,
    /// The MIME type. It is empty when the browser does not know it.
    pub mime: String,
}

/// Identifies one registered event listener, so that it can be removed again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ListenerId(pub u64);

/// Options for a listener, matching the `.prevent`, `.stop`, `.once`, and `.passive` modifiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListenerOptions {
    /// Call `preventDefault` before the handler, for example to keep a link from reloading.
    pub prevent_default: bool,
    /// Call `stopPropagation` before the handler.
    pub stop_propagation: bool,
    /// Remove the listener after it has run once.
    pub once: bool,
    /// Promise never to call `preventDefault`, so scrolling stays smooth. Excludes
    /// `prevent_default`.
    pub passive: bool,
}

/// A key press delivered to a keyboard handler. `key` uses the W3C UI Events names, such as
/// `"ArrowDown"`, `"Enter"`, `"Escape"`, or the character typed.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyEvent {
    /// The key name.
    pub key: String,
    /// Shift was held.
    pub shift: bool,
    /// Control was held.
    pub ctrl: bool,
    /// Alt was held.
    pub alt: bool,
    /// The Meta or Command key was held.
    pub meta: bool,
    /// The key belongs to an input method composition, such as Enter that confirms Japanese or
    /// Chinese text. Handlers should leave such a key alone.
    pub composing: bool,
    prevented: Cell<bool>,
}

impl KeyEvent {
    /// A key press with no modifiers.
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
            composing: false,
            prevented: Cell::new(false),
        }
    }

    /// Stops the browser's default action for this key, such as scrolling on an arrow key or
    /// inserting a newline on Enter. A handler may call it through a shared reference.
    pub fn prevent_default(&self) {
        self.prevented.set(true);
    }

    /// Whether a handler asked to stop the default action.
    pub fn is_default_prevented(&self) -> bool {
        self.prevented.get()
    }
}

/// The operations a backend must provide to build and update a view.
pub trait Renderer: 'static {
    /// Handle to a node owned by the backend.
    type Node: Clone + 'static;

    /// Creates an element with the given tag name.
    fn create_element(&mut self, tag: &str) -> Self::Node;
    /// Creates a text node.
    fn create_text(&mut self, text: &str) -> Self::Node;
    /// Replaces the text of a text node.
    fn set_text(&mut self, node: &Self::Node, text: &str);
    /// Sets an attribute on an element.
    fn set_attribute(&mut self, node: &Self::Node, name: &str, value: &str);
    /// Removes an attribute from an element. Removing one that is not set does nothing.
    fn remove_attribute(&mut self, node: &Self::Node, name: &str);
    /// Adds or removes a class on an element.
    fn set_class(&mut self, node: &Self::Node, class: &str, enabled: bool);
    /// Sets one inline style property on an element. An empty value removes the property.
    fn set_style(&mut self, node: &Self::Node, property: &str, value: &str);
    /// Returns the current value of a form control, such as text typed into an input.
    fn read_value(&self, node: &Self::Node) -> String;
    /// Sets the current value of a form control.
    fn write_value(&mut self, node: &Self::Node, value: &str);
    /// Registers a handler for an event on an element and returns its id.
    fn add_listener(
        &mut self,
        node: &Self::Node,
        event: &str,
        handler: Box<dyn FnMut()>,
    ) -> ListenerId;
    /// Registers a handler with options such as `prevent_default`.
    ///
    /// Backends without default actions ignore the options, which is what the default does.
    fn add_listener_with(
        &mut self,
        node: &Self::Node,
        event: &str,
        handler: Box<dyn FnMut()>,
        _options: ListenerOptions,
    ) -> ListenerId {
        self.add_listener(node, event, handler)
    }
    /// Moves keyboard focus to `node`. Backends without focus support ignore the call.
    fn focus(&mut self, _node: &Self::Node) {}
    /// The element that has keyboard focus, when the backend can report it.
    fn active_element(&self) -> Option<Self::Node> {
        None
    }
    /// The elements inside `node` that can take keyboard focus, in tab order.
    fn focusable_within(&self, _node: &Self::Node) -> Vec<Self::Node> {
        Vec::new()
    }
    /// Whether two handles refer to the same node. Backends that cannot tell keep the default.
    fn same_node(&self, _a: &Self::Node, _b: &Self::Node) -> bool {
        false
    }
    /// Registers a handler that receives each `keydown` with its key name.
    ///
    /// Backends that cannot report key names keep the listener registered and never call the
    /// handler. Web and test renderers deliver key events.
    fn add_key_listener(
        &mut self,
        node: &Self::Node,
        handler: Box<dyn FnMut(&KeyEvent)>,
    ) -> ListenerId {
        let _ = handler;
        self.add_listener(node, "keydown", Box::new(|| {}))
    }
    /// Removes a listener. An id that is already gone is ignored.
    fn remove_listener(&mut self, id: ListenerId);
    /// Returns whether this backend supports `capability`. The default is yes. A server renderer
    /// says no to all of them, because nothing there can focus an element or show a layer.
    fn supports(&self, _capability: Capability) -> bool {
        true
    }
    /// Appends `child` as the last child of `parent`.
    fn append_child(&mut self, parent: &Self::Node, child: &Self::Node);
    /// Inserts `child` into `parent` before `anchor`, or at the end when `anchor` is `None`.
    ///
    /// A node that already has a parent is moved, so the backend must detach it first.
    fn insert_before(
        &mut self,
        parent: &Self::Node,
        child: &Self::Node,
        anchor: Option<&Self::Node>,
    );
    /// Removes `child` from `parent`. The node stays alive so it can be reinserted.
    fn remove_child(&mut self, parent: &Self::Node, child: &Self::Node);
    /// Reads the scroll position and sizes of an element. Backends without layout keep the
    /// default, which reports zeros, so nothing overflows.
    fn scroll_metrics(&self, _node: &Self::Node) -> ScrollMetrics {
        ScrollMetrics::default()
    }
    /// Sets the scroll position of an element. The backend clamps it to the scrollable range.
    /// Backends without layout ignore the call.
    fn set_scroll_top(&mut self, _node: &Self::Node, _top: f64) {}
    /// The files chosen in a file input, read from its file list. Other nodes have none.
    fn files(&self, _node: &Self::Node) -> Vec<FileInfo> {
        Vec::new()
    }
    /// Registers a handler that receives the files dropped on `node`. The backend keeps the
    /// browser from opening a dropped file itself. Backends without drag and drop never call it.
    fn add_drop_listener(
        &mut self,
        node: &Self::Node,
        handler: Box<dyn FnMut(Vec<FileInfo>)>,
    ) -> ListenerId {
        let _ = handler;
        self.add_listener(node, "drop", Box::new(|| {}))
    }
    /// Clicks `node` as if the user had, so a file input opens its picker. Backends without
    /// events ignore the call.
    fn click(&mut self, _node: &Self::Node) {}
}

/// A renderer shared by a view and the effects that update it.
pub type Shared<R> = Rc<RefCell<R>>;

/// Creates an element through the shared renderer.
pub fn create_element<R: Renderer>(r: &Shared<R>, tag: &str) -> R::Node {
    r.borrow_mut().create_element(tag)
}

/// Creates a text node through the shared renderer.
pub fn create_text<R: Renderer>(r: &Shared<R>, text: &str) -> R::Node {
    r.borrow_mut().create_text(text)
}

/// Replaces the text of a text node through the shared renderer.
pub fn set_text<R: Renderer>(r: &Shared<R>, node: &R::Node, text: &str) {
    r.borrow_mut().set_text(node, text);
}

/// Sets an attribute through the shared renderer.
pub fn set_attribute<R: Renderer>(r: &Shared<R>, node: &R::Node, name: &str, value: &str) {
    r.borrow_mut().set_attribute(node, name, value);
}

/// Removes an attribute through the shared renderer.
pub fn remove_attribute<R: Renderer>(r: &Shared<R>, node: &R::Node, name: &str) {
    r.borrow_mut().remove_attribute(node, name);
}

/// Adds or removes a class through the shared renderer.
pub fn set_class<R: Renderer>(r: &Shared<R>, node: &R::Node, class: &str, enabled: bool) {
    r.borrow_mut().set_class(node, class, enabled);
}

/// Sets one inline style property through the shared renderer.
pub fn set_style<R: Renderer>(r: &Shared<R>, node: &R::Node, property: &str, value: &str) {
    r.borrow_mut().set_style(node, property, value);
}

/// Binds a form control's value to a `Model<String>` in both directions.
///
/// The model is written to the control whenever it changes, and each `input` event writes
/// the control's value back to the model. A write that matches the current value is skipped,
/// so typing does not move the caret.
pub fn bind_model<R: Renderer>(r: &Shared<R>, node: &R::Node, model: Model<String>) {
    {
        let r = Rc::clone(r);
        let node = node.clone();
        penoos_ui_reactive::effect(move || {
            let value = model.get();
            let mut renderer = r.borrow_mut();
            if renderer.read_value(&node) != value {
                renderer.write_value(&node, &value);
            }
        });
    }
    let r2 = Rc::clone(r);
    let node2 = node.clone();
    add_listener(
        r,
        node,
        "input",
        Box::new(move || {
            let value = r2.borrow().read_value(&node2);
            model.set(value);
        }),
    );
}

/// Registers an event handler through the shared renderer.
///
/// Inside a reactive scope the listener is removed when the scope is disposed, so a handler
/// never outlives the component that created it. Outside a scope it stays until its node is
/// removed.
pub fn add_listener<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    event: &str,
    handler: Box<dyn FnMut()>,
) {
    let id = r.borrow_mut().add_listener(node, event, handler);
    let r = Rc::clone(r);
    // `NoOwner` means there is no scope to tie the listener to, which is allowed.
    let _ = penoos_ui_reactive::on_cleanup(move || r.borrow_mut().remove_listener(id));
}

/// Registers an event handler with options. Like [`add_listener`], it is removed with the scope.
pub fn add_listener_with<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    event: &str,
    handler: Box<dyn FnMut()>,
    options: ListenerOptions,
) {
    let id = r
        .borrow_mut()
        .add_listener_with(node, event, handler, options);
    let r = Rc::clone(r);
    let _ = penoos_ui_reactive::on_cleanup(move || r.borrow_mut().remove_listener(id));
}

/// Moves keyboard focus to `node`, if the backend supports focus.
pub fn focus<R: Renderer>(r: &Shared<R>, node: &R::Node) {
    r.borrow_mut().focus(node);
}

/// The element with keyboard focus, when the backend can report it.
pub fn active_element<R: Renderer>(r: &Shared<R>) -> Option<R::Node> {
    r.borrow().active_element()
}

/// The focusable elements inside `node`, in tab order.
pub fn focusable_within<R: Renderer>(r: &Shared<R>, node: &R::Node) -> Vec<R::Node> {
    r.borrow().focusable_within(node)
}

/// Whether two handles refer to the same node.
pub fn same_node<R: Renderer>(r: &Shared<R>, a: &R::Node, b: &R::Node) -> bool {
    r.borrow().same_node(a, b)
}

/// Registers a keyboard handler that receives each key press. Like [`add_listener`], it is
/// removed with the scope.
pub fn add_key_listener<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    handler: impl FnMut(&KeyEvent) + 'static,
) {
    let id = r.borrow_mut().add_key_listener(node, Box::new(handler));
    let r = Rc::clone(r);
    let _ = penoos_ui_reactive::on_cleanup(move || r.borrow_mut().remove_listener(id));
}

/// A gesture that the host backend can recognize.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// A touch or pointer press and release with no drag.
    Tap,
    /// A long press that passed the hold threshold.
    Hold,
    /// Horizontal or vertical movement beyond the swipe threshold.
    Swipe,
    /// Repeated activation, such as pressing and holding a key or control.
    Repeat,
}

/// Registers a platform-neutral gesture listener.
///
/// `tap` uses `click`, `hold` uses `touchhold`, `swipe` uses `touchswipe`, and `repeat` uses
/// `touchrepeat`. Native and web backends map these names to their platform events.
pub fn add_gesture<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    gesture: Gesture,
    handler: Box<dyn FnMut()>,
) {
    let event = match gesture {
        Gesture::Tap => "click",
        Gesture::Hold => "touchhold",
        Gesture::Swipe => "touchswipe",
        Gesture::Repeat => "touchrepeat",
    };
    add_listener(r, node, event, handler);
}

/// Appends a child node through the shared renderer.
pub fn append_child<R: Renderer>(r: &Shared<R>, parent: &R::Node, child: &R::Node) {
    r.borrow_mut().append_child(parent, child);
}

/// Inserts a child before an anchor through the shared renderer.
pub fn insert_before<R: Renderer>(
    r: &Shared<R>,
    parent: &R::Node,
    child: &R::Node,
    anchor: Option<&R::Node>,
) {
    r.borrow_mut().insert_before(parent, child, anchor);
}

/// Removes a child through the shared renderer.
pub fn remove_child<R: Renderer>(r: &Shared<R>, parent: &R::Node, child: &R::Node) {
    r.borrow_mut().remove_child(parent, child);
}

/// Reads the scroll metrics of an element through the shared renderer.
pub fn scroll_metrics<R: Renderer>(r: &Shared<R>, node: &R::Node) -> ScrollMetrics {
    r.borrow().scroll_metrics(node)
}

/// Sets the scroll position of an element through the shared renderer.
pub fn set_scroll_top<R: Renderer>(r: &Shared<R>, node: &R::Node, top: f64) {
    r.borrow_mut().set_scroll_top(node, top);
}

/// The files chosen in a file input, through the shared renderer.
pub fn files<R: Renderer>(r: &Shared<R>, node: &R::Node) -> Vec<FileInfo> {
    r.borrow().files(node)
}

/// Registers a handler for files dropped on `node`. Like [`add_listener`], it is removed with the
/// scope.
pub fn add_drop_listener<R: Renderer>(
    r: &Shared<R>,
    node: &R::Node,
    handler: impl FnMut(Vec<FileInfo>) + 'static,
) {
    let id = r.borrow_mut().add_drop_listener(node, Box::new(handler));
    let r = Rc::clone(r);
    let _ = penoos_ui_reactive::on_cleanup(move || r.borrow_mut().remove_listener(id));
}

/// Clicks `node` through the shared renderer.
pub fn click<R: Renderer>(r: &Shared<R>, node: &R::Node) {
    r.borrow_mut().click(node);
}

/// A view that has been built by a renderer.
pub struct Mounted<R: Renderer> {
    /// The renderer that owns the nodes. Effects keep a clone of it.
    pub renderer: Shared<R>,
    /// The root node of the view.
    pub root: R::Node,
}

impl<R: Renderer> Mounted<R> {
    /// Drops the `on_mount` hooks queued while building this view, without running them.
    ///
    /// A server render calls it: mount hooks belong to the browser, and a hook left in the queue
    /// would run during a later build on the same thread.
    pub fn discard_mount_hooks(&self) {
        mount::discard_pending();
    }

    /// Runs the `on_mount` hooks queued while building this view.
    ///
    /// Call it after attaching [`Mounted::root`] to the document. Hooks that are still queued
    /// run at the end of the next build that finishes outside `mount`.
    pub fn run_mount_hooks(&self) {
        mount::run_pending();
    }
}

/// Builds a view with `renderer` and returns the mounted result.
///
/// Create the view inside a `penoos_ui_reactive::Scope` so that its effects are disposed with
/// the scope.
pub fn mount<R, F>(build: F, renderer: R) -> Mounted<R>
where
    R: Renderer,
    F: FnOnce(&Shared<R>) -> R::Node,
{
    let renderer = Rc::new(RefCell::new(renderer));
    let root = {
        let _build = mount::BuildGuard::enter(false);
        build(&renderer)
    };
    Mounted { renderer, root }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::RecordingRenderer;

    #[test]
    fn scroll_functions_read_and_set_through_the_shared_renderer() {
        let r: Shared<RecordingRenderer> = Rc::new(RefCell::new(RecordingRenderer::new()));
        let node = create_element(&r, "div");
        r.borrow_mut().set_scroll_metrics(
            node,
            ScrollMetrics {
                top: 0.0,
                client: 100.0,
                height: 300.0,
                ..ScrollMetrics::default()
            },
        );
        set_scroll_top(&r, &node, 150.0);
        assert_eq!(scroll_metrics(&r, &node).top, 150.0);
    }

    #[test]
    fn dropped_files_reach_the_drop_handler_and_a_file_input_lists_its_files() {
        let r: Shared<RecordingRenderer> = Rc::new(RefCell::new(RecordingRenderer::new()));
        let zone = create_element(&r, "div");
        let input = create_element(&r, "input");
        let photo = FileInfo {
            name: "photo.png".into(),
            size: 12,
            mime: "image/png".into(),
        };
        r.borrow_mut().set_files(input, vec![photo.clone()]);
        assert_eq!(files(&r, &input), vec![photo.clone()]);

        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        add_drop_listener(&r, &zone, move |list| sink.borrow_mut().extend(list));
        RecordingRenderer::fire_drop(&r, zone, vec![photo.clone()]);
        assert_eq!(*seen.borrow(), vec![photo]);
    }
}
