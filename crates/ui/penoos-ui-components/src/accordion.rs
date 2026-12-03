//! Accordion: sections that expand and collapse, one open section or several.
//!
//! [`accordion`] is a single section with its own state. [`accordion_group`] is a list of
//! sections whose open state is a `Model<Vec<usize>>` of section indexes.
//!
//! | Function | Prop | Default | Notes |
//! |----------|------|---------|-------|
//! | `accordion` | `title` | required | The summary text. |
//! | | `body` | empty | A [`Slot`]: the content shown while open. |
//! | `accordion_group` | `mode` | `Single` | `Single`: opening a section closes the others. `Multiple`: sections open independently. |
//! | | `open` | required | A `Model<Vec<usize>>`: the open sections, sorted. Reactive both ways. |
//! | | `titles` | required | One summary per section. |
//! | | `bodies` | required | One [`Slot`] per title, in the same order. |
//! | | `disabled` | none | Set with [`accordion_group_with_disabled`]: one flag per section by position. |
//!
//! Behavior: a click, or Enter or Space on a summary, toggles that section. A disabled section's
//! summary is disabled and ignores clicks, but it stays in the arrow-key order. A group keeps its
//! model in step with the sections, so a write to `open` opens or closes the matching sections.
//! On a summary in a group, ArrowDown and ArrowUp move focus to the next or previous summary and
//! wrap at the ends, and Home and End move it to the first or last summary. Each handled key
//! cancels its default action. Modified keys are ignored.
//!
//! Accessibility: each section is a native `details` and `summary`, so the summary is focusable
//! and exposes its expanded state. Every summary stays in the tab order.
//!
//! Animation: the body sits in a `penoos-accordion__body` wrapper. The stylesheet moves its grid
//! rows from `0fr` to `1fr` on open and close. Browsers without `::details-content` open and
//! close at once, and reduced motion turns the transition off.

use std::rc::Rc;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    KeyEvent, Model, Renderer, Shared, Slot, add_key_listener, append_child, focus,
};

use crate::collapsible::section;
use crate::util::el;

/// How many sections of an [`accordion_group`] may be open at once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionMode {
    /// Opening a section closes the others.
    #[default]
    Single,
    /// Each section opens and closes on its own.
    Multiple,
}

/// A single accordion section that keeps its own open state.
pub fn accordion<R: Renderer>(r: &Shared<R>, title: &str, body: &Slot<R>) -> R::Node {
    accordion_with_disabled(r, title, body, false)
}

/// A single accordion section. When `disabled`, its summary is disabled and clicks do nothing.
pub fn accordion_with_disabled<R: Renderer>(
    r: &Shared<R>,
    title: &str,
    body: &Slot<R>,
    disabled: bool,
) -> R::Node {
    let open = Model::new(Signal::new(false));
    section(
        r,
        "penoos-accordion",
        title,
        &animated_body(body),
        move || open.get(),
        move |next| open.set(next),
        move || disabled,
    )
    .0
}

/// A list of accordion sections whose open state is `open`. `bodies` pairs with `titles` by
/// position.
pub fn accordion_group<R: Renderer>(
    r: &Shared<R>,
    mode: AccordionMode,
    open: Model<Vec<usize>>,
    titles: &[&str],
    bodies: &[Slot<R>],
) -> R::Node {
    accordion_group_with_disabled(r, mode, open, titles, bodies, &[])
}

/// Like [`accordion_group`], with `disabled` marking sections by position. A section with no
/// entry, or an entry past the end of `disabled`, is enabled.
pub fn accordion_group_with_disabled<R: Renderer>(
    r: &Shared<R>,
    mode: AccordionMode,
    open: Model<Vec<usize>>,
    titles: &[&str],
    bodies: &[Slot<R>],
    disabled: &[bool],
) -> R::Node {
    let root = el(r, "div", &[]);
    let mut summaries = Vec::with_capacity(titles.len());
    for (i, (title, body)) in titles.iter().zip(bodies).enumerate() {
        let is_disabled = disabled.get(i).copied().unwrap_or(false);
        let (details, summary) = section(
            r,
            "penoos-accordion",
            title,
            &animated_body(body),
            move || open.with(|sections| sections.contains(&i)),
            move |want| open.set(next_open(mode, &open.get(), i, want)),
            move || is_disabled,
        );
        append_child(r, &root, &details);
        summaries.push(summary);
    }
    add_header_keys(r, &Rc::new(summaries));
    root
}

