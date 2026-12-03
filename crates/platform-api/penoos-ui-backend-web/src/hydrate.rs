//! Hydration: take over the server-rendered page without refetching its data.
//!
//! [`hydrate`] renders the view to HTML with `penoos-ui-ssr`, in the browser, and compares that to
//! the DOM the server sent. When they match, it builds the interactive view with
//! [`WebRenderer`] and swaps it in for the server nodes, so the page does not change on screen
//! and the view's listeners and effects start. When they differ, the mismatch policy applies:
//! in [`Mode::Dev`] nothing is touched and the first difference is reported with its DOM path,
//! and in [`Mode::Production`] the client view replaces the server nodes and a warning goes to
//! the console.
//!
//! The swap rebuilds the nodes instead of reusing the server's, which keeps the renderer
//! contract simple (a view can create its nodes in any order). Because the trees are equal, the
//! rebuild is invisible. Loader data that the server embedded is read with [`read_data`].

use penoos_ui_json::{Value, parse};
use penoos_ui_ssr::{DATA_ID, render_to_string};
use penoos_ui_view::{Mounted, Renderer, Shared, mount};
use wasm_bindgen::JsValue;
use web_sys::{Element, Node};

use crate::WebRenderer;

/// A view that can be built by any renderer, so one definition serves the server and the browser.
pub trait View {
    /// Builds the view's nodes and returns the root.
    fn build<R: Renderer>(&self, r: &Shared<R>) -> R::Node;
}

/// What to do when the server DOM and the client view differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Report the first difference and leave the page as the server sent it.
    Dev,
    /// Replace the server nodes with the client view and log a warning.
    Production,
}

/// Where the server DOM and the client view first differ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mismatch {
    /// The DOM path, such as `div#app > p:nth-child(1) > #text`.
    pub path: String,
    /// What the server sent at that path.
    pub server: String,
    /// What the client view produced at that path.
    pub client: String,
}

/// The result of a hydration.
pub struct Hydrated {
    /// The interactive view. Keep it alive while the page uses it.
    pub mounted: Mounted<WebRenderer>,
    /// `Some` when the client view replaced a server DOM that differed (production mode).
    pub mismatch: Option<Mismatch>,
}

/// Hydrates `container`, the element that holds the server HTML.
///
/// # Errors
///
/// Returns the [`Mismatch`] in [`Mode::Dev`] when the server DOM and the client view differ.
pub fn hydrate<V: View>(container: &Element, view: &V, mode: Mode) -> Result<Hydrated, Mismatch> {
    let client_html = render_to_string(|r| view.build(r)).html;
    let document = container
        .owner_document()
        .expect("an element belongs to a document");
    let expected = document
        .create_element("div")
        .expect("create_element: div is valid");
    expected.set_inner_html(&client_html);

    let mismatch = first_difference(container, &expected, "div#app");
    if let Some(found) = &mismatch {
        if mode == Mode::Dev {
            return Err(found.clone());
        }
        web_sys::console::warn_1(&JsValue::from_str(&format!(
            "hydration mismatch at {}: server `{}`, client `{}`; rendering on the client",
            found.path, found.server, found.client
        )));
    }

    let mounted = mount(
        |r| view.build(r),
        WebRenderer::new().expect("a browser document is available"),
    );
    container.set_text_content(None);
    container
        .append_child(&mounted.root)
        .expect("the container accepts the view root");
    mounted.run_mount_hooks();
    Ok(Hydrated { mounted, mismatch })
}

/// Reads the loader data the server embedded under `key`, so the first render needs no fetch.
///
/// Returns `None` when there is no data element, it is not valid JSON, or `key` is missing.
pub fn read_data(key: &str) -> Option<Value> {
    let document = web_sys::window()?.document()?;
    let text = document.get_element_by_id(DATA_ID)?.text_content()?;
    parse(&text).ok()?.get(key).cloned()
}

/// Finds the first difference between the children of `server` and `client`.
fn first_difference(server: &Node, client: &Node, path: &str) -> Option<Mismatch> {
    let (a, b) = (server.child_nodes(), client.child_nodes());
    for i in 0..a.length().max(b.length()) {
        let (left, right) = (a.item(i), b.item(i));
        let here = |node: &Option<Node>| node.as_ref().map_or_else(|| "(nothing)".into(), describe);
        let child_path = |node: &Option<Node>| {
            let name = node
                .as_ref()
                .map_or_else(|| "#missing".to_owned(), |n| n.node_name());
            format!("{path} > {name}:nth-child({})", i + 1)
        };
        let (Some(l), Some(r)) = (&left, &right) else {
            return Some(Mismatch {
                path: child_path(if left.is_some() { &left } else { &right }),
                server: here(&left),
                client: here(&right),
            });
        };
        if l.node_type() != r.node_type()
            || l.node_name() != r.node_name()
            || attributes(l) != attributes(r)
            || (l.node_type() != Node::ELEMENT_NODE && l.node_value() != r.node_value())
        {
            return Some(Mismatch {
                path: child_path(&left),
                server: here(&left),
                client: here(&right),
            });
        }
        if let Some(found) = first_difference(l, r, &child_path(&left)) {
            return Some(found);
        }
    }
    None
}

/// The sorted attributes of an element as `name=value`, or nothing for other nodes.
fn attributes(node: &Node) -> Vec<String> {
    let Some(element) = node.dyn_ref_element() else {
        return Vec::new();
    };
    let mut pairs: Vec<String> = element
        .get_attribute_names()
        .iter()
        .filter_map(|name| name.as_string())
        .map(|name| {
            format!(
                "{name}={}",
                element.get_attribute(&name).unwrap_or_default()
            )
        })
        .collect();
    pairs.sort();
    pairs
}

/// A short description of a node for a mismatch report.
fn describe(node: &Node) -> String {
    match node.node_type() {
        Node::ELEMENT_NODE => format!(
            "<{}> {}",
            node.node_name().to_lowercase(),
            attributes(node).join(" ")
        ),
        _ => format!(
            "{} {:?}",
            node.node_name(),
            node.node_value().unwrap_or_default()
        ),
    }
}

trait AsElement {
    fn dyn_ref_element(&self) -> Option<&Element>;
}

impl AsElement for Node {
    fn dyn_ref_element(&self) -> Option<&Element> {
        wasm_bindgen::JsCast::dyn_ref::<Element>(self)
    }
}
