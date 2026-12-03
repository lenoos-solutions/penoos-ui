//! An in-memory [`Renderer`] that records the tree, so tests can inspect what a view built.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::{
    Capability, FileInfo, KeyEvent, ListenerId, ListenerOptions, Renderer, ScrollMetrics, Shared,
};

/// Handle to a node in a [`RecordingRenderer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordedNode(usize);

type Handler = Rc<RefCell<Box<dyn FnMut()>>>;
type KeyHandler = Rc<RefCell<Box<dyn FnMut(&KeyEvent)>>>;
type DropHandler = Rc<RefCell<Box<dyn FnMut(Vec<FileInfo>)>>>;

#[derive(Default)]
struct Record {
    tag: Option<String>,
    text: Option<String>,
    attrs: BTreeMap<String, String>,
    classes: BTreeSet<String>,
    styles: BTreeMap<String, String>,
    parent: Option<RecordedNode>,
    children: Vec<RecordedNode>,
    listeners: Vec<(ListenerId, String, Handler)>,
    options: Vec<(ListenerId, ListenerOptions)>,
    scroll: ScrollMetrics,
    files: Vec<FileInfo>,
}

/// Records every node a view creates and lets tests read or trigger them.
#[derive(Default)]
pub struct RecordingRenderer {
    nodes: Vec<Record>,
    next_listener: u64,
    unsupported: Vec<Capability>,
    key_handlers: Vec<(ListenerId, RecordedNode, KeyHandler)>,
    drop_handlers: Vec<(ListenerId, RecordedNode, DropHandler)>,
    focused: Option<RecordedNode>,
}

impl RecordingRenderer {
    /// Creates an empty recorder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a recorder that does not support `capability`, to test how a directive copes.
    #[must_use]
    pub fn without(mut self, capability: Capability) -> Self {
        self.unsupported.push(capability);
        self
    }

    /// Returns the tag of an element, or `None` for a text node.
    pub fn tag(&self, node: RecordedNode) -> Option<&str> {
        self.nodes[node.0].tag.as_deref()
    }

    /// Returns the text of a text node, or `None` for an element.
    pub fn text(&self, node: RecordedNode) -> Option<&str> {
        self.nodes[node.0].text.as_deref()
    }

    /// Returns an attribute value, if set.
    pub fn attr(&self, node: RecordedNode, name: &str) -> Option<&str> {
        self.nodes[node.0].attrs.get(name).map(String::as_str)
    }

    /// Returns whether the class is currently set.
    pub fn has_class(&self, node: RecordedNode, class: &str) -> bool {
        self.nodes[node.0].classes.contains(class)
    }

    /// Returns the options of the first listener for `event` on `node`, if there is one.
    pub fn listener_options(&self, node: RecordedNode, event: &str) -> Option<ListenerOptions> {
        let record = &self.nodes[node.0];
        let (id, _, _) = record.listeners.iter().find(|(_, name, _)| name == event)?;
        record
            .options
            .iter()
            .find(|(listener, _)| listener == id)
            .map(|(_, options)| *options)
    }

    /// Returns an inline style property value, if set.
    pub fn style(&self, node: RecordedNode, property: &str) -> Option<&str> {
        self.nodes[node.0].styles.get(property).map(String::as_str)
    }

    /// Sets the scroll metrics that a test reads back through [`Renderer::scroll_metrics`], as a
    /// browser layout would report them. The horizontal fields are set the same way.
    pub fn set_scroll_metrics(&mut self, node: RecordedNode, metrics: ScrollMetrics) {
        self.nodes[node.0].scroll = metrics;
    }

    /// Sets the files that a test reads back through [`Renderer::files`], as a file input's list
    /// would hold them.
    pub fn set_files(&mut self, node: RecordedNode, files: Vec<FileInfo>) {
        self.nodes[node.0].files = files;
    }

    /// Runs the drop handlers on `node` with `files`, and returns how many ran.
    pub fn fire_drop(shared: &Shared<Self>, node: RecordedNode, files: Vec<FileInfo>) -> usize {
        let handlers: Vec<DropHandler> = {
            let renderer = shared.borrow();
            renderer
                .drop_handlers
                .iter()
                .filter(|(_, target, _)| *target == node)
                .map(|(_, _, handler)| Rc::clone(handler))
                .collect()
        };
        for handler in &handlers {
            (handler.borrow_mut())(files.clone());
        }
        handlers.len()
    }

    /// Returns the children in insertion order.
    pub fn children(&self, node: RecordedNode) -> &[RecordedNode] {
        &self.nodes[node.0].children
    }

