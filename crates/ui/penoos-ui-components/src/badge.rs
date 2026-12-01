//! Badge: a short label such as a status or a count.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `text` | required | The visible text. Its meaning must not depend on colour. |
//! | `variant` | `Default` | `Default`, `Accent`, `Danger`. Each has a border, so colour is never the only cue. |

use penoos_view::{add_listener, append_child, Renderer, Shared};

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

/// Builds a count badge. Counts above `max` show `max+`, such as "99+".
pub fn badge_count<R: Renderer>(r: &Shared<R>, count: u32, max: u32) -> R::Node {
    let text = if count > max {
        format!("{max}+")
    } else {
        count.to_string()
    };
    badge(r, &text, BadgeVariant::Default)
}

/// Builds a badge with a close button named "Remove {text}". `on_remove` runs on each click.
///
/// The badge does not remove itself. The caller takes it out of the page in `on_remove`.
pub fn badge_removable<R: Renderer>(
    r: &Shared<R>,
    text: &str,
    variant: BadgeVariant,
    on_remove: impl FnMut() + 'static,
) -> R::Node {
    let node = badge(r, text, variant);
    let close = el(
        r,
        "button",
        &[
            ("type", "button"),
            ("class", "penoos-badge__remove"),
            ("aria-label", &format!("Remove {text}")),
        ],
    );
    text_in(r, &close, "×");
    add_listener(r, &close, "click", Box::new(on_remove));
    append_child(r, &node, &close);
    node
}

#[cfg(test)]
mod tests {
    use penoos_ssr::render_to_string;

    use super::{badge, badge_count, badge_removable, BadgeVariant};

    #[test]
    fn count_shows_the_number_up_to_the_cap() {
        let page = render_to_string(|r| badge_count(r, 99, 99));
        assert!(page.html.ends_with(">99</span>"), "{}", page.html);
    }

    #[test]
    fn count_above_the_cap_shows_the_cap_with_a_plus() {
        let page = render_to_string(|r| badge_count(r, 100, 99));
        assert!(page.html.ends_with(">99+</span>"), "{}", page.html);
    }

    #[test]
    fn zero_count_is_shown_not_hidden() {
        let page = render_to_string(|r| badge_count(r, 0, 9));
        assert!(page.html.ends_with(">0</span>"), "{}", page.html);
    }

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

    #[test]
    fn removable_badge_names_its_close_button_and_runs_the_handler() {
        use penoos_view::testing::RecordingRenderer;
        use penoos_view::{mount, Mounted};
        use std::cell::Cell;
        use std::rc::Rc;

        let removed = Rc::new(Cell::new(0));
        let hits = Rc::clone(&removed);
        let m: Mounted<RecordingRenderer> = mount(
            |r| {
                badge_removable(r, "Beta", BadgeVariant::Default, move || {
                    hits.set(hits.get() + 1)
                })
            },
            RecordingRenderer::new(),
        );
        let close = m.renderer.borrow().children(m.root)[1];
        assert_eq!(
            m.renderer.borrow().attr(close, "aria-label"),
            Some("Remove Beta")
        );
        assert_eq!(m.renderer.borrow().attr(close, "type"), Some("button"));
        RecordingRenderer::fire(&m.renderer, close, "click");
        assert_eq!(removed.get(), 1);
    }
}
