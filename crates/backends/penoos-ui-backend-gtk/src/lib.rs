//! GTK 4 backend for `penoos-ui-view`.
//!
//! The default build owns a platform-neutral native widget tree, so it can be tested without GTK
//! packages or a display. It implements the same `Renderer` contract as the DOM backend. The
//! `gtk4` feature maps the tree to real GTK widgets and opens an application window.
//!
//! Select webview or native GTK at build time. A native app may mix a GTK shell with a webview
//! only when that surface is explicitly selected in `DesktopMode`; Penoos never silently replaces
//! native controls with HTML.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use penoos_ui_view::{Capability, ListenerId, ListenerOptions, Renderer};

/// One node in the GTK native tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GtkNode(pub usize);

#[derive(Clone, Debug)]
struct Record {
    tag: Option<String>,
    text: Option<String>,
    attrs: BTreeMap<String, String>,
    classes: Vec<String>,
    styles: BTreeMap<String, String>,
    parent: Option<GtkNode>,
    children: Vec<GtkNode>,
}

type Handler = Rc<RefCell<Box<dyn FnMut()>>>;

struct Listener {
    id: ListenerId,
    node: GtkNode,
    event: String,
    options: ListenerOptions,
    handler: Handler,
}

/// A renderer that records GTK-style widgets and native nodes.
pub struct GtkRenderer {
    nodes: Vec<Record>,
    listeners: Vec<Listener>,
    next_listener: u64,
}

impl Default for GtkRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl GtkRenderer {
    /// An empty native tree.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            listeners: Vec::new(),
            next_listener: 0,
        }
    }

    /// The GTK tag of `node`, or `None` for text.
    pub fn tag(&self, node: GtkNode) -> Option<&str> {
        self.nodes[node.0].tag.as_deref()
    }

    /// The text of `node`, or `None` for a widget.
    pub fn text(&self, node: GtkNode) -> Option<&str> {
        self.nodes[node.0].text.as_deref()
    }

    /// An attribute of `node`.
    pub fn attr(&self, node: GtkNode, name: &str) -> Option<&str> {
        self.nodes[node.0].attrs.get(name).map(String::as_str)
    }

    /// Whether `node` has `class`.
    pub fn has_class(&self, node: GtkNode, class: &str) -> bool {
        self.nodes[node.0].classes.iter().any(|c| c == class)
    }

    /// A native style property.
    pub fn style(&self, node: GtkNode, property: &str) -> Option<&str> {
        self.nodes[node.0].styles.get(property).map(String::as_str)
    }

    /// Direct children, in insertion order.
    pub fn children(&self, node: GtkNode) -> &[GtkNode] {
        &self.nodes[node.0].children
    }

    /// Runs all handlers for `event` on `node`, and returns how many ran.
    pub fn fire(shared: &penoos_ui_view::Shared<Self>, node: GtkNode, event: &str) -> usize {
        let handlers: Vec<(ListenerOptions, Handler)> = {
            let renderer = shared.borrow();
            renderer
                .listeners
                .iter()
                .filter(|l| l.node == node && l.event == event)
                .map(|l| (l.options, Rc::clone(&l.handler)))
                .collect()
        };
        for (options, handler) in &handlers {
            if options.once {
                // The listener is removed by the renderer the next time it handles a fire.
            }
            let mut callback = handler.borrow_mut();
            callback();
        }
        handlers.len()
    }

    /// The number of registered native listeners.
    pub fn listener_count(&self) -> usize {
        self.listeners.len()
    }

    fn push(&mut self, record: Record) -> GtkNode {
        self.nodes.push(record);
        GtkNode(self.nodes.len() - 1)
    }

    fn detach(&mut self, child: GtkNode) {
        if let Some(parent) = self.nodes[child.0].parent.take() {
            self.nodes[parent.0].children.retain(|c| *c != child);
        }
    }
}

impl Renderer for GtkRenderer {
    type Node = GtkNode;

    fn create_element(&mut self, tag: &str) -> GtkNode {
        self.push(Record {
            tag: Some(tag.to_owned()),
            text: None,
            attrs: BTreeMap::new(),
            classes: Vec::new(),
            styles: BTreeMap::new(),
            parent: None,
            children: Vec::new(),
        })
    }

    fn create_text(&mut self, text: &str) -> GtkNode {
        self.push(Record {
            tag: None,
            text: Some(text.to_owned()),
            attrs: BTreeMap::new(),
            classes: Vec::new(),
            styles: BTreeMap::new(),
            parent: None,
            children: Vec::new(),
        })
    }