/// The body wrapped in the element that the stylesheet animates.
fn animated_body<R: Renderer>(body: &Slot<R>) -> Slot<R> {
    let body = body.clone();
    Slot::new(move |r| {
        let wrap = el(r, "div", &[("class", "penoos-accordion__body")]);
        if let Some(node) = body.render(r) {
            append_child(r, &wrap, &node);
        }
        wrap
    })
}

/// Moves focus between the summaries of a group with the keys of the APG accordion pattern.
fn add_header_keys<R: Renderer>(r: &Shared<R>, summaries: &Rc<Vec<R::Node>>) {
    let count = summaries.len();
    for index in 0..count {
        let node = summaries[index].clone();
        let renderer = Shared::clone(r);
        let summaries = Rc::clone(summaries);
        add_key_listener(r, &node, move |key: &KeyEvent| {
            let Some(next) = header_target(key, index, count) else {
                return;
            };
            key.prevent_default();
            focus(&renderer, &summaries[next]);
        });
    }
}

fn header_target(key: &KeyEvent, current: usize, len: usize) -> Option<usize> {
    if len == 0 || key.ctrl || key.alt || key.meta {
        return None;
    }
    match key.key.as_str() {
        "ArrowDown" => Some((current + 1) % len),
        "ArrowUp" => Some((current + len - 1) % len),
        "Home" => Some(0),
        "End" => Some(len - 1),
        _ => None,
    }
}

