//! Runs the desktop hello example in native or webview mode.

fn main() {
    let mode = std::env::args()
        .nth(1)
        .and_then(|v| {
            if v == "webview" {
                Some(penoos_ui_backend_desktop::DesktopMode::Webview)
            } else {
                None
            }
        })
        .unwrap_or(penoos_ui_backend_desktop::DesktopMode::Native);
    if let Err(error) = penoos_ui_desktop_hello::run(mode) {
        eprintln!("{error}");
        std::process::exit(2);
    }
}