    /// Returns whether a Tab press can reach the element: an enabled control, a link with
    /// `href`, or any element with a `tabindex` other than `-1`.
    fn is_focusable(&self, node: RecordedNode) -> bool {
        if self.tag(node).is_none() || self.attr(node, "disabled").is_some() {
            return false;
        }
        match self.attr(node, "tabindex") {
            Some(index) => index != "-1",
            None => match self.tag(node) {
                Some("a") => self.attr(node, "href").is_some(),
                Some("button" | "input" | "select" | "textarea") => true,
                _ => false,
            },
        }
    }

    fn collect_focusable(&self, node: RecordedNode, found: &mut Vec<RecordedNode>) {
        for &child in self.children(node) {
            if self.is_focusable(child) {
                found.push(child);
            }
            self.collect_focusable(child, found);
        }
    }

    /// Returns how many listeners are registered across all nodes.
    pub fn listener_count(&self) -> usize {
        self.nodes.iter().map(|n| n.listeners.len()).sum()
    }

    /// Runs the listeners for `event` on `node`.
    ///
    /// Takes the shared handle and releases the borrow before any handler runs,
    /// so handlers may update the renderer themselves.
    pub fn fire(shared: &Shared<Self>, node: RecordedNode, event: &str) -> usize {
        let handlers: Vec<Handler> = {
            let renderer = shared.borrow();
            renderer.nodes[node.0]
                .listeners
                .iter()
                .filter(|(_, name, _)| name == event)
                .map(|(_, _, handler)| Rc::clone(handler))
                .collect()
        };
        for handler in &handlers {
            let mut callback = handler.borrow_mut();
            callback();
        }
        handlers.len()
    }

    /// The node that last received focus, if any.
    pub fn focused(&self) -> Option<RecordedNode> {
        self.focused
    }

    /// Runs the key handlers on `node` with a key press named `key`, and returns how many ran.
    pub fn fire_key(shared: &Shared<Self>, node: RecordedNode, key: &str) -> usize {
        Self::fire_key_event(shared, node, &KeyEvent::new(key))
    }

    /// Runs the key handlers on `node` with `event`, and returns how many ran.
    pub fn fire_key_event(shared: &Shared<Self>, node: RecordedNode, event: &KeyEvent) -> usize {
        let handlers: Vec<KeyHandler> = {
            let renderer = shared.borrow();
            renderer
                .key_handlers
                .iter()
                .filter(|(_, target, _)| *target == node)
                .map(|(_, _, handler)| Rc::clone(handler))
                .collect()
        };
        for handler in &handlers {
            (handler.borrow_mut())(event);
        }
        handlers.len()
    }

    fn push(&mut self, record: Record) -> RecordedNode {
        self.nodes.push(record);
        RecordedNode(self.nodes.len() - 1)
    }
}

impl Renderer for RecordingRenderer {
    type Node = RecordedNode;

    fn create_element(&mut self, tag: &str) -> RecordedNode {
        self.push(Record {
            tag: Some(tag.to_owned()),
            ..Record::default()
        })
    }

    fn create_text(&mut self, text: &str) -> RecordedNode {
        self.push(Record {
            text: Some(text.to_owned()),
            ..Record::default()
        })
    }

    fn set_text(&mut self, node: &RecordedNode, text: &str) {
        self.nodes[node.0].text = Some(text.to_owned());
    }

    fn set_attribute(&mut self, node: &RecordedNode, name: &str, value: &str) {
        self.nodes[node.0]
            .attrs
            .insert(name.to_owned(), value.to_owned());
    }

    fn remove_attribute(&mut self, node: &RecordedNode, name: &str) {
        self.nodes[node.0].attrs.remove(name);
    }

    fn set_class(&mut self, node: &RecordedNode, class: &str, enabled: bool) {
        let classes = &mut self.nodes[node.0].classes;
        if enabled {
            classes.insert(class.to_owned());
        } else {
            classes.remove(class);
        }
    }

    fn set_style(&mut self, node: &RecordedNode, property: &str, value: &str) {
        let styles = &mut self.nodes[node.0].styles;
        if value.is_empty() {
            styles.remove(property);
        } else {
            styles.insert(property.to_owned(), value.to_owned());
        }
    }

    fn read_value(&self, node: &RecordedNode) -> String {
        self.nodes[node.0]
            .attrs
            .get("value")
            .cloned()
            .unwrap_or_default()
    }

    fn write_value(&mut self, node: &RecordedNode, value: &str) {
        self.nodes[node.0]
            .attrs
            .insert("value".to_owned(), value.to_owned());
    }

    fn add_listener(
        &mut self,
        node: &RecordedNode,
        event: &str,
        handler: Box<dyn FnMut()>,
    ) -> ListenerId {
        let id = ListenerId(self.next_listener);
        self.next_listener += 1;
        self.nodes[node.0]
            .listeners
            .push((id, event.to_owned(), Rc::new(RefCell::new(handler))));
        id
    }

