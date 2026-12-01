//! Scroll area: a box that scrolls its content when the content is larger than the box.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | none | When set, the area is a `role="region"` landmark with this name. Set it only when the region is worth a landmark. |
//! | `overflowing` | none | Reactive `Signal<bool>`. The area is a tab stop (`tabindex="0"`) while this is `true`. The component measures the layout on build and on each scroll, and writes it. |
//! | `axis` | `Both` | [`ScrollAxis`]: `Horizontal` or `Vertical` scrolls one way only. |
//! | `max_size` | none | The largest height in pixels (the width for `Horizontal`). The area scrolls beyond it. |
//! | `on_reach_end` | none | Runs on each scroll that reaches the end of the content, for infinite lists. |
//! | `scroll_to_bottom` | none | The label of a button that scrolls the content to its end. |
//! | body slot | none | The content, rendered inside the scrolling box. |
//!
//! Behavior: a focused scroll container scrolls with the arrow keys, Page Up and Page Down,
//! Home, and End, and with the wheel or touch drag. The browser does this, so there is no key
//! handler. When `overflowing` is not set, the area is always a tab stop, because a scrollable
//! region must be reachable by keyboard.
//!
//! Accessibility: a labelled area is a landmark that screen readers list by name. An area with
//! no overflow is not a tab stop, so keyboard users do not stop on nothing.

use std::cell::RefCell;
use std::rc::Rc;

use penoos_reactive::Signal;
use penoos_view::{
    add_listener, append_child, on_mount, scroll_metrics, set_attribute, set_scroll_top, set_style,
    Renderer, ScrollMetrics, Shared, Slot,
};

use crate::util::{bind_attr, classes, el, html_bool, text_in};

/// How far short of the end, in pixels, a scroll still counts as having reached it.
const REACH_END_TOLERANCE_PX: f64 = 1.0;

/// The directions in which an area scrolls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollAxis {
    /// Both directions. The browser decides which scrollbars show.
    #[default]
    Both,
    /// Only sideways. The vertical overflow is hidden.
    Horizontal,
    /// Only up and down. The horizontal overflow is hidden.
    Vertical,
}

impl ScrollAxis {
    fn class(self) -> &'static str {
        match self {
            Self::Both => "",
            Self::Horizontal => "penoos-scroll-area--horizontal",
            Self::Vertical => "penoos-scroll-area--vertical",
        }
    }
}

/// The props of [`scroll_area`].
#[derive(Default)]
pub struct ScrollAreaProps {
    label: Option<String>,
    overflowing: Option<Signal<bool>>,
    axis: ScrollAxis,
    max_size: Option<u32>,
    on_reach_end: Option<Box<dyn FnMut()>>,
    scroll_to_bottom: Option<String>,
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

    /// Binds the tab stop to whether the content overflows the box. The component writes the
    /// signal after it measures the layout, on build and on each scroll. Each axis is measured:
    /// `Vertical` checks the height, `Horizontal` the width, and `Both` either one.
    #[must_use]
    pub fn overflowing(mut self, overflowing: Signal<bool>) -> Self {
        self.overflowing = Some(overflowing);
        self
    }

