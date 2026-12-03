//! A small GTK hello app.

use penoos_ui_backend_gtk::GtkRenderer;
use penoos_ui_view::{Mounted, append_child, create_element, create_text, mount};

/// Builds the native tree.
pub fn build() -> Mounted<GtkRenderer> {
    mount(
        |r| {
            let window = create_element(r, "window");
            let label = create_element(r, "label");
            append_child(r, &label, &create_text(r, "Hello, Penoos GTK"));
            append_child(r, &window, &label);
            window
        },
        GtkRenderer::new(),
    )
}

/// Opens the GTK 4 window when the `gtk4` feature is enabled.
pub fn run() -> Result<(), String> {
    penoos_ui_backend_gtk::run_window("Penoos GTK Hello", "Hello, Penoos GTK")
}
