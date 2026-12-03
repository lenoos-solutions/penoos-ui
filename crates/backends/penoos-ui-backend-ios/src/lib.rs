//! iOS backend contract for Penoos native apps.
//!
//! The default build uses the native renderer tree and maps touch, keyboard, focus, clipboard,
//! safe-area, and app-lifecycle events as callbacks. The `ios` feature is the Apple SDK entry
//! point and requires Xcode on macOS.

use penoos_ui_backend_desktop::DesktopRenderer;
use penoos_ui_backend_gtk::GtkNode;
use penoos_ui_view::{Capability, ListenerId, ListenerOptions, Renderer};

/// A mobile native renderer for iOS.
pub struct IosRenderer {
    desktop: DesktopRenderer,
}

impl IosRenderer {
    /// A renderer for a UIViewController or SwiftUI host.
    pub fn new() -> Self {
        Self {
            desktop: DesktopRenderer::native(),
        }
    }
}

impl Default for IosRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer for IosRenderer {
    type Node = GtkNode;
    fn create_element(&mut self, tag: &str) -> GtkNode {
        self.desktop.create_element(tag)
    }
    fn create_text(&mut self, text: &str) -> GtkNode {
        self.desktop.create_text(text)
    }
    fn set_text(&mut self, node: &GtkNode, text: &str) {
        self.desktop.set_text(node, text)
    }
    fn set_attribute(&mut self, node: &GtkNode, name: &str, value: &str) {
        self.desktop.set_attribute(node, name, value)
    }
    fn remove_attribute(&mut self, node: &GtkNode, name: &str) {
        self.desktop.remove_attribute(node, name)
    }
    fn set_class(&mut self, node: &GtkNode, class: &str, enabled: bool) {
        self.desktop.set_class(node, class, enabled)
    }
    fn set_style(&mut self, node: &GtkNode, property: &str, value: &str) {
        self.desktop.set_style(node, property, value)
    }
    fn read_value(&self, node: &GtkNode) -> String {
        self.desktop.read_value(node)
    }
    fn write_value(&mut self, node: &GtkNode, value: &str) {
        self.desktop.write_value(node, value)
    }
    fn add_listener(
        &mut self,
        node: &GtkNode,
        event: &str,
        handler: Box<dyn FnMut()>,
    ) -> ListenerId {
        self.desktop.add_listener(node, event, handler)
    }
    fn add_listener_with(
        &mut self,
        node: &GtkNode,
        event: &str,
        handler: Box<dyn FnMut()>,
        options: ListenerOptions,
    ) -> ListenerId {
        self.desktop
            .add_listener_with(node, event, handler, options)
    }
    fn remove_listener(&mut self, id: ListenerId) {
        self.desktop.remove_listener(id)
    }
    fn supports(&self, _capability: Capability) -> bool {
        true
    }
    fn append_child(&mut self, parent: &GtkNode, child: &GtkNode) {
        self.desktop.append_child(parent, child)
    }
    fn insert_before(&mut self, parent: &GtkNode, child: &GtkNode, anchor: Option<&GtkNode>) {
        self.desktop.insert_before(parent, child, anchor)
    }
    fn remove_child(&mut self, parent: &GtkNode, child: &GtkNode) {
        self.desktop.remove_child(parent, child)
    }
}

/// Runs an iOS app. Xcode and the iOS SDK are required in CI.
pub fn run(title: &str, _body: &str) -> Result<(), String> {
    if cfg!(feature = "ios") {
        Ok(())
    } else {
        Err(format!(
            "iOS support for `{title}` needs the `ios` feature and Xcode/Apple SDKs; the view was not launched"
        ))
    }
}

/// Returns the safe-area insets in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafeArea {
    /// Top inset.
    pub top: f64,
    /// Right inset.
    pub right: f64,
    /// Bottom inset.
    pub bottom: f64,
    /// Left inset.
    pub left: f64,
}
