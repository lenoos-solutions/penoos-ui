//! [`SsrRenderer`]: builds the view into an in-memory tree and writes it as an HTML string.
//!
//! The renderer implements [`penoos_ui_view::Renderer`], so the same `view!` code that runs in the
//! browser renders on the server. Event handlers are accepted and dropped, because the server
//! has no events. Hydration attaches them in the browser.
//!
//! Everything that reaches the output is escaped or checked: text and attribute values are
//! escaped by context, attribute and tag names are validated, `on*` attributes and
//! `javascript:` URLs are refused, and the text of `<script>` and `<style>` cannot close its
//! element. A refused value is recorded in [`SsrRenderer::warnings`], not written.
//!
//! Output markers for hydration are minimal. An empty text node (the position marker of a
//! block) is written as `<!---->`, and two text nodes next to each other are separated by
//! `<!--s-->`, so the browser parses the same node boundaries the view built.

use penoos_ui_view::{Capability, ListenerId, Renderer};

use crate::escape::{
    RAW_TEXT_ELEMENTS, VOID_ELEMENTS, escape_attr, escape_text, is_dangerous_url, is_url_attr,
    is_valid_attr_name, is_valid_tag,
};

/// Handle to a node in an [`SsrRenderer`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SsrNode(usize);

enum Kind {
    Element {
        tag: String,
        attrs: Vec<(String, String)>,
        classes: Vec<String>,
        styles: Vec<(String, String)>,
    },
    Text(String),
}

struct Node {
    kind: Kind,
    parent: Option<usize>,
    children: Vec<usize>,
}

/// Renders a view to HTML.
#[derive(Default)]
pub struct SsrRenderer {
    nodes: Vec<Node>,
    listeners: Vec<ListenerId>,
    next_listener: u64,
    warnings: Vec<String>,
}

impl SsrRenderer {
    /// An empty renderer.
    pub fn new() -> Self {
        Self::default()
    }

    /// What was refused while building, such as an `on*` attribute or a `javascript:` URL.
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// The number of event handlers that were accepted and dropped.
    pub fn listener_count(&self) -> usize {
        self.listeners.len()
    }

    /// Writes `node` and everything under it as HTML.
    pub fn to_html(&self, node: SsrNode) -> String {
        let mut out = String::new();
        // `Open` writes a node and queues its children, and `Close` writes an end tag.
        enum Step {
            Open(usize, bool),
            Close(String),
        }
        let mut stack = vec![Step::Open(node.0, false)];
        while let Some(step) = stack.pop() {
            match step {
                Step::Close(tag) => {
                    out.push_str("</");
                    out.push_str(&tag);
                    out.push('>');
                }
                Step::Open(index, after_text) => match &self.nodes[index].kind {
                    Kind::Text(text) => {
                        if after_text {
                            out.push_str("<!--s-->");
                        }
                        if text.is_empty() {
                            out.push_str("<!---->");
                        } else {
                            out.push_str(&escape_text(text));
                        }
                    }
                    Kind::Element { tag, .. } => {
                        self.open_tag(index, &mut out);
                        if VOID_ELEMENTS.contains(&tag.as_str()) {
                            continue;
                        }
                        stack.push(Step::Close(tag.clone()));
                        if RAW_TEXT_ELEMENTS.contains(&tag.as_str()) {
                            out.push_str(&self.raw_text(index));
                            continue;
                        }
                        let children = &self.nodes[index].children;
                        let mut previous_text = vec![false; children.len()];
                        for (i, child) in children.iter().enumerate() {
                            previous_text[i] = i > 0
                                && matches!(self.nodes[children[i - 1]].kind, Kind::Text(_))
                                && matches!(self.nodes[*child].kind, Kind::Text(_));
                        }
                        for (i, child) in children.iter().enumerate().rev() {
                            stack.push(Step::Open(*child, previous_text[i]));
                        }
                    }
                },
            }
        }
        out
    }

    fn open_tag(&self, index: usize, out: &mut String) {
        let Kind::Element {
            tag,
            attrs,
            classes,
            styles,
        } = &self.nodes[index].kind
        else {
            return;
        };
        out.push('<');
        out.push_str(tag);
        let mut class_tokens: Vec<&str> = attrs
            .iter()
            .filter(|(name, _)| name == "class")
            .flat_map(|(_, value)| value.split_whitespace())
            .collect();
        for class in classes {
            if !class_tokens.contains(&class.as_str()) {
                class_tokens.push(class);
            }
        }
        if !class_tokens.is_empty() {
            out.push_str(" class=\"");
            out.push_str(&escape_attr(&class_tokens.join(" ")));
            out.push('"');
        }
        for (name, value) in attrs.iter().filter(|(name, _)| name != "class") {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            out.push_str(&escape_attr(value));
            out.push('"');
        }
        if !styles.is_empty() {
            let css: Vec<String> = styles.iter().map(|(p, v)| format!("{p}:{v}")).collect();
            out.push_str(" style=\"");
            out.push_str(&escape_attr(&css.join(";")));
            out.push('"');
        }
        out.push('>');
    }

    /// The text of a `<script>` or `<style>`, or nothing when it could close the element.
    fn raw_text(&self, index: usize) -> String {
        let mut text = String::new();
        for child in &self.nodes[index].children {
            if let Kind::Text(t) = &self.nodes[*child].kind {
                text.push_str(t);
            }
        }
        let lower = text.to_ascii_lowercase();
        if lower.contains("</") || lower.contains("<!--") {
            return String::new();
        }
        text
    }

