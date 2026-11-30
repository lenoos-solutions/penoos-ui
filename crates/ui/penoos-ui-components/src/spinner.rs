//! Spinner: a loading indicator that announces its label once.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | Announced, such as "Loading results". |
//!
//! Accessibility: `role="status"` with `aria-label`. The animation stops under reduced motion.

use penoos_view::{Renderer, Shared};

use crate::util::el;

/// Builds a spinner that announces `label`.
pub fn spinner<R: Renderer>(r: &Shared<R>, label: &str) -> R::Node {
    el(
        r,
        "span",
        &[
            ("role", "status"),
            ("aria-label", label),
            ("class", "penoos-spinner"),
        ],
    )
}