    /// Scrolls only along `axis`.
    #[must_use]
    pub fn axis(mut self, axis: ScrollAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Limits the box to `pixels`: its height, or its width for a `Horizontal` area. Content
    /// beyond the limit scrolls.
    #[must_use]
    pub fn max_size(mut self, pixels: u32) -> Self {
        self.max_size = Some(pixels);
        self
    }

    /// Runs `handler` on each scroll that reaches the end of the content, so an infinite list
    /// can load the next page.
    #[must_use]
    pub fn on_reach_end(mut self, handler: impl FnMut() + 'static) -> Self {
        self.on_reach_end = Some(Box::new(handler));
        self
    }

    /// Adds a button, with this label, that scrolls the content to its end. It is hidden while
    /// `overflowing` is `false`.
    #[must_use]
    pub fn scroll_to_bottom(mut self, label: &str) -> Self {
        self.scroll_to_bottom = Some(label.to_owned());
        self
    }
}

/// Whether a scroll position is at the end of the content.
fn at_end(metrics: ScrollMetrics) -> bool {
    metrics.top + metrics.client >= metrics.height - REACH_END_TOLERANCE_PX
}

/// Builds a scroll area around `body`.
pub fn scroll_area<R: Renderer>(r: &Shared<R>, props: ScrollAreaProps, body: &Slot<R>) -> R::Node {
    let ScrollAreaProps {
        label,
        overflowing,
        axis,
        max_size,
        on_reach_end,
        scroll_to_bottom,
    } = props;
    let node = el(
        r,
        "div",
        &[("class", &classes(["penoos-scroll-area", axis.class()]))],
    );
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
    if let Some(max) = max_size {
        let property = if axis == ScrollAxis::Horizontal {
            "max-width"
        } else {
            "max-height"
        };
        set_style(r, &node, property, &format!("{max}px"));
    }
    if let Some(content) = body.render(r) {
        append_child(r, &node, &content);
    }

    let measure: Option<Rc<dyn Fn()>> = overflowing.map(|flag| {
        let (r, node) = (Shared::clone(r), node.clone());
        Rc::new(move || {
            let metrics = scroll_metrics(&r, &node);
            let vertical = metrics.height > metrics.client;
            let horizontal = metrics.scroll_width > metrics.client_width;
            flag.set(match axis {
                ScrollAxis::Both => vertical || horizontal,
                ScrollAxis::Horizontal => horizontal,
                ScrollAxis::Vertical => vertical,
            });
        }) as Rc<dyn Fn()>
    });
    if let Some(measure) = &measure {
        let on_build = Rc::clone(measure);
        on_mount(move || on_build());
    }
    let reach_end = on_reach_end.map(|handler| Rc::new(RefCell::new(handler)));
    if measure.is_some() || reach_end.is_some() {
        let (r_scroll, node_scroll) = (Shared::clone(r), node.clone());
        let measure_on_scroll = measure.clone();
        add_listener(
            r,
            &node,
            "scroll",
            Box::new(move || {
                if let Some(measure) = &measure_on_scroll {
                    measure();
                }
                if let Some(handler) = &reach_end {
                    if at_end(scroll_metrics(&r_scroll, &node_scroll)) {
                        (handler.borrow_mut())();
                    }
                }
            }),
        );
    }

    if let Some(label) = &scroll_to_bottom {
        let button = el(
            r,
            "button",
            &[
                ("type", "button"),
                ("class", "penoos-scroll-area__to-bottom"),
            ],
        );
        text_in(r, &button, label);
        if let Some(flag) = overflowing {
            bind_attr(r, &button, "hidden", move || html_bool(!flag.get()));
        }
        let (r_click, node_click, measure_click) =
            (Shared::clone(r), node.clone(), measure.clone());
        add_listener(
            r,
            &button,
            "click",
            Box::new(move || {
                let metrics = scroll_metrics(&r_click, &node_click);
                set_scroll_top(&r_click, &node_click, metrics.height);
                if let Some(measure) = &measure_click {
                    measure();
                }
            }),
        );
        append_child(r, &node, &button);
    }
    node
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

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

    fn metrics(top: f64, client: f64, height: f64) -> ScrollMetrics {
        ScrollMetrics {
            top,
            client,
            height,
            ..ScrollMetrics::default()
        }
    }

    fn sideways(scroll_width: f64, client_width: f64) -> ScrollMetrics {
        ScrollMetrics {
            scroll_width,
            client_width,
            ..ScrollMetrics::default()
        }
    }

    #[test]
    fn axis_and_max_size_set_the_class_and_the_limit() {
        let m = build(
            ScrollAreaProps::new()
                .axis(ScrollAxis::Horizontal)
                .max_size(320),
            Slot::empty(),
        );
        let r = m.renderer.borrow();
        assert!(crate::util::has_class_attr(
            &r,
            m.root,
            "penoos-scroll-area--horizontal"
        ));
        assert_eq!(r.style(m.root, "max-width"), Some("320px"));
        assert_eq!(r.style(m.root, "max-height"), None);

        let vertical = build(
            ScrollAreaProps::new()
                .axis(ScrollAxis::Vertical)
                .max_size(200),
            Slot::empty(),
        );
        let r = vertical.renderer.borrow();
        assert!(crate::util::has_class_attr(
            &r,
            vertical.root,
            "penoos-scroll-area--vertical"
        ));
        assert_eq!(r.style(vertical.root, "max-height"), Some("200px"));
    }

    #[test]
    fn the_scroll_event_reports_reaching_the_end_only_at_the_bottom() {
        let reached = Rc::new(Cell::new(0));
        let seen = Rc::clone(&reached);
        let m = build(
            ScrollAreaProps::new().on_reach_end(move || seen.set(seen.get() + 1)),
            Slot::empty(),
        );
        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, metrics(0.0, 100.0, 500.0));
        RecordingRenderer::fire(&m.renderer, m.root, "scroll");
        assert_eq!(reached.get(), 0);

        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, metrics(400.0, 100.0, 500.0));
        RecordingRenderer::fire(&m.renderer, m.root, "scroll");
        assert_eq!(reached.get(), 1);
    }

    #[test]
    fn overflow_is_measured_on_build_and_on_each_scroll() {
        let overflowing = Signal::new(false);
        let m = build(
            ScrollAreaProps::new().overflowing(overflowing),
            Slot::empty(),
        );
        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, metrics(0.0, 100.0, 500.0));
        m.run_mount_hooks();
        assert!(overflowing.get());
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), Some("0"));

        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, metrics(0.0, 600.0, 500.0));
        RecordingRenderer::fire(&m.renderer, m.root, "scroll");
        assert!(!overflowing.get());
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), None);
    }

    #[test]
    fn horizontal_area_measures_the_width_and_ignores_vertical_overflow() {
        let overflowing = Signal::new(false);
        let m = build(
            ScrollAreaProps::new()
                .axis(ScrollAxis::Horizontal)
                .overflowing(overflowing),
            Slot::empty(),
        );
        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, metrics(0.0, 100.0, 900.0));
        m.run_mount_hooks();
        assert!(
            !overflowing.get(),
            "tall content does not overflow a horizontal area"
        );

        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, sideways(640.0, 320.0));
        RecordingRenderer::fire(&m.renderer, m.root, "scroll");
        assert!(overflowing.get());
        assert_eq!(m.renderer.borrow().attr(m.root, "tabindex"), Some("0"));
    }

    #[test]
    fn both_axes_overflow_when_either_axis_does() {
        let overflowing = Signal::new(false);
        let m = build(
            ScrollAreaProps::new().overflowing(overflowing),
            Slot::empty(),
        );
        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, sideways(640.0, 320.0));
        m.run_mount_hooks();
        assert!(overflowing.get(), "wide content overflows the Both area");

        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, metrics(0.0, 100.0, 50.0));
        RecordingRenderer::fire(&m.renderer, m.root, "scroll");
        assert!(!overflowing.get());
    }

    #[test]
    fn scroll_to_bottom_button_moves_to_the_end_of_the_content() {
        let overflowing = Signal::new(true);
        let m = build(
            ScrollAreaProps::new()
                .overflowing(overflowing)
                .scroll_to_bottom("Latest"),
            Slot::empty(),
        );
        m.renderer
            .borrow_mut()
            .set_scroll_metrics(m.root, metrics(0.0, 100.0, 500.0));
        let button = m.renderer.borrow().children(m.root)[0];
        assert_eq!(
            m.renderer
                .borrow()
                .text(m.renderer.borrow().children(button)[0]),
            Some("Latest")
        );

        RecordingRenderer::fire(&m.renderer, button, "click");
        assert_eq!(m.renderer.borrow().scroll_metrics(&m.root).top, 400.0);

        overflowing.set(false);
        assert_eq!(m.renderer.borrow().attr(button, "hidden"), Some(""));
    }
}
