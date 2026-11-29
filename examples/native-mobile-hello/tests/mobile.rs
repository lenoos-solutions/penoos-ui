//! Tests for both mobile native trees.

use penoos_backend_gtk::GtkNode;
use penoos_native_mobile_hello::{android, ios};

#[test]
fn android_builds_a_native_screen_and_label() {
    let app = android();
    assert_eq!(app.root, GtkNode(0));
}

#[test]
fn ios_builds_a_native_screen_and_label() {
    let app = ios();
    assert_eq!(app.root, GtkNode(0));
}
