//! Shimmer: a loading placeholder that marks where content will appear.
//!
//! | Argument | Notes |
//! |----------|-------|
//! | `width` | Any CSS length, such as `"12rem"` or `"100%"`. |
//! | `height` | Any CSS length, such as `"1rem"`. |
//!
//! Accessibility: the placeholder is `aria-hidden`, so assistive technology skips it. Announce
//! the loading state on the container with `aria-busy` instead. The shimmer animation is turned
//! off by the stylesheet under `prefers-reduced-motion`.

use penoos_view::{set_style, Renderer, Shared};

use crate::util::el;

/// Builds a shimmer placeholder of the given size.
pub fn shimmer<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    let node = el(
        r,
        "div",
        &[("class", "penoos-shimmer"), ("aria-hidden", "true")],
    );
    set_style(r, &node, "width", width);
    set_style(r, &node, "height", height);
    node
}

#[cfg(test)]
mod tests {
    use penoos_view::testing::RecordingRenderer;
    use penoos_view::{mount, Mounted};

    use super::*;

    fn build(width: &str, height: &str) -> Mounted<RecordingRenderer> {
        mount(|r| shimmer(r, width, height), RecordingRenderer::new())
    }

    #[test]
    fn shimmer_is_hidden_from_assistive_technology() {
        let m = build("12rem", "1rem");
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "aria-hidden"), Some("true"));
        assert_eq!(r.attr(m.root, "class"), Some("penoos-shimmer"));
    }

    #[test]
    fn shimmer_takes_the_given_width_and_height() {
        let m = build("100%", "2.5rem");
        let r = m.renderer.borrow();
        assert_eq!(r.style(m.root, "width"), Some("100%"));
        assert_eq!(r.style(m.root, "height"), Some("2.5rem"));
    }
}