    fn push(&mut self, kind: Kind) -> SsrNode {
        self.nodes.push(Node {
            kind,
            parent: None,
            children: Vec::new(),
        });
        SsrNode(self.nodes.len() - 1)
    }

    fn detach(&mut self, child: usize) {
        if let Some(parent) = self.nodes[child].parent.take() {
            self.nodes[parent].children.retain(|c| *c != child);
        }
    }

    fn refuse(&mut self, message: String) {
        self.warnings.push(message);
    }
}

impl Renderer for SsrRenderer {
    type Node = SsrNode;

    fn create_element(&mut self, tag: &str) -> SsrNode {
        let tag = if is_valid_tag(tag) {
            tag.to_ascii_lowercase()
        } else {
            self.refuse(format!("invalid tag name `{tag}` was replaced by `div`"));
            "div".to_owned()
        };
        self.push(Kind::Element {
            tag,
            attrs: Vec::new(),
            classes: Vec::new(),
            styles: Vec::new(),
        })
    }

    fn create_text(&mut self, text: &str) -> SsrNode {
        self.push(Kind::Text(text.to_owned()))
    }

    fn set_text(&mut self, node: &SsrNode, text: &str) {
        if let Kind::Text(current) = &mut self.nodes[node.0].kind {
            *current = text.to_owned();
        }
    }

    fn set_attribute(&mut self, node: &SsrNode, name: &str, value: &str) {
        if !is_valid_attr_name(name) {
            self.refuse(format!("attribute `{name}` is not allowed"));
            return;
        }
        if is_url_attr(name) && is_dangerous_url(value) {
            self.refuse(format!("`{name}` has a script URL and was dropped"));
            return;
        }
        let name = name.to_ascii_lowercase();
        if let Kind::Element { attrs, .. } = &mut self.nodes[node.0].kind {
            match attrs.iter_mut().find(|(n, _)| *n == name) {
                Some((_, current)) => *current = value.to_owned(),
                None => attrs.push((name, value.to_owned())),
            }
        }
    }

    fn remove_attribute(&mut self, node: &SsrNode, name: &str) {
        let name = name.to_ascii_lowercase();
        if let Kind::Element { attrs, .. } = &mut self.nodes[node.0].kind {
            attrs.retain(|(n, _)| *n != name);
        }
    }

    fn set_class(&mut self, node: &SsrNode, class: &str, enabled: bool) {
        if let Kind::Element { classes, .. } = &mut self.nodes[node.0].kind {
            classes.retain(|c| c != class);
            if enabled {
                classes.push(class.to_owned());
            }
        }
    }

    fn set_style(&mut self, node: &SsrNode, property: &str, value: &str) {
        let property_ok = !property.is_empty()
            && property
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-');
        let lower = value.to_ascii_lowercase();
        let value_ok = !value.contains([';', '{', '}', '<', '>', '\\'])
            && !lower.contains("/*")
            && !lower.contains("expression(")
            && !lower.contains("javascript:");
        if !property_ok || !value_ok {
            self.refuse(format!("style `{property}` was refused"));
            return;
        }
        if let Kind::Element { styles, .. } = &mut self.nodes[node.0].kind {
            styles.retain(|(p, _)| p != property);
            if !value.is_empty() {
                styles.push((property.to_owned(), value.to_owned()));
            }
        }
    }

    fn read_value(&self, node: &SsrNode) -> String {
        match &self.nodes[node.0].kind {
            Kind::Element { attrs, .. } => attrs
                .iter()
                .find(|(n, _)| n == "value")
                .map(|(_, v)| v.clone())
                .unwrap_or_default(),
            Kind::Text(_) => String::new(),
        }
    }

    fn write_value(&mut self, node: &SsrNode, value: &str) {
        self.set_attribute(node, "value", value);
    }

    fn add_listener(
        &mut self,
        _node: &SsrNode,
        _event: &str,
        _handler: Box<dyn FnMut()>,
    ) -> ListenerId {
        let id = ListenerId(self.next_listener);
        self.next_listener += 1;
        self.listeners.push(id);
        id
    }

    /// The server cannot focus an element, show a layer, or read a clipboard, so directives that
    /// need those are skipped during a server render.
    fn supports(&self, _capability: Capability) -> bool {
        false
    }

    fn remove_listener(&mut self, id: ListenerId) {
        self.listeners.retain(|l| *l != id);
    }

    fn append_child(&mut self, parent: &SsrNode, child: &SsrNode) {
        self.insert_before(parent, child, None);
    }

    fn insert_before(&mut self, parent: &SsrNode, child: &SsrNode, anchor: Option<&SsrNode>) {
        self.detach(child.0);
        let siblings = &mut self.nodes[parent.0].children;
        let index = anchor
            .and_then(|a| siblings.iter().position(|s| *s == a.0))
            .unwrap_or(siblings.len());
        siblings.insert(index, child.0);
        self.nodes[child.0].parent = Some(parent.0);
    }

    fn remove_child(&mut self, parent: &SsrNode, child: &SsrNode) {
        if self.nodes[child.0].parent == Some(parent.0) {
            self.detach(child.0);
        }
    }
}
