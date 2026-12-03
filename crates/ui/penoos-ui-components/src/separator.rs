//! Separator: a horizontal or vertical rule. Decorative rules are hidden from assistive technology.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `orientation` | `Horizontal` | `Horizontal` or `Vertical`. |
//! | `decorative` | required | `true` gives `role="none"`; `false` gives `role="separator"` with its orientation. |

use penoos_ui_view::{Renderer, Shared, append_child, set_attribute};

use crate::util::{classes, el, text_in};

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

/// Builds a horizontal semantic separator with a visible `label`, such as "or".
///
/// The label is read as the separator's name. The rules on either side are hidden.
pub fn separator_with_label<R: Renderer>(r: &Shared<R>, label: &str) -> R::Node {
    let node = el(
        r,
        "div",
        &[
            (
                "class",
                "penoos-separator penoos-separator--horizontal penoos-separator--labelled",
            ),
            ("role", "separator"),
            ("aria-orientation", "horizontal"),
            ("aria-label", label),
        ],
    );
    let rule = |r: &Shared<R>| {
        el(
            r,
            "span",
            &[("class", "penoos-separator__rule"), ("aria-hidden", "true")],
        )
    };
    append_child(r, &node, &rule(r));
    let text = el(
        r,
        "span",
        &[
            ("class", "penoos-separator__label"),
            ("aria-hidden", "true"),
        ],
    );
    text_in(r, &text, label);
    append_child(r, &node, &text);
    append_child(r, &node, &rule(r));
    node
}

#[cfg(test)]
mod tests {
    use penoos_ui_ssr::render_to_string;

    use super::{Orientation, separator, separator_with_label};

    #[test]
    fn labelled_separator_is_named_by_its_label_and_shows_it() {
        let page = render_to_string(|r| separator_with_label(r, "or"));
        assert!(page.html.contains("role=\"separator\""), "{}", page.html);
        assert!(page.html.contains("aria-label=\"or\""), "{}", page.html);
        assert!(
            page.html
                .contains("<span class=\"penoos-separator__label\" aria-hidden=\"true\">or</span>"),
            "{}",
            page.html
        );
    }

    #[test]
    fn decorative_separator_has_no_separator_role() {
        let page = render_to_string(|r| separator(r, Orientation::Vertical, true));
        assert!(page.html.contains("role=\"none\""), "{}", page.html);
        assert!(!page.html.contains("aria-orientation"), "{}", page.html);
    }
}
