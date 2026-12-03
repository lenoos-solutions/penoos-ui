//! Skeleton: a placeholder shape for content that is still loading.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `width`, `height` | required | CSS lengths, such as `12rem` and `1rem`. |
//!
//! | Function | Shape |
//! |----------|-------|
//! | [`skeleton`] | A rectangle that pulses. |
//! | [`skeleton_circle`] | A circle, for avatars. |
//! | [`skeleton_image`] | A rectangle with rounded corners, for thumbnails. |
//! | [`skeleton_sweep`] | A rectangle with a shimmer sweep instead of the pulse. |
//! | [`skeleton_text_lines`] | Several text-height lines, the last one shorter. |
//!
//! Accessibility: `aria-hidden="true"`. Announce the loading state with a spinner or a busy
//! region, not with the skeleton itself.

use penoos_ui_view::{Renderer, Shared, append_child, set_attribute, set_style};

use crate::util::{classes, el, text_line_widths};

/// Builds a skeleton placeholder with a CSS `width` and `height`.
pub fn skeleton<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    styled(r, "penoos-skeleton", width, height)
}

/// Builds a circular skeleton of the given diameter, for an avatar.
pub fn skeleton_circle<R: Renderer>(r: &Shared<R>, diameter: &str) -> R::Node {
    styled(
        r,
        "penoos-skeleton penoos-skeleton--circle",
        diameter,
        diameter,
    )
}

/// Builds a skeleton with rounded corners, for a picture or thumbnail.
pub fn skeleton_image<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    styled(r, "penoos-skeleton penoos-skeleton--image", width, height)
}

/// Builds a skeleton that sweeps a highlight across it, instead of pulsing. It uses the shimmer
/// class, so the same reduced-motion rule applies.
pub fn skeleton_sweep<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    styled(r, "penoos-skeleton penoos-shimmer", width, height)
}

/// Builds `lines` text-height skeletons stacked in a block. Each line is full width, except the
/// last, which is `last_width`.
pub fn skeleton_text_lines<R: Renderer>(r: &Shared<R>, lines: usize, last_width: &str) -> R::Node {
    let block = el(r, "div", &[("class", "penoos-skeleton-lines")]);
    set_attribute(r, &block, "aria-hidden", "true");
    for width in text_line_widths(lines, last_width) {
        append_child(r, &block, &styled(r, "penoos-skeleton", &width, "1rem"));
    }
    block
}

fn styled<R: Renderer>(r: &Shared<R>, class: &str, width: &str, height: &str) -> R::Node {
    let node = el(r, "div", &[("class", &classes([class]))]);
    set_attribute(r, &node, "aria-hidden", "true");
    set_style(r, &node, "width", width);
    set_style(r, &node, "height", height);
    node
}

#[cfg(test)]
mod tests {
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    use super::*;
    use crate::util::has_class_attr;

    fn build<F>(node: F) -> Mounted<RecordingRenderer>
    where
        F: FnOnce(&Shared<RecordingRenderer>) -> RecordedNode + 'static,
    {
        mount(node, RecordingRenderer::new())
    }

    #[test]
    fn circle_is_a_square_of_the_diameter_with_the_circle_class() {
        let m = build(|r| skeleton_circle(r, "2.5rem"));
        let r = m.renderer.borrow();
        assert!(has_class_attr(&r, m.root, "penoos-skeleton--circle"));
        assert_eq!(r.style(m.root, "width"), Some("2.5rem"));
        assert_eq!(r.style(m.root, "height"), Some("2.5rem"));
    }

    #[test]
    fn text_lines_end_with_a_shorter_line() {
        let m = build(|r| skeleton_text_lines(r, 3, "45%"));
        let r = m.renderer.borrow();
        let widths: Vec<_> = r
            .children(m.root)
            .iter()
            .map(|line| r.style(*line, "width").unwrap().to_owned())
            .collect();
        assert_eq!(widths, ["100%", "100%", "45%"]);
    }

    #[test]
    fn sweep_uses_the_shimmer_class_instead_of_the_pulse_alone() {
        let m = build(|r| skeleton_sweep(r, "10rem", "1rem"));
        let r = m.renderer.borrow();
        assert!(has_class_attr(&r, m.root, "penoos-shimmer"));
        assert!(has_class_attr(&r, m.root, "penoos-skeleton"));
    }
}
