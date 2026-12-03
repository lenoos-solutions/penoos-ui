//! Kbd: a keyboard shortcut in a semantic `<kbd>` element.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `keys` | required | The keys in order, such as `&["Ctrl", "Shift", "K"]`. Shown joined with `+`. |
//!
//! The text is read as written, so a screen reader says "Ctrl plus Shift plus K".
//!
//! [`kbd_keys`] draws a separate `<kbd>` per key for visual key caps. The group is labelled with
//! the same joined text, so assistive technology reads the shortcut once.
//!
//! [`platform_keys`] maps the `Meta` key name to `Command` on macOS and `Ctrl` elsewhere. The
//! caller passes the names, and the helper only maps them.

use penoos_ui_view::{Renderer, Shared};

use crate::util::{el, text_in};

/// Builds a keyboard shortcut.
pub fn kbd<R: Renderer>(r: &Shared<R>, keys: &[&str]) -> R::Node {
    let node = el(r, "kbd", &[("class", "penoos-kbd")]);
    text_in(r, &node, &keys.join("+"));
    node
}

/// Builds a shortcut with one `<kbd>` per key, for visual key caps. The wrapper is labelled with
/// the keys joined by " plus ".
pub fn kbd_keys<R: Renderer>(r: &Shared<R>, keys: &[&str]) -> R::Node {
    let label = keys.join(" plus ");
    let group = el(
        r,
        "span",
        &[
            ("class", "penoos-kbd-keys"),
            ("role", "img"),
            ("aria-label", &label),
        ],
    );
    for key in keys {
        let cap = el(
            r,
            "kbd",
            &[("class", "penoos-kbd"), ("aria-hidden", "true")],
        );
        text_in(r, &cap, key);
        penoos_ui_view::append_child(r, &group, &cap);
    }
    group
}

/// Maps `Meta` to `Command` on macOS and to `Ctrl` elsewhere. Other names are kept as given.
pub fn platform_keys(keys: &[&str], mac: bool) -> Vec<String> {
    keys.iter()
        .map(|key| match *key {
            "Meta" if mac => "Command".to_owned(),
            "Meta" => "Ctrl".to_owned(),
            other => other.to_owned(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::mount;
    use penoos_ui_view::testing::RecordingRenderer;

    #[test]
    fn joins_modifiers_and_key_with_a_plus_sign() {
        let m = mount(
            |r| kbd(r, &["Ctrl", "Shift", "K"]),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.tag(m.root), Some("kbd"));
        assert_eq!(r.children(m.root).len(), 1);
        assert_eq!(r.text(r.children(m.root)[0]), Some("Ctrl+Shift+K"));
    }

    #[test]
    fn a_single_key_is_shown_alone() {
        let m = mount(|r| kbd(r, &["Esc"]), RecordingRenderer::new());
        let r = m.renderer.borrow();
        assert_eq!(r.text(r.children(m.root)[0]), Some("Esc"));
    }

    #[test]
    fn key_caps_are_one_kbd_per_key_under_a_labelled_group() {
        let m = mount(|r| kbd_keys(r, &["Ctrl", "K"]), RecordingRenderer::new());
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "aria-label"), Some("Ctrl plus K"));
        let caps = r.children(m.root);
        assert_eq!(caps.len(), 2);
        assert_eq!(r.tag(caps[1]), Some("kbd"));
        assert_eq!(r.text(r.children(caps[1])[0]), Some("K"));
    }

    #[test]
    fn meta_becomes_command_on_mac_and_ctrl_elsewhere() {
        assert_eq!(platform_keys(&["Meta", "K"], true), ["Command", "K"]);
        assert_eq!(platform_keys(&["Meta", "K"], false), ["Ctrl", "K"]);
    }
}