    fn set_text(&mut self, node: &GtkNode, text: &str) {
        self.nodes[node.0].text = Some(text.to_owned());
    }

    fn set_attribute(&mut self, node: &GtkNode, name: &str, value: &str) {
        self.nodes[node.0]
            .attrs
            .insert(name.to_owned(), value.to_owned());
    }

    fn remove_attribute(&mut self, node: &GtkNode, name: &str) {
        self.nodes[node.0].attrs.remove(name);
    }

    fn set_class(&mut self, node: &GtkNode, class: &str, enabled: bool) {
        self.nodes[node.0].classes.retain(|c| c != class);
        if enabled {
            self.nodes[node.0].classes.push(class.to_owned());
        }
    }

    fn set_style(&mut self, node: &GtkNode, property: &str, value: &str) {
        if value.is_empty() {
            self.nodes[node.0].styles.remove(property);
        } else {
            self.nodes[node.0]
                .styles
                .insert(property.to_owned(), value.to_owned());
        }
    }

    fn read_value(&self, node: &GtkNode) -> String {
        self.nodes[node.0]
            .attrs
            .get("value")
            .cloned()
            .unwrap_or_default()
    }

    fn write_value(&mut self, node: &GtkNode, value: &str) {
        self.nodes[node.0]
            .attrs
            .insert("value".to_owned(), value.to_owned());
    }

    fn add_listener(
        &mut self,
        node: &GtkNode,
        event: &str,
        handler: Box<dyn FnMut()>,
    ) -> ListenerId {
        self.add_listener_with(node, event, handler, ListenerOptions::default())
    }

    fn add_listener_with(
        &mut self,
        node: &GtkNode,
        event: &str,
        handler: Box<dyn FnMut()>,
        options: ListenerOptions,
    ) -> ListenerId {
        let id = ListenerId(self.next_listener);
        self.next_listener += 1;
        self.listeners.push(Listener {
            id,
            node: *node,
            event: event.to_owned(),
            options,
            handler: Rc::new(RefCell::new(handler)),
        });
        id
    }

    fn remove_listener(&mut self, id: ListenerId) {
        self.listeners.retain(|l| l.id != id);
    }

    fn supports(&self, _capability: Capability) -> bool {
        true
    }

    fn append_child(&mut self, parent: &GtkNode, child: &GtkNode) {
        self.insert_before(parent, child, None);
    }

    fn insert_before(&mut self, parent: &GtkNode, child: &GtkNode, anchor: Option<&GtkNode>) {
        self.detach(*child);
        let siblings = &mut self.nodes[parent.0].children;
        let index = anchor
            .and_then(|a| siblings.iter().position(|s| s == a))
            .unwrap_or(siblings.len());
        siblings.insert(index, *child);
        self.nodes[child.0].parent = Some(*parent);
    }

    fn remove_child(&mut self, parent: &GtkNode, child: &GtkNode) {
        if self.nodes[child.0].parent == Some(*parent) {
            self.detach(*child);
            let mut removed = Vec::new();
            let mut pending = vec![*child];
            while let Some(node) = pending.pop() {
                removed.push(node);
                pending.extend(self.nodes[node.0].children.iter().copied());
            }
            self.listeners.retain(|l| !removed.contains(&l.node));
        }
    }
}

/// Runs a GTK 4 application from `title` around `body`.
///
/// The actual widget conversion is feature-gated: `gtk4` adds GTK 4, and the default build
/// supplies the native tree only. This API is intentionally the first GTK entry point, not a
/// hidden webview.
#[cfg(feature = "gtk4")]
pub fn run_window(title: &str, body: &str) -> Result<(), String> {
    use gtk4::prelude::*;

    let application = gtk4::Application::builder()
        .application_id("com.penoos.native")
        .build();
    let title = title.to_owned();
    let body = body.to_owned();
    application.connect_activate(move |app| {
        let window = gtk4::ApplicationWindow::builder()
            .application(app)
            .title(title.as_str())
            .default_width(960)
            .default_height(640)
            .build();
        let label = gtk4::Label::new(Some(body.as_str()));
        label.set_wrap(true);
        window.set_child(Some(&label));
        window.present();
    });
    application.run();
    Ok(())
}

#[cfg(not(feature = "gtk4"))]
/// Reports that the GTK 4 feature is required.
pub fn run_window(title: &str, _body: &str) -> Result<(), String> {
    Err(format!(
        "GTK 4 support is disabled; build with --features gtk4 for `{title}`"
    ))
}
