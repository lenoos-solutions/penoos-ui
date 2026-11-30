//! Stepper: progress through an ordered list of steps.
//!
//! | Param | Notes |
//! |-------|-------|
//! | `steps` | The step labels, in order. |
//! | `active` | The index of the current step, from 0. Steps before it are completed and steps after it are upcoming. An index past the last step marks every step completed. |
//!
//! Behavior: static. Each step shows its state as a class (`is-completed`, `is-active`,
//! `is-upcoming`), a marker (a check mark for a completed step, otherwise its number), and the
//! state as text. The state text makes the state visible without colour.
//!
//! Accessibility: an `ol`. The current step has `aria-current="step"`. The marker is hidden from
//! assistive technology, which reads the label and the state text.

use penoos_view::{append_child, set_attribute, Renderer, Shared};

use crate::util::{classes, el, text_in};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Completed,
    Active,
    Upcoming,
}

impl State {
    fn class(self) -> &'static str {
        match self {
            Self::Completed => "is-completed",
            Self::Active => "is-active",
            Self::Upcoming => "is-upcoming",
        }
    }

    fn text(self) -> &'static str {
        match self {
            Self::Completed => "Completed",
            Self::Active => "Current",
            Self::Upcoming => "Upcoming",
        }
    }
}

/// Builds a stepper that shows step `active` as the current one.
pub fn stepper<R: Renderer>(r: &Shared<R>, steps: &[&str], active: usize) -> R::Node {
    let list = el(r, "ol", &[("class", "penoos-stepper")]);
    for (i, step) in steps.iter().enumerate() {
        let state = match i.cmp(&active) {
            std::cmp::Ordering::Less => State::Completed,
            std::cmp::Ordering::Equal => State::Active,
            std::cmp::Ordering::Greater => State::Upcoming,
        };
        let class = classes(["penoos-step", state.class()]);
        let item = el(r, "li", &[("class", &class)]);
        if state == State::Active {
            set_attribute(r, &item, "aria-current", "step");
        }

        let number = (i + 1).to_string();
        let mark = if state == State::Completed {
            "✓"
        } else {
            number.as_str()
        };
        let marker = el(
            r,
            "span",
            &[("class", "penoos-step__marker"), ("aria-hidden", "true")],
        );
        text_in(r, &marker, mark);
        append_child(r, &item, &marker);

        let label = el(r, "span", &[("class", "penoos-step__label")]);
        text_in(r, &label, step);
        append_child(r, &item, &label);

        let state_text = el(r, "span", &[("class", "penoos-step__state")]);
        text_in(r, &state_text, state.text());
        append_child(r, &item, &state_text);

        append_child(r, &list, &item);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    type R = RecordingRenderer;

    fn mount_steps(active: usize) -> Mounted<R> {
        mount(
            |r| stepper(r, &["One", "Two", "Three"], active),
            RecordingRenderer::new(),
        )
    }

    fn item(m: &Mounted<R>, i: usize) -> RecordedNode {
        m.renderer.borrow().children(m.root)[i]
    }

    /// Whether the step carries `class`. The stepper writes its classes as one attribute.
    fn has_step_class(m: &Mounted<R>, i: usize, class: &str) -> bool {
        let r = m.renderer.borrow();
        r.attr(item(m, i), "class")
            .is_some_and(|value| value.split_whitespace().any(|c| c == class))
    }

    /// The text of the state span of a step.
    fn state_text(m: &Mounted<R>, i: usize) -> String {
        let r = m.renderer.borrow();
        let state = r.children(item(m, i))[2];
        r.text(r.children(state)[0]).unwrap_or_default().to_owned()
    }

    #[test]
    fn steps_before_active_are_completed_and_after_are_upcoming() {
        let m = mount_steps(1);
        assert_eq!(m.renderer.borrow().tag(m.root), Some("ol"));
        assert!(has_step_class(&m, 0, "is-completed"));
        assert!(has_step_class(&m, 1, "is-active"));
        assert!(has_step_class(&m, 2, "is-upcoming"));
    }

    #[test]
    fn only_the_active_step_is_the_current_step() {
        let m = mount_steps(1);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(item(&m, 1), "aria-current"), Some("step"));
        assert_eq!(r.attr(item(&m, 0), "aria-current"), None);
        assert_eq!(r.attr(item(&m, 2), "aria-current"), None);
    }

    #[test]
    fn state_text_names_each_step_state() {
        let m = mount_steps(1);
        assert_eq!(state_text(&m, 0), "Completed");
        assert_eq!(state_text(&m, 1), "Current");
        assert_eq!(state_text(&m, 2), "Upcoming");
    }

    #[test]
    fn completed_steps_show_a_check_mark_and_others_their_number() {
        let m = mount_steps(2);
        let r = m.renderer.borrow();
        let marker = |i: usize| r.text(r.children(r.children(item(&m, i))[0])[0]);
        assert_eq!(marker(0), Some("✓"));
        assert_eq!(marker(1), Some("✓"));
        assert_eq!(marker(2), Some("3"));
    }

    #[test]
    fn index_past_the_last_step_completes_every_step() {
        let m = mount_steps(7);
        let r = m.renderer.borrow();
        for i in 0..3 {
            assert!(has_step_class(&m, i, "is-completed"));
            assert_eq!(r.attr(item(&m, i), "aria-current"), None);
        }
    }
}
