//! Shimmer: a loading placeholder that marks where content will appear.
//!
//! | Argument | Notes |
//! |----------|-------|
//! | `width` | Any CSS length, such as `"12rem"` or `"100%"`. |
//! | `height` | Any CSS length, such as `"1rem"`. |
//!
//! [`shimmer_shaped`] takes a [`ShimmerShape`]: a rectangle, rounded corners, or a circle for
//! avatars and thumbnails. [`shimmer_group`] lays several placeholders out as a list, and
//! [`shimmer_text_lines`] makes a block of text lines whose last line is shorter.
//!
//! Accessibility: the placeholder is `aria-hidden`, so assistive technology skips it. Announce
//! the loading state on the container with `aria-busy` instead. The shimmer animation is turned
//! off by the stylesheet under `prefers-reduced-motion`.

use penoos_ui_view::{Renderer, Shared, append_child, set_style};

use crate::util::{classes, el, text_line_widths};

/// The outline of a shimmer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShimmerShape {
    /// A rectangle with square corners.
    #[default]
    Rect,
    /// A rectangle with rounded corners.
    Rounded,
    /// A circle. Use equal width and height.
    Circle,
}

impl ShimmerShape {
    fn class(self) -> &'static str {
        match self {
            Self::Rect => "",
            Self::Rounded => "penoos-shimmer--rounded",
            Self::Circle => "penoos-shimmer--circle",
        }
    }
}

/// Builds a shimmer placeholder of the given size.
pub fn shimmer<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    shimmer_shaped(r, width, height, ShimmerShape::Rect)
}

/// Builds a shimmer placeholder with the given outline.
pub fn shimmer_shaped<R: Renderer>(
    r: &Shared<R>,
    width: &str,
    height: &str,
    shape: ShimmerShape,
) -> R::Node {
    let class = classes(["penoos-shimmer", shape.class()]);
    let node = el(r, "div", &[("class", &class), ("aria-hidden", "true")]);
    set_style(r, &node, "width", width);
    set_style(r, &node, "height", height);
    node
}

/// Builds a list of shimmers, one per `(width, height)` pair, in order.
pub fn shimmer_group<R: Renderer>(r: &Shared<R>, rows: &[(&str, &str)]) -> R::Node {
    let list = el(
        r,
        "ul",
        &[("class", "penoos-shimmer-group"), ("aria-hidden", "true")],
    );
    for (width, height) in rows {
        let item = el(r, "li", &[("class", "penoos-shimmer-group__item")]);
        append_child(r, &item, &shimmer(r, width, height));
        append_child(r, &list, &item);
    }
    list
}

/// Builds `lines` text-height shimmers. Each line is full width, except the last, which is
/// `last_width`.
pub fn shimmer_text_lines<R: Renderer>(r: &Shared<R>, lines: usize, last_width: &str) -> R::Node {
    let widths = text_line_widths(lines, last_width);
    let rows: Vec<(&str, &str)> = widths.iter().map(|w| (w.as_str(), "1rem")).collect();
    shimmer_group(r, &rows)
}

#[cfg(test)]
mod tests {
    use penoos_ui_view::testing::RecordingRenderer;
    use penoos_ui_view::{Mounted, mount};

    use super::*;
    use crate::util::has_class_attr;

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

    #[test]
    fn rounded_and_circle_shapes_add_their_class() {
        let m = mount(
            |r| shimmer_shaped(r, "3rem", "3rem", ShimmerShape::Circle),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert!(has_class_attr(&r, m.root, "penoos-shimmer--circle"));
        assert!(has_class_attr(&r, m.root, "penoos-shimmer"));
    }

    #[test]
    fn group_lays_out_one_shimmer_per_row_in_order() {
        let m = mount(
            |r| shimmer_group(r, &[("100%", "1rem"), ("60%", "2rem")]),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let items = r.children(m.root).to_vec();
        assert_eq!(items.len(), 2);
        assert_eq!(r.style(r.children(items[1])[0], "width"), Some("60%"));
    }

    #[test]
    fn text_lines_shorten_only_the_last_line() {
        let m = mount(
            |r| shimmer_text_lines(r, 3, "40%"),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let widths: Vec<_> = r
            .children(m.root)
            .iter()
            .map(|item| r.style(r.children(*item)[0], "width").unwrap().to_owned())
            .collect();
        assert_eq!(widths, ["100%", "100%", "40%"]);
    }
}
