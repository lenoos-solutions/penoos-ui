//! Collapsible: one disclosure section whose open state lives in a `Model<bool>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `open` | required | A `Model<bool>`. Reactive both ways: a click writes it, and a write opens or closes the section. |
//! | `title` | required | The summary text. It is the control that toggles the section. |
//! | `body` | empty | A [`Slot`]: the content shown while the section is open. |
//!
//! [`collapsible_with`] takes [`CollapsibleProps`] for the other options. Without a model the
//! section is read-only: it follows its `Prop<bool>` and clicks do nothing. A disabled section
//! ignores clicks. With `preview_lines`, the body stays visible but clamped to that many lines
//! until the section is expanded, and the toggle is a button with `aria-expanded`.
//!
//! Behavior: a click, or Enter or Space on the summary, toggles the section. The click's default
//! action is cancelled, so the browser does not toggle the section a second time and the model is
//! the only source of the open state.
//!
//! Accessibility: a native `details` and `summary`. The summary is focusable and exposes its
//! expanded state, and the browser hides the body while the section is closed.

use std::rc::Rc;

use penoos_ui_reactive::{Signal, untrack};
use penoos_ui_view::{
    ListenerOptions, Model, Prop, Renderer, Shared, Slot, add_listener, add_listener_with,
    append_child, set_class, set_style,
};

use crate::util::{aria_bool, bind, bind_attr, el, html_bool, text_in};

/// Builds a collapsible section whose open state is `open`.
pub fn collapsible<R: Renderer>(
    r: &Shared<R>,
    open: Model<bool>,
    title: &str,
    body: &Slot<R>,
) -> R::Node {
    collapsible_with(
        r,
        CollapsibleProps::new(open.prop(), title, body).model(open),
    )
}

/// The props of [`collapsible_with`].
pub struct CollapsibleProps<'a, R: Renderer> {
    open: Prop<bool>,
    model: Option<Model<bool>>,
    title: &'a str,
    body: &'a Slot<R>,
    disabled: Prop<bool>,
    preview_lines: Option<u32>,
}

impl<'a, R: Renderer> CollapsibleProps<'a, R> {
    /// Props for a read-only section: it shows `open` and ignores clicks until [`Self::model`]
    /// makes it write back.
    pub fn new(open: Prop<bool>, title: &'a str, body: &'a Slot<R>) -> Self {
        Self {
            open,
            model: None,
            title,
            body,
            disabled: Prop::new(Signal::new(false)),
            preview_lines: None,
        }
    }

    /// Makes the section write its open state to `model`, so clicks toggle it.
    #[must_use]
    pub fn model(mut self, model: Model<bool>) -> Self {
        self.model = Some(model);
        self
    }

    /// Binds `disabled` to the parent's signal. A disabled section ignores clicks.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Prop::new(disabled);
        self
    }

    /// Shows a clamped preview of the body, `lines` lines tall, until the section is expanded.
    /// The toggle is then a button with `aria-expanded`, because a native `details` hides its
    /// body when closed. Zero is treated as one line.
    #[must_use]
    pub fn preview_lines(mut self, lines: u32) -> Self {
        self.preview_lines = Some(lines.max(1));
        self
    }
}

/// Builds a collapsible section from its props.
pub fn collapsible_with<R: Renderer>(r: &Shared<R>, props: CollapsibleProps<'_, R>) -> R::Node {
    let CollapsibleProps {
        open,
        model,
        title,
        body,
        disabled,
        preview_lines,
    } = props;
    let set_open = move |next: bool| {
        if let Some(model) = model {
            model.set(next);
        }
    };
    match preview_lines {
        None => {
            section(
                r,
                "penoos-collapsible",
                title,
                body,
                move || open.get(),
                set_open,
                move || disabled.get(),
            )
            .0
        }
        Some(lines) => preview(r, open, title, body, set_open, disabled, lines),
    }
}

