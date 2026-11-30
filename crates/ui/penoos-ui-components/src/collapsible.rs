//! Collapsible: one disclosure section whose open state lives in a `Model<bool>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `open` | required | A `Model<bool>`. Reactive both ways: a click writes it, and a write opens or closes the section. |
//! | `title` | required | The summary text. It is the control that toggles the section. |
//! | `body` | empty | A [`Slot`]: the content shown while the section is open. |
//!
//! Behavior: a click, or Enter or Space on the summary, toggles the section. The click's default
//! action is cancelled, so the browser does not toggle the section a second time and the model is
//! the only source of the open state.
//!
//! Accessibility: a native `details` and `summary`. The summary is focusable and exposes its
//! expanded state, and the browser hides the body while the section is closed.

use std::rc::Rc;

use penoos_view::{
    add_listener_with, append_child, ListenerOptions, Model, Renderer, Shared, Slot,
};

use crate::util::{bind_attr, el, html_bool, text_in};

/// Builds a collapsible section whose open state is `open`.
pub fn collapsible<R: Renderer>(
    r: &Shared<R>,
    open: Model<bool>,
    title: &str,
    body: &Slot<R>,
) -> R::Node {
    section(
        r,
        "penoos-collapsible",
        title,
        body,
        move || open.get(),
        move |next| open.set(next),
    )
    .0
}

/// A disclosure section whose open state is read by `is_open` and written by `set_open`. Returns
/// the `details` node and its `summary`. The accordion uses it for each of its sections.
pub(crate) fn section<R: Renderer>(
    r: &Shared<R>,
    class: &str,
    title: &str,
    body: &Slot<R>,
    is_open: impl Fn() -> bool + 'static,
    set_open: impl Fn(bool) + 'static,
) -> (R::Node, R::Node) {
    let details = el(r, "details", &[("class", class)]);
    let is_open = Rc::new(is_open);
    let shown = Rc::clone(&is_open);
    bind_attr(r, &details, "open", move || html_bool(shown()));

    let summary = el(r, "summary", &[]);
    text_in(r, &summary, title);
    add_listener_with(
        r,
        &summary,
        "click",
        Box::new(move || set_open(!is_open())),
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

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_reactive::Signal;
    use penoos_view::create_text;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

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
}
