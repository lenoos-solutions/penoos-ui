//! A desktop hello app with an explicit native or webview mode.

use penoos_ui_backend_desktop::{DesktopMode, DesktopRenderer};
use penoos_ui_view::{Mounted, append_child, create_element, create_text, mount};

/// Builds the desktop view.
pub fn build(mode: DesktopMode) -> Mounted<DesktopRenderer> {
    let renderer = match mode {
        DesktopMode::Native => DesktopRenderer::native(),
        DesktopMode::Webview => DesktopRenderer::webview(),
    };
    mount(
        |r| {
            let window = create_element(r, "window");
            let label = create_element(r, "label");
            append_child(r, &label, &create_text(r, "Hello, Penoos Desktop"));
            append_child(r, &window, &label);
            window
        },
        renderer,
    )
}

/// Runs the selected desktop mode.
pub fn run(mode: DesktopMode) -> Result<(), String> {
    penoos_ui_backend_desktop::run("Penoos Desktop Hello", "Hello, Penoos Desktop", mode)
}
