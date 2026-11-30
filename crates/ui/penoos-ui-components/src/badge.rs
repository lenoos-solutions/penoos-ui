//! Badge: a short label such as a status or a count.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `text` | required | The visible text. Its meaning must not depend on colour. |
//! | `variant` | `Default` | `Default`, `Accent`, `Danger`. Each has a border, so colour is never the only cue. |

use penoos_view::{Renderer, Shared};

use crate::util::{classes, el, text_in};

/// The look of a badge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// Neutral.
    #[default]
    Default,
    /// An accent.
    Accent,
    /// A problem.
    Danger,
}

impl BadgeVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "penoos-badge--default",
            Self::Accent => "penoos-badge--accent",
            Self::Danger => "penoos-badge--danger",
        }
    }
}

/// Builds a badge with `text`.
pub fn badge<R: Renderer>(r: &Shared<R>, text: &str, variant: BadgeVariant) -> R::Node {
    let node = el(
        r,
        "span",
        &[("class", &classes(["penoos-badge", variant.class()]))],
    );
    text_in(r, &node, text);
    node
}

#[cfg(test)]
mod tests {
    use penoos_ssr::render_to_string;

    use super::{badge, BadgeVariant};

    #[test]
    fn each_variant_marks_the_badge_in_the_markup() {
        for (variant, class) in [
            (BadgeVariant::Default, "penoos-badge--default"),
            (BadgeVariant::Accent, "penoos-badge--accent"),
            (BadgeVariant::Danger, "penoos-badge--danger"),
        ] {
            let page = render_to_string(|r| badge(r, "New", variant));
            assert!(page.html.contains(class), "{variant:?}: {}", page.html);
            assert!(page.html.starts_with("<span class=\"penoos-badge "));
        }
    }
}
