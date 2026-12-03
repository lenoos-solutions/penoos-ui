//! Desktop backend selector: native GTK 4 or a webview.
//!
//! The choice is explicit in `DesktopMode`. Penoos never silently replaces native controls with
//! HTML. The default build uses the GTK native renderer so native apps compile and test on hosts
//! that do not have a display or GTK 4 packages.

use penoos_ui_backend_gtk::{GtkNode, GtkRenderer};
use penoos_ui_view::{Capability, ListenerId, ListenerOptions, Renderer};

/// The desktop surface the app requested.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DesktopMode {
    /// Native widgets (GTK 4 on Linux, the platform backend on Windows and macOS).
    #[default]
    Native,
    /// A webview. The page still uses Penoos in CSR mode and has no hidden native conversion.
    Webview,
}

/// A desktop renderer. It uses the native GTK tree while `mode` is native, and exposes the same
/// contract for webview shells.
pub struct DesktopRenderer {
    mode: DesktopMode,
    gtk: GtkRenderer,
}

impl DesktopRenderer {
    /// A native desktop renderer.
    pub fn native() -> Self {
        Self {
            mode: DesktopMode::Native,
            gtk: GtkRenderer::new(),
        }
    }

    /// A webview desktop renderer.
    pub fn webview() -> Self {
        Self {
            mode: DesktopMode::Webview,
            gtk: GtkRenderer::new(),
        }
    }

    /// The surface the app selected.
    pub fn mode(&self) -> DesktopMode {
        self.mode
    }

    /// The GTK native tree, useful in tests and for native shells.
    pub fn gtk(&self) -> &GtkRenderer {
        &self.gtk
    }
}

impl Renderer for DesktopRenderer {
    type Node = GtkNode;

    fn create_element(&mut self, tag: &str) -> GtkNode {
        self.gtk.create_element(tag)
    }
    fn create_text(&mut self, text: &str) -> GtkNode {
        self.gtk.create_text(text)
    }
    fn set_text(&mut self, node: &GtkNode, text: &str) {
        self.gtk.set_text(node, text)
    }
    fn set_attribute(&mut self, node: &GtkNode, name: &str, value: &str) {
        self.gtk.set_attribute(node, name, value)
    }
    fn remove_attribute(&mut self, node: &GtkNode, name: &str) {
        self.gtk.remove_attribute(node, name)
    }
    fn set_class(&mut self, node: &GtkNode, class: &str, enabled: bool) {
        self.gtk.set_class(node, class, enabled)
    }
    fn set_style(&mut self, node: &GtkNode, property: &str, value: &str) {
        self.gtk.set_style(node, property, value)
    }
    fn read_value(&self, node: &GtkNode) -> String {
        self.gtk.read_value(node)
    }
    fn write_value(&mut self, node: &GtkNode, value: &str) {
        self.gtk.write_value(node, value)
    }
    fn add_listener(
        &mut self,
        node: &GtkNode,
        event: &str,
        handler: Box<dyn FnMut()>,
    ) -> ListenerId {
        self.gtk.add_listener(node, event, handler)
    }
    fn add_listener_with(
        &mut self,
        node: &GtkNode,
        event: &str,
        handler: Box<dyn FnMut()>,
        options: ListenerOptions,
    ) -> ListenerId {
        self.gtk.add_listener_with(node, event, handler, options)
    }
    fn remove_listener(&mut self, id: ListenerId) {
        self.gtk.remove_listener(id)
    }
    fn supports(&self, capability: Capability) -> bool {
        match self.mode {
            DesktopMode::Native => self.gtk.supports(capability),
            DesktopMode::Webview => matches!(
                capability,
                Capability::Focus
                    | Capability::Layers
                    | Capability::Clipboard
                    | Capability::Pointer
            ),
        }
    }
    fn append_child(&mut self, parent: &GtkNode, child: &GtkNode) {
        self.gtk.append_child(parent, child)
    }
    fn insert_before(&mut self, parent: &GtkNode, child: &GtkNode, anchor: Option<&GtkNode>) {
        self.gtk.insert_before(parent, child, anchor)
    }
    fn remove_child(&mut self, parent: &GtkNode, child: &GtkNode) {
        self.gtk.remove_child(parent, child)
    }
}

/// Opens the desktop shell.
///
/// Native mode calls `run_window` in the GTK backend. Webview mode is a capability error until
/// the `wry` feature is wired; it never silently uses a browser shell.
pub fn run(title: &str, body: &str, mode: DesktopMode) -> Result<(), String> {
    match mode {
        DesktopMode::Native => penoos_ui_backend_gtk::run_window(title, body),
        DesktopMode::Webview => Err(format!(
            "desktop webview mode for `{title}` needs the webview feature; native mode did not run"
        )),
    }
}
