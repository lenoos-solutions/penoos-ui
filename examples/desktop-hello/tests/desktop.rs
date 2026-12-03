//! Tests for the explicit desktop mode selector.

use penoos_ui_backend_desktop::DesktopMode;
use penoos_ui_desktop_hello::build;

#[test]
fn native_and_webview_modes_build_different_explicit_surfaces() {
    let native = build(DesktopMode::Native);
    assert_eq!(native.renderer.borrow().mode(), DesktopMode::Native);
    let webview = build(DesktopMode::Webview);
    assert_eq!(webview.renderer.borrow().mode(), DesktopMode::Webview);
}
