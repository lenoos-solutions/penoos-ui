//! Stepper: progress through an ordered list of steps.
//!
//! | Param | Notes |
//! |-------|-------|
//! | `steps` | The step labels, in order. |
//! | `active` | The index of the current step, from 0. Steps before it are completed and steps after it are upcoming. An index past the last step marks every step completed. |
//!
//! Behavior: each step shows its state as a class (`is-completed`, `is-active`, `is-upcoming`), a
//! marker (a check mark for a completed step, otherwise its number), and the state as text. The
//! state text makes the state visible without colour. [`stepper_reactive`] updates the classes,
//! `aria-current`, and markers in place when the current step changes. [`StepperProps`] adds
//! `.clickable(on_select)` for completed steps, `.vertical()`, and `.error(index, message)`.
//!
//! Accessibility: an `ol`. The current step has `aria-current="step"`. The marker is hidden from
//! assistive technology, which reads the label and the state text.

use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    Prop, Renderer, Shared, add_listener, append_child, create_text, set_attribute, set_text,
};

use crate::util::{bind, bind_attr, classes, el, text_in};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Completed,
    Active,
    Upcoming,
}

impl State {
    fn of(index: usize, active: usize) -> Self {
        match index.cmp(&active) {
            std::cmp::Ordering::Less => Self::Completed,
            std::cmp::Ordering::Equal => Self::Active,
            std::cmp::Ordering::Greater => Self::Upcoming,
        }
    }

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

/// The props of [`stepper_with`]. Start from [`StepperProps::new`] and add options.
pub struct StepperProps {
    steps: Vec<String>,
    active: Prop<usize>,
    errors: Vec<Option<String>>,
    on_select: Option<Rc<dyn Fn(usize)>>,
    vertical: bool,
}

impl StepperProps {
    /// Props for a stepper over `steps`, whose current step is `active`.
    pub fn new(steps: &[&str], active: Signal<usize>) -> Self {
        Self {
            steps: steps.iter().map(|step| (*step).to_owned()).collect(),
            active: Prop::new(active),
            errors: Vec::new(),
            on_select: None,
            vertical: false,
        }
    }

