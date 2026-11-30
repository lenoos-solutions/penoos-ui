//! Kbd: a keyboard shortcut in a semantic `<kbd>` element.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `keys` | required | The keys in order, such as `&["Ctrl", "Shift", "K"]`. Shown joined with `+`. |
//!
//! The text is read as written, so a screen reader says "Ctrl plus Shift plus K".

use penoos_view::{Renderer, Shared};

use crate::util::{el, text_in};

/// Builds a keyboard shortcut.
pub fn kbd<R: Renderer>(r: &Shared<R>, keys: &[&str]) -> R::Node {
    let node = el(r, "kbd", &[("class", "penoos-kbd")]);
    text_in(r, &node, &keys.join("+"));
    node
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::mount;
    use penoos_view::testing::RecordingRenderer;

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
}
