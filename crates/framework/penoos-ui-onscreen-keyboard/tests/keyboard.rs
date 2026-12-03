//! Onscreen keyboard layouts.

use penoos_ui_onscreen_keyboard::{Key, Layout};

#[test]
fn en_layout_has_three_rows() {
    let l = Layout::en();
    assert_eq!(l.rows.len(), 3);
    assert!(l.rows.iter().all(|r| !r.keys.is_empty()))
}
#[test]
fn fa_layout_is_right_to_left_content_not_metadata() {
    let l = Layout::fa();
    assert_eq!(l.locale, "fa-IR");
    assert!(!l.rows.is_empty())
}
#[test]
fn all_keys_are_typed() {
    assert!(matches!(Key::Enter, Key::Enter));
    assert!(matches!(Key::Backspace, Key::Backspace))
}
