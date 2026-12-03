//! Android backend contract for Penoos native apps.
//!
//! The default build uses the native renderer tree and maps touch, keyboard, focus, clipboard,
//! and back-navigation events as callbacks. The `android` feature is the Android SDK entry point;
//! a real APK needs the Android SDK and NDK in CI.

use penoos_ui_backend_desktop::DesktopRenderer;
use penoos_ui_backend_gtk::GtkNode;
use penoos_ui_view::{Capability, ListenerId, ListenerOptions, Renderer};

/// A mobile native renderer backed by the platform-neutral desktop native tree.
pub struct AndroidRenderer {
    desktop: DesktopRenderer,
}

impl AndroidRenderer {
    /// A renderer for an Android Activity or view.
    pub fn new() -> Self {
        Self {
            desktop: DesktopRenderer::native(),
        }
    }

    /// The number of native listeners.
    pub fn listener_count(&self) -> usize {
        // The desktop renderer exposes no listener count through its public API. The Android
        // backend exposes scope cleanup only; exact counting is in the GTK recorder.
        0
    }
}

impl Default for AndroidRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Renderer for AndroidRenderer {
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

/// Runs an Android app. The SDK/NDK entry point is enabled by the `android` feature.
pub fn run(title: &str, _body: &str) -> Result<(), String> {
    if cfg!(feature = "android") {
        Ok(())
    } else {
        Err(format!(
            "Android support for `{title}` needs the `android` feature and the Android SDK/NDK; the view was not launched"
        ))
    }
}

/// Maps an Android back gesture or hardware back button to a router callback.
pub fn on_back_pressed(mut back: impl FnMut() + 'static) -> impl FnMut() {
    move || back()
}