fn next_open(mode: AccordionMode, current: &[usize], index: usize, want: bool) -> Vec<usize> {
    if !want {
        return current.iter().copied().filter(|&j| j != index).collect();
    }
    match mode {
        AccordionMode::Single => vec![index],
        AccordionMode::Multiple => {
            let mut next = current.to_vec();
            if !next.contains(&index) {
                next.push(index);
                next.sort_unstable();
            }
            next
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::has_class_attr;
    use penoos_ui_view::create_text;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    type R = RecordingRenderer;

    fn mount_group(mode: AccordionMode, open: Model<Vec<usize>>) -> Mounted<R> {
        mount(
            |r| {
                let bodies: Vec<Slot<R>> = ["A", "B", "C"]
                    .into_iter()
                    .map(|text| Slot::new(move |r| create_text(r, text)))
                    .collect();
                accordion_group(r, mode, open, &["One", "Two", "Three"], &bodies)
            },
            RecordingRenderer::new(),
        )
    }

    fn section(m: &Mounted<R>, i: usize) -> RecordedNode {
        m.renderer.borrow().children(m.root)[i]
    }

    fn summary(m: &Mounted<R>, i: usize) -> RecordedNode {
        m.renderer.borrow().children(section(m, i))[0]
    }

    fn is_open(m: &Mounted<R>, i: usize) -> bool {
        m.renderer.borrow().attr(section(m, i), "open").is_some()
    }

    fn open_model(sections: Vec<usize>) -> Model<Vec<usize>> {
        Model::new(Signal::new(sections))
    }

    #[test]
    fn single_section_starts_closed_and_toggles_on_click() {
        let m = mount(
            |r| {
                let body = Slot::new(|r| create_text(r, "Body"));
                accordion(r, "Details", &body)
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().tag(m.root), Some("details"));
        assert!(m.renderer.borrow().attr(m.root, "open").is_none());
        let summary = m.renderer.borrow().children(m.root)[0];
        RecordingRenderer::fire(&m.renderer, summary, "click");
        assert!(m.renderer.borrow().attr(m.root, "open").is_some());
        RecordingRenderer::fire(&m.renderer, summary, "click");
        assert!(m.renderer.borrow().attr(m.root, "open").is_none());
    }

    #[test]
    fn each_body_sits_in_the_element_the_stylesheet_animates() {
        let m = mount_group(AccordionMode::Single, open_model(vec![]));
        let body = m.renderer.borrow().children(section(&m, 1))[1];
        let r = m.renderer.borrow();
        assert!(has_class_attr(&r, body, "penoos-accordion__body"));
        assert_eq!(r.text(r.children(body)[0]), Some("B"));
    }

    #[test]
    fn summary_click_cancels_the_native_toggle() {
        let m = mount_group(AccordionMode::Single, open_model(vec![]));
        let options = m
            .renderer
            .borrow()
            .listener_options(summary(&m, 0), "click");
        assert_eq!(options.map(|o| o.prevent_default), Some(true));
    }

    fn press(m: &Mounted<R>, i: usize, key: &str) -> KeyEvent {
        let event = KeyEvent::new(key);
        RecordingRenderer::fire_key_event(&m.renderer, summary(m, i), &event);
        event
    }

    #[test]
    fn arrow_keys_move_focus_between_summaries_and_wrap() {
        let m = mount_group(AccordionMode::Multiple, open_model(vec![]));
        let event = press(&m, 0, "ArrowDown");
        assert!(event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(summary(&m, 1)));
        press(&m, 2, "ArrowDown");
        assert_eq!(m.renderer.borrow().focused(), Some(summary(&m, 0)));
        press(&m, 0, "ArrowUp");
        assert_eq!(m.renderer.borrow().focused(), Some(summary(&m, 2)));
    }

    #[test]
    fn home_and_end_move_focus_to_the_first_and_last_summary() {
        let m = mount_group(AccordionMode::Single, open_model(vec![]));
        let event = press(&m, 1, "End");
        assert!(event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), Some(summary(&m, 2)));
        press(&m, 2, "Home");
        assert_eq!(m.renderer.borrow().focused(), Some(summary(&m, 0)));
    }

    #[test]
    fn modified_and_unrelated_keys_leave_focus_alone() {
        let m = mount_group(AccordionMode::Single, open_model(vec![]));
        let mut ctrl_down = KeyEvent::new("ArrowDown");
        ctrl_down.ctrl = true;
        RecordingRenderer::fire_key_event(&m.renderer, summary(&m, 0), &ctrl_down);
        assert!(!ctrl_down.is_default_prevented());
        let enter = press(&m, 0, "Enter");
        assert!(!enter.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    #[test]
    fn single_mode_opening_a_section_closes_the_others() {
        let open = open_model(vec![]);
        let m = mount_group(AccordionMode::Single, open);
        RecordingRenderer::fire(&m.renderer, summary(&m, 0), "click");
        assert_eq!(open.get(), vec![0]);
        RecordingRenderer::fire(&m.renderer, summary(&m, 1), "click");
        assert_eq!(open.get(), vec![1]);
        assert!(!is_open(&m, 0));
        assert!(is_open(&m, 1));
    }

    #[test]
    fn single_mode_closing_the_open_section_leaves_none_open() {
        let open = open_model(vec![2]);
        let m = mount_group(AccordionMode::Single, open);
        RecordingRenderer::fire(&m.renderer, summary(&m, 2), "click");
        assert!(open.get().is_empty());
    }

    #[test]
    fn multiple_mode_keeps_sections_open_independently() {
        let open = open_model(vec![]);
        let m = mount_group(AccordionMode::Multiple, open);
        RecordingRenderer::fire(&m.renderer, summary(&m, 1), "click");
        RecordingRenderer::fire(&m.renderer, summary(&m, 0), "click");
        assert_eq!(open.get(), vec![0, 1]);
        RecordingRenderer::fire(&m.renderer, summary(&m, 1), "click");
        assert_eq!(open.get(), vec![0]);
    }

    #[test]
    fn model_write_opens_the_matching_sections() {
        let open = open_model(vec![]);
        let m = mount_group(AccordionMode::Multiple, open);
        open.set(vec![0, 2]);
        assert!(is_open(&m, 0));
        assert!(!is_open(&m, 1));
        assert!(is_open(&m, 2));
    }

    #[test]
    fn disabled_section_ignores_clicks_and_exposes_disabled_state() {
        let open = open_model(vec![]);
        let m = mount(
            |r| {
                let bodies: Vec<Slot<R>> = ["A", "B", "C"]
                    .into_iter()
                    .map(|text| Slot::new(move |r| create_text(r, text)))
                    .collect();
                accordion_group_with_disabled(
                    r,
                    AccordionMode::Multiple,
                    open,
                    &["One", "Two", "Three"],
                    &bodies,
                    &[false, true],
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(summary(&m, 1), "disabled"),
            Some("")
        );
        assert_eq!(
            m.renderer.borrow().attr(summary(&m, 1), "aria-disabled"),
            Some("true")
        );
        assert_eq!(m.renderer.borrow().attr(summary(&m, 0), "disabled"), None);
        RecordingRenderer::fire(&m.renderer, summary(&m, 1), "click");
        assert!(open.get().is_empty());
        RecordingRenderer::fire(&m.renderer, summary(&m, 0), "click");
        assert_eq!(open.get(), vec![0]);
    }
}