    fn add_listener_with(
        &mut self,
        node: &RecordedNode,
        event: &str,
        handler: Box<dyn FnMut()>,
        options: ListenerOptions,
    ) -> ListenerId {
        let id = self.add_listener(node, event, handler);
        self.nodes[node.0].options.push((id, options));
        id
    }

    fn add_key_listener(
        &mut self,
        node: &RecordedNode,
        handler: Box<dyn FnMut(&KeyEvent)>,
    ) -> ListenerId {
        let id = ListenerId(self.next_listener);
        self.next_listener += 1;
        self.key_handlers
            .push((id, *node, Rc::new(RefCell::new(handler))));
        id
    }

    fn supports(&self, capability: Capability) -> bool {
        !self.unsupported.contains(&capability)
    }

    fn focus(&mut self, node: &RecordedNode) {
        self.focused = Some(*node);
    }

    fn active_element(&self) -> Option<RecordedNode> {
        self.focused
    }

    fn focusable_within(&self, node: &RecordedNode) -> Vec<RecordedNode> {
        let mut found = Vec::new();
        self.collect_focusable(*node, &mut found);
        found
    }

    fn same_node(&self, a: &RecordedNode, b: &RecordedNode) -> bool {
        a == b
    }

    fn remove_listener(&mut self, id: ListenerId) {
        for node in &mut self.nodes {
            node.listeners.retain(|(listener, _, _)| *listener != id);
        }
        self.key_handlers.retain(|(listener, _, _)| *listener != id);
        self.drop_handlers
            .retain(|(listener, _, _)| *listener != id);
    }

    fn files(&self, node: &RecordedNode) -> Vec<FileInfo> {
        self.nodes[node.0].files.clone()
    }

    fn add_drop_listener(
        &mut self,
        node: &RecordedNode,
        handler: Box<dyn FnMut(Vec<FileInfo>)>,
    ) -> ListenerId {
        let id = ListenerId(self.next_listener);
        self.next_listener += 1;
        self.drop_handlers
            .push((id, *node, Rc::new(RefCell::new(handler))));
        id
    }

    fn scroll_metrics(&self, node: &RecordedNode) -> ScrollMetrics {
        self.nodes[node.0].scroll
    }

    /// Clamps the position to the scrollable range, as a browser does.
    fn set_scroll_top(&mut self, node: &RecordedNode, top: f64) {
        let scroll = &mut self.nodes[node.0].scroll;
        let max = (scroll.height - scroll.client).max(0.0);
        scroll.top = top.clamp(0.0, max);
    }

    fn append_child(&mut self, parent: &RecordedNode, child: &RecordedNode) {
        self.insert_before(parent, child, None);
    }

    fn insert_before(
        &mut self,
        parent: &RecordedNode,
        child: &RecordedNode,
        anchor: Option<&RecordedNode>,
    ) {
        self.detach(child);
        let siblings = &mut self.nodes[parent.0].children;
        let index = anchor
            .and_then(|a| siblings.iter().position(|s| s == a))
            .unwrap_or(siblings.len());
        siblings.insert(index, *child);
        self.nodes[child.0].parent = Some(*parent);
    }

    fn remove_child(&mut self, parent: &RecordedNode, child: &RecordedNode) {
        if self.nodes[child.0].parent == Some(*parent) {
            self.detach(child);
        }
    }
}

impl RecordingRenderer {
    /// Removes `child` from its current parent, if it has one.
    fn detach(&mut self, child: &RecordedNode) {
        if let Some(old) = self.nodes[child.0].parent.take() {
            self.nodes[old.0].children.retain(|c| c != child);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_position_is_clamped_to_the_scrollable_range() {
        let mut r = RecordingRenderer::new();
        let node = r.create_element("div");
        r.set_scroll_metrics(
            node,
            ScrollMetrics {
                top: 0.0,
                client: 100.0,
                height: 500.0,
                ..ScrollMetrics::default()
            },
        );
        r.set_scroll_top(&node, 900.0);
        assert_eq!(r.scroll_metrics(&node).top, 400.0);
        r.set_scroll_top(&node, -5.0);
        assert_eq!(r.scroll_metrics(&node).top, 0.0);
    }

    #[test]
    fn content_that_fits_cannot_scroll() {
        let mut r = RecordingRenderer::new();
        let node = r.create_element("div");
        r.set_scroll_metrics(
            node,
            ScrollMetrics {
                top: 0.0,
                client: 300.0,
                height: 120.0,
                ..ScrollMetrics::default()
            },
        );
        r.set_scroll_top(&node, 50.0);
        assert_eq!(r.scroll_metrics(&node).top, 0.0);
    }
}