/// A disclosure section whose open state is read by `is_open` and written by `set_open`. Returns
/// the `details` node and its `summary`. The accordion uses it for each of its sections.
/// `disabled` is read on each click, so a disabled section ignores clicks and shows its summary
/// as disabled.
pub(crate) fn section<R: Renderer>(
    r: &Shared<R>,
    class: &str,
    title: &str,
    body: &Slot<R>,
    is_open: impl Fn() -> bool + 'static,
    set_open: impl Fn(bool) + 'static,
    disabled: impl Fn() -> bool + 'static,
) -> (R::Node, R::Node) {
    let details = el(r, "details", &[("class", class)]);
    let is_open = Rc::new(is_open);
    let shown = Rc::clone(&is_open);
    bind_attr(r, &details, "open", move || html_bool(shown()));

    let disabled = Rc::new(disabled);
    let summary = el(r, "summary", &[]);
    text_in(r, &summary, title);
    let shown_disabled = Rc::clone(&disabled);
    let click_disabled = Rc::clone(&disabled);
    bind_attr(r, &summary, "disabled", move || html_bool(shown_disabled()));
    bind_attr(r, &summary, "aria-disabled", move || aria_bool(disabled()));
    add_listener_with(
        r,
        &summary,
        "click",
        Box::new(move || {
            if !click_disabled() {
                set_open(!is_open());
            }
        }),
        ListenerOptions {
            prevent_default: true,
            ..ListenerOptions::default()
        },
    );
    append_child(r, &details, &summary);

    if let Some(node) = body.render(r) {
        append_child(r, &details, &node);
    }
    (details, summary)
}

