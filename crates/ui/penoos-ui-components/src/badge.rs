//! Badge: a short label such as a status or a count.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `text` | required | The visible text. Its meaning must not depend on colour. |
//! | `variant` | `Default` | `Default`, `Accent`, `Danger`. Each has a border, so colour is never the only cue. |

use penoos_ui_view::{Prop, Renderer, Shared, Slot, add_listener, append_child, create_text};

use crate::util::{bind, classes, el, text_in};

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
    let node = badge_shell(r, variant);
    text_in(r, &node, text);
    node
}

fn badge_shell<R: Renderer>(r: &Shared<R>, variant: BadgeVariant) -> R::Node {
    el(
        r,
        "span",
        &[("class", &classes(["penoos-badge", variant.class()]))],
    )
}

/// Builds a badge with a leading icon. The icon is decorative, so it is hidden from assistive
/// technology and the text carries the meaning.
pub fn badge_with_icon<R: Renderer>(
    r: &Shared<R>,
    icon: &Slot<R>,
    text: &str,
    variant: BadgeVariant,
) -> R::Node {
    let node = badge_shell(r, variant);
    if let Some(glyph) = icon.render(r) {
        let wrapper = el(
            r,
            "span",
            &[("class", "penoos-badge__icon"), ("aria-hidden", "true")],
        );
        append_child(r, &wrapper, &glyph);
        append_child(r, &node, &wrapper);
    }
    text_in(r, &node, text);
    node
}

/// Builds a badge whose text follows `text`. It is a live region (`role="status"`), so a change
/// to the text is announced.
pub fn badge_live<R: Renderer>(
    r: &Shared<R>,
    text: Prop<String>,
    variant: BadgeVariant,
) -> R::Node {
    let node = el(
        r,
        "span",
        &[
            ("class", &classes(["penoos-badge", variant.class()])),
            ("role", "status"),
        ],
    );
    let content = create_text(r, "");
    append_child(r, &node, &content);
    bind(r, &content, move |r, content| {
        penoos_ui_view::set_text(r, content, &text.get());
    });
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
    use penoos_ui_ssr::render_to_string;

    use super::{BadgeVariant, badge, badge_count, badge_live, badge_removable, badge_with_icon};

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
        use penoos_ui_view::testing::RecordingRenderer;
        use penoos_ui_view::{Mounted, mount};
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

    #[test]
    fn leading_icon_is_hidden_from_assistive_technology_and_precedes_the_text() {
        use penoos_ui_view::{Slot, create_text};

        let icon = Slot::new(|r: &penoos_ui_view::Shared<_>| create_text(r, "✓"));
        let page = render_to_string(|r| badge_with_icon(r, &icon, "Paid", BadgeVariant::Accent));
        assert!(
            page.html.contains(
                "<span class=\"penoos-badge__icon\" aria-hidden=\"true\">✓</span>Paid</span>"
            ),
            "{}",
            page.html
        );
    }

    #[test]
    fn live_badge_is_a_status_region_that_follows_its_text() {
        use penoos_ui_reactive::Signal;
        use penoos_ui_view::testing::RecordingRenderer;
        use penoos_ui_view::{Mounted, Prop, mount};

        let count = Signal::new("2".to_owned());
        let m: Mounted<RecordingRenderer> = mount(
            |r| badge_live(r, Prop::new(count), BadgeVariant::Default),
            RecordingRenderer::new(),
        );
        let text = {
            let r = m.renderer.borrow();
            assert_eq!(r.attr(m.root, "role"), Some("status"));
            r.children(m.root)[0]
        };
        assert_eq!(m.renderer.borrow().text(text), Some("2"));
        count.set("3".to_owned());
        assert_eq!(m.renderer.borrow().text(text), Some("3"));
    }
}
