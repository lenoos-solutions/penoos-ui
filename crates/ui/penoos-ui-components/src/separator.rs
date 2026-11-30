//! Separator: a horizontal or vertical rule. Decorative rules are hidden from assistive technology.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `orientation` | `Horizontal` | `Horizontal` or `Vertical`. |
//! | `decorative` | required | `true` gives `role="none"`; `false` gives `role="separator"` with its orientation. |

use penoos_view::{set_attribute, Renderer, Shared};

use crate::util::{classes, el};

/// The direction of a separator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    /// A horizontal rule.
    #[default]
    Horizontal,
    /// A vertical rule.
    Vertical,
}

impl Orientation {
    fn word(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Builds a separator. A decorative one is hidden from assistive technology.
pub fn separator<R: Renderer>(
    r: &Shared<R>,
    orientation: Orientation,
    decorative: bool,
) -> R::Node {
    let modifier = match orientation {
        Orientation::Horizontal => "penoos-separator--horizontal",
        Orientation::Vertical => "penoos-separator--vertical",
    };
    let node = el(
        r,
        "div",
        &[("class", &classes(["penoos-separator", modifier]))],
    );
    if decorative {
        set_attribute(r, &node, "role", "none");
    } else {
        set_attribute(r, &node, "role", "separator");
        set_attribute(r, &node, "aria-orientation", orientation.word());
    }
    node
}
