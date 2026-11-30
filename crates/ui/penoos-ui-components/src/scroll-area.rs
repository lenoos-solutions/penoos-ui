//! Scroll area: a box that scrolls its content when the content is larger than the box.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | none | When set, the area is a `role="region"` landmark with this name. Set it only when the region is worth a landmark. |
//! | `overflowing` | none | Reactive `Signal<bool>`. The area is a tab stop (`tabindex="0"`) while this is `true`. The host measures the layout and sets it. |
//! | body slot | none | The content, rendered inside the scrolling box. |
//!
//! Behavior: a focused scroll container scrolls with the arrow keys, Page Up and Page Down,
//! Home, and End, and with the wheel or touch drag. The browser does this, so there is no key
//! handler. When `overflowing` is not set, the area is always a tab stop, because the framework
//! cannot measure the layout and a scrollable region must be reachable by keyboard.
//!
//! Accessibility: a labelled area is a landmark that screen readers list by name. An area with
//! no overflow is not a tab stop, so keyboard users do not stop on nothing.

use penoos_reactive::Signal;
use penoos_view::{append_child, set_attribute, Prop, Renderer, Shared, Slot};

use crate::util::{bind_attr, el};

/// The props of [`scroll_area`].
#[derive(Default)]
pub struct ScrollAreaProps {
    label: Option<String>,
    overflowing: Option<Prop<bool>>,
}

impl ScrollAreaProps {
    /// Props for an area with no label and no overflow signal.
    pub fn new() -> Self {
        Self::default()
    }

    /// Names the area as a region landmark.
    #[must_use]
    pub fn label(mut self, label: &str) -> Self {
        self.label = Some(label.to_owned());
        self
    }

    /// Binds the tab stop to whether the content overflows the box.
    #[must_use]
    pub fn overflowing(mut self, overflowing: Signal<bool>) -> Self {
        self.overflowing = Some(Prop::new(overflowing));
        self
    }
}

/// Builds a scroll area around `body`.
pub fn scroll_area<R: Renderer>(r: &Shared<R>, props: ScrollAreaProps, body: &Slot<R>) -> R::Node {
    let ScrollAreaProps { label, overflowing } = props;
    let node = el(r, "div", &[("class", "penoos-scroll-area")]);
    if let Some(label) = &label {
        set_attribute(r, &node, "role", "region");
        set_attribute(r, &node, "aria-label", label);
    }
    match overflowing {
        Some(overflowing) => {
            bind_attr(r, &node, "tabindex", move || {
                overflowing.get().then(|| "0".to_owned())
            });
        }
        None => set_attribute(r, &node, "tabindex", "0"),
    }
    if let Some(content) = body.render(r) {
        append_child(r, &node, &content);
    }
    node
}

#[cfg(test)]
mod tests {
    use penoos_view::testing::RecordingRenderer;
    use penoos_view::{create_text, mount, Mounted};

    use super::*;

    fn build(props: ScrollAreaProps, body: Slot<RecordingRenderer>) -> Mounted<RecordingRenderer> {
        mount(|r| scroll_area(r, props, &body), RecordingRenderer::new())
    }

    #[test]
    fn labelled_area_is_a_named_region() {
        let m = build(ScrollAreaProps::new().label("Chat history"), Slot::empty());
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("region"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Chat history"));
    }

    #[test]
    fn unlabelled_area_is_not_a_landmark() {
        let m = build(ScrollAreaProps::new(), Slot::empty());
        assert_eq!(m.renderer.borrow().attr(m.root, "role"), None);
    }

    #[test]
    fn without_an_overflow_signal_the_area_is_always_a_tab_stop() {
        let m = build(ScrollAreaProps::new(), Slot::empty());
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), Some("0"));
    }

    #[test]
    fn overflow_signal_adds_and_removes_the_tab_stop() {
        let overflowing = Signal::new(false);
        let m = build(
            ScrollAreaProps::new().overflowing(overflowing),
            Slot::empty(),
        );
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), None);

        overflowing.set(true);
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), Some("0"));

        overflowing.set(false);
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), None);
    }

    #[test]
    fn body_slot_renders_inside_the_scrolling_box() {
        let body = Slot::new(|r| create_text(r, "Long text"));
        let m = build(ScrollAreaProps::new(), body);
        let r = m.renderer.borrow();
        let children = r.children(m.root);
        assert_eq!(children.len(), 1);
        assert_eq!(r.text(children[0]), Some("Long text"));
    }
}