/// The preview variant: a toggle button and a body that is clamped while the section is closed.
fn preview<R: Renderer>(
    r: &Shared<R>,
    open: Prop<bool>,
    title: &str,
    body: &Slot<R>,
    set_open: impl Fn(bool) + 'static,
    disabled: Prop<bool>,
    lines: u32,
) -> R::Node {
    let root = el(
        r,
        "div",
        &[("class", "penoos-collapsible penoos-collapsible--preview")],
    );
    let toggle = el(
        r,
        "button",
        &[("type", "button"), ("class", "penoos-collapsible__toggle")],
    );
    text_in(r, &toggle, title);
    bind_attr(r, &toggle, "aria-expanded", move || {
        Some(if open.get() { "true" } else { "false" }.to_owned())
    });
    bind_attr(r, &toggle, "disabled", move || html_bool(disabled.get()));
    add_listener(
        r,
        &toggle,
        "click",
        Box::new(move || {
            if !untrack(|| disabled.get()) {
                set_open(!untrack(|| open.get()));
            }
        }),
    );
    append_child(r, &root, &toggle);

    let content = el(r, "div", &[("class", "penoos-collapsible__body")]);
    bind(r, &content, move |r, node| {
        let expanded = open.get();
        set_class(r, node, "is-clamped", !expanded);
        set_style(
            r,
            node,
            "-webkit-line-clamp",
            &if expanded {
                String::new()
            } else {
                lines.to_string()
            },
        );
    });
    if let Some(node) = body.render(r) {
        append_child(r, &content, &node);
    }
    append_child(r, &root, &content);
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::create_text;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    type R = RecordingRenderer;

    fn fixture(open: bool) -> (Mounted<R>, Model<bool>) {
        let model = Model::new(Signal::new(open));
        let m = mount(
            |r| {
                let body = Slot::new(|r| create_text(r, "Body"));
                collapsible(r, model, "Title", &body)
            },
            RecordingRenderer::new(),
        );
        (m, model)
    }

    fn summary(m: &Mounted<R>) -> RecordedNode {
        m.renderer.borrow().children(m.root)[0]
    }

    fn is_open(m: &Mounted<R>) -> bool {
        m.renderer.borrow().attr(m.root, "open").is_some()
    }

    #[test]
    fn section_opens_when_the_model_is_true() {
        assert!(!is_open(&fixture(false).0));
        assert!(is_open(&fixture(true).0));
    }

    #[test]
    fn body_is_rendered_after_the_summary() {
        let (m, _) = fixture(false);
        let r = m.renderer.borrow();
        assert_eq!(r.children(m.root).len(), 2);
        assert_eq!(r.text(r.children(m.root)[1]), Some("Body"));
    }

    #[test]
    fn click_on_summary_toggles_the_model() {
        let (m, model) = fixture(false);
        RecordingRenderer::fire(&m.renderer, summary(&m), "click");
        assert!(model.get());
        assert!(is_open(&m));
        RecordingRenderer::fire(&m.renderer, summary(&m), "click");
        assert!(!model.get());
        assert!(!is_open(&m));
    }

    #[test]
    fn summary_click_cancels_the_native_toggle() {
        let (m, _) = fixture(false);
        let options = m.renderer.borrow().listener_options(summary(&m), "click");
        assert_eq!(options.map(|o| o.prevent_default), Some(true));
    }

    #[test]
    fn model_write_opens_and_closes_the_section() {
        let (m, model) = fixture(false);
        model.set(true);
        assert!(is_open(&m));
        model.set(false);
        assert!(!is_open(&m));
    }

    #[test]
    fn read_only_section_follows_the_prop_and_ignores_clicks() {
        let signal = Signal::new(false);
        let m = mount(
            |r| {
                let body = Slot::new(|r| create_text(r, "Body"));
                collapsible_with(r, CollapsibleProps::new(Prop::new(signal), "Title", &body))
            },
            RecordingRenderer::new(),
        );
        RecordingRenderer::fire(&m.renderer, summary(&m), "click");
        assert!(!signal.get(), "a read-only section does not write");
        assert!(!is_open(&m));
        signal.set(true);
        assert!(is_open(&m));
    }

    #[test]
    fn disabled_section_ignores_clicks_and_exposes_disabled_state() {
        let model = Model::new(Signal::new(false));
        let disabled = Signal::new(true);
        let m = mount(
            |r| {
                let body = Slot::new(|r| create_text(r, "Body"));
                collapsible_with(
                    r,
                    CollapsibleProps::new(model.prop(), "Title", &body)
                        .model(model)
                        .disabled(disabled),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(summary(&m), "disabled"), Some(""));
        assert_eq!(
            m.renderer.borrow().attr(summary(&m), "aria-disabled"),
            Some("true")
        );
        RecordingRenderer::fire(&m.renderer, summary(&m), "click");
        assert!(!model.get());
        disabled.set(false);
        RecordingRenderer::fire(&m.renderer, summary(&m), "click");
        assert!(model.get(), "re-enabling the section lets clicks through");
    }

    #[test]
    fn preview_clamps_the_body_until_the_section_is_expanded() {
        let model = Model::new(Signal::new(false));
        let m = mount(
            |r| {
                let body = Slot::new(|r| create_text(r, "Long text"));
                collapsible_with(
                    r,
                    CollapsibleProps::new(model.prop(), "Show more", &body)
                        .model(model)
                        .preview_lines(2),
                )
            },
            RecordingRenderer::new(),
        );
        let (toggle, content) = {
            let r = m.renderer.borrow();
            (r.children(m.root)[0], r.children(m.root)[1])
        };
        assert_eq!(
            m.renderer.borrow().attr(toggle, "aria-expanded"),
            Some("false")
        );
        assert!(m.renderer.borrow().has_class(content, "is-clamped"));
        assert_eq!(
            m.renderer.borrow().style(content, "-webkit-line-clamp"),
            Some("2")
        );
        RecordingRenderer::fire(&m.renderer, toggle, "click");
        assert!(model.get());
        assert!(!m.renderer.borrow().has_class(content, "is-clamped"));
        assert_eq!(
            m.renderer.borrow().style(content, "-webkit-line-clamp"),
            None
        );
        assert_eq!(
            m.renderer.borrow().attr(toggle, "aria-expanded"),
            Some("true")
        );
    }
}