    /// Makes each completed step a button. Pressing it calls `on_select` with the step's index,
    /// so the user can return to it. Upcoming steps are disabled buttons.
    #[must_use]
    pub fn clickable(mut self, on_select: impl Fn(usize) + 'static) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }

    /// Stacks the steps in a column.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Marks step `index` as failed, such as a step that did not validate. The step gets
    /// `aria-invalid="true"` and shows `message` under its label.
    #[must_use]
    pub fn error(mut self, index: usize, message: &str) -> Self {
        if self.errors.len() <= index {
            self.errors.resize(index + 1, None);
        }
        self.errors[index] = Some(message.to_owned());
        self
    }
}

/// Builds a stepper that shows step `active` as the current one.
pub fn stepper<R: Renderer>(r: &Shared<R>, steps: &[&str], active: usize) -> R::Node {
    stepper_with(r, StepperProps::new(steps, Signal::new(active)))
}

/// Builds a stepper whose current step follows `active`. Changing the signal updates the steps
/// in place: classes, `aria-current`, and markers change, and the steps are not rebuilt.
pub fn stepper_reactive<R: Renderer>(
    r: &Shared<R>,
    steps: &[&str],
    active: Signal<usize>,
) -> R::Node {
    stepper_with(r, StepperProps::new(steps, active))
}

/// Builds a stepper from `props`.
pub fn stepper_with<R: Renderer>(r: &Shared<R>, props: StepperProps) -> R::Node {
    let StepperProps {
        steps,
        active,
        errors,
        on_select,
        vertical,
    } = props;
    let list = el(
        r,
        "ol",
        &[(
            "class",
            if vertical {
                "penoos-stepper penoos-stepper--vertical"
            } else {
                "penoos-stepper"
            },
        )],
    );
    for (i, step) in steps.iter().enumerate() {
        let item = el(r, "li", &[]);
        let error = errors.get(i).cloned().flatten();
        bind_attr(r, &item, "class", move || {
            Some(classes(["penoos-step", State::of(i, active.get()).class()]))
        });
        bind_attr(r, &item, "aria-current", move || {
            (State::of(i, active.get()) == State::Active).then(|| "step".to_owned())
        });
        if error.is_some() {
            set_attribute(r, &item, "aria-invalid", "true");
        }

        let parent = match &on_select {
            Some(on_select) => {
                let button = el(
                    r,
                    "button",
                    &[("type", "button"), ("class", "penoos-step__button")],
                );
                bind_attr(r, &button, "disabled", move || {
                    (State::of(i, active.get()) != State::Completed).then(String::new)
                });
                let on_select = Rc::clone(on_select);
                add_listener(
                    r,
                    &button,
                    "click",
                    Box::new(move || {
                        if State::of(i, active.get()) == State::Completed {
                            on_select(i);
                        }
                    }),
                );
                append_child(r, &item, &button);
                button
            }
            None => item.clone(),
        };

        let marker = el(
            r,
            "span",
            &[("class", "penoos-step__marker"), ("aria-hidden", "true")],
        );
        bound_text(r, &marker, move || {
            if State::of(i, active.get()) == State::Completed {
                "✓".to_owned()
            } else {
                (i + 1).to_string()
            }
        });
        append_child(r, &parent, &marker);

        let label = el(r, "span", &[("class", "penoos-step__label")]);
        text_in(r, &label, step);
        append_child(r, &parent, &label);

        let state_text = el(r, "span", &[("class", "penoos-step__state")]);
        bound_text(r, &state_text, move || {
            State::of(i, active.get()).text().to_owned()
        });
        append_child(r, &parent, &state_text);

        if let Some(message) = &error {
            let note = el(r, "span", &[("class", "penoos-step__error")]);
            text_in(r, &note, message);
            append_child(r, &parent, &note);
        }
        append_child(r, &list, &item);
    }
    list
}

/// A text node under `parent` whose text is `text()`, updated when the signals it reads change.
fn bound_text<R: Renderer>(r: &Shared<R>, parent: &R::Node, text: impl Fn() -> String + 'static) {
    let node = create_text(r, "");
    append_child(r, parent, &node);
    bind(r, &node, move |r, node| set_text(r, node, &text()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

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

    fn button(m: &Mounted<R>, i: usize) -> RecordedNode {
        m.renderer.borrow().children(item(m, i))[0]
    }

    #[test]
    fn clickable_completed_steps_select_and_upcoming_steps_are_disabled() {
        let picked = Rc::new(std::cell::RefCell::new(Vec::new()));
        let sink = Rc::clone(&picked);
        let active = Signal::new(2);
        let m = mount(
            |r| {
                stepper_with(
                    r,
                    StepperProps::new(&["One", "Two", "Three"], active)
                        .clickable(move |i| sink.borrow_mut().push(i)),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(button(&m, 2), "disabled"),
            Some("")
        );
        RecordingRenderer::fire(&m.renderer, button(&m, 0), "click");
        RecordingRenderer::fire(&m.renderer, button(&m, 1), "click");
        assert_eq!(*picked.borrow(), [0, 1]);
        let r = m.renderer.borrow();
        let state = r.children(button(&m, 0))[2];
        assert_eq!(r.text(r.children(state)[0]), Some("Completed"));
    }

    #[test]
    fn error_marks_the_step_invalid_and_shows_the_message() {
        let m = mount(
            |r| {
                stepper_with(
                    r,
                    StepperProps::new(&["One", "Two"], Signal::new(1)).error(1, "Add a name"),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(item(&m, 1), "aria-invalid"), Some("true"));
        assert_eq!(r.attr(item(&m, 0), "aria-invalid"), None);
        let note = r.children(item(&m, 1))[3];
        assert_eq!(r.text(r.children(note)[0]), Some("Add a name"));
    }

    #[test]
    fn reactive_stepper_updates_states_in_place() {
        let active = Signal::new(0);
        let m = mount(
            |r| stepper_reactive(r, &["One", "Two", "Three"], active),
            RecordingRenderer::new(),
        );
        let first = item(&m, 0);
        active.set(2);
        assert_eq!(item(&m, 0), first, "the step nodes are reused");
        assert!(has_step_class(&m, 0, "is-completed"));
        assert!(has_step_class(&m, 2, "is-active"));
        let r = m.renderer.borrow();
        assert_eq!(r.attr(item(&m, 2), "aria-current"), Some("step"));
        assert_eq!(r.attr(item(&m, 0), "aria-current"), None);
        drop(r);
        assert_eq!(state_text(&m, 2), "Current");
        let marker = m.renderer.borrow().children(item(&m, 0))[0];
        assert_eq!(
            m.renderer
                .borrow()
                .text(m.renderer.borrow().children(marker)[0]),
            Some("✓")
        );
    }

    #[test]
    fn vertical_stepper_has_its_own_class() {
        let m = mount(
            |r| stepper_with(r, StepperProps::new(&["One"], Signal::new(0)).vertical()),
            RecordingRenderer::new(),
        );
        assert!(crate::util::has_class_attr(
            &m.renderer.borrow(),
            m.root,
            "penoos-stepper--vertical"
        ));
    }
}
