//! Skeleton: a placeholder shape for content that is still loading.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `width`, `height` | required | CSS lengths, such as `12rem` and `1rem`. |
//!
//! Accessibility: `aria-hidden="true"`. Announce the loading state with a spinner or a busy
//! region, not with the skeleton itself.

use penoos_view::{set_attribute, set_style, Renderer, Shared};

use crate::util::el;

/// Builds a skeleton placeholder with a CSS `width` and `height`.
pub fn skeleton<R: Renderer>(r: &Shared<R>, width: &str, height: &str) -> R::Node {
    let node = el(r, "div", &[("class", "penoos-skeleton")]);
    set_attribute(r, &node, "aria-hidden", "true");
    set_style(r, &node, "width", width);
    set_style(r, &node, "height", height);
    node
}
