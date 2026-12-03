//! A renderer-agnostic mobile hello tree for Android and iOS.

use penoos_ui_backend_android::AndroidRenderer;
use penoos_ui_backend_ios::IosRenderer;
use penoos_ui_view::{Mounted, append_child, create_element, create_text, mount};

/// Builds the Android native tree.
pub fn android() -> Mounted<AndroidRenderer> {
    mount(
        |r| {
            let screen = create_element(r, "screen");
            let label = create_element(r, "label");
            append_child(r, &label, &create_text(r, "Hello, Penoos Android"));
            append_child(r, &screen, &label);
            screen
        },
        AndroidRenderer::new(),
    )
}

/// Builds the iOS native tree.
pub fn ios() -> Mounted<IosRenderer> {
    mount(
        |r| {
            let screen = create_element(r, "screen");
            let label = create_element(r, "label");
            append_child(r, &label, &create_text(r, "Hello, Penoos iOS"));
            append_child(r, &screen, &label);
            screen
        },
        IosRenderer::new(),
    )
}
