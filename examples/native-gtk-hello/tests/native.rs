//! Tests for the native GTK hello tree.

use penoos_ui_native_gtk_hello::build;

#[test]
fn the_hello_app_has_a_native_window_and_label() {
    let app = build();
    let r = app.renderer.borrow();
    assert_eq!(r.tag(app.root), Some("window"));
    assert_eq!(r.tag(r.children(app.root)[0]), Some("label"));
}
