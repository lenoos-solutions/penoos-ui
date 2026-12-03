//! Progress: a determinate or indeterminate progress bar.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `label` | required | The accessible name. |
//! | `value` | none | A reactive `Signal<f64>` from 0 to `max`. `None` means indeterminate. |
//! | `max` | `100` | Must be finite and above zero; otherwise `100` is used. |
//! | `buffer` | none | A reactive `Signal<f64>` for content loaded ahead of the value. It is a second bar behind the value. |
//! | `segments` | none | Draws this many segments, filled up to the value. For the steps of a wizard. |
//! | `announce` | `false` | Adds a polite live region that reads "n percent" when the value changes by 10 points or more. |
//!
//! Accessibility: `role="progressbar"` with `aria-valuenow` (omitted when indeterminate). Out of
//! range values are clamped, so the bar never overflows its track. With `announce`, the bar and
//! the live region are wrapped in a `<span>`, which becomes the root.

use std::cell::Cell;

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    Prop, Renderer, Shared, append_child, create_text, set_attribute, set_class, set_style,
    set_text,
};

use crate::util::{bind, bind_attr, el};

/// The points a value must move by before a live announcement is made.
const ANNOUNCE_STEP: f64 = 10.0;

/// The props of [`progress_with`].
pub struct ProgressProps {
    label: String,
    value: Option<Signal<f64>>,
    max: f64,
    buffer: Option<Signal<f64>>,
    segments: Option<usize>,
    announce: bool,
}

impl ProgressProps {
    /// Props for a bar named `label`. `value` runs from 0 to `max`; `None` is indeterminate.
    pub fn new(label: &str, value: Option<Signal<f64>>, max: f64) -> Self {
        Self {
            label: label.to_owned(),
            value,
            max,
            buffer: None,
            segments: None,
            announce: false,
        }
    }

    /// Adds a buffer value, drawn as a second bar behind the value.
    #[must_use]
    pub fn buffer(mut self, value: Signal<f64>) -> Self {
        self.buffer = Some(value);
        self
    }

    /// Draws `count` segments filled up to the value. A count of zero is ignored.
    #[must_use]
    pub fn segments(mut self, count: usize) -> Self {
        self.segments = (count > 0).then_some(count);
        self
    }

    /// Adds a polite live region that reads the percentage when the value changes by 10 points or
    /// more.
    #[must_use]
    pub fn announce(mut self, on: bool) -> Self {
        self.announce = on;
        self
    }
}

/// Builds a progress bar named `label`. `value` runs from 0 to `max`; `None` is indeterminate.
pub fn progress<R: Renderer>(
    r: &Shared<R>,
    label: &str,
    value: Option<Signal<f64>>,
    max: f64,
) -> R::Node {
    progress_with(r, ProgressProps::new(label, value, max))
}

/// Builds a progress bar from its props.
pub fn progress_with<R: Renderer>(r: &Shared<R>, props: ProgressProps) -> R::Node {
    let ProgressProps {
        label,
        value,
        max,
        buffer,
        segments,
        announce,
    } = props;
    let max = if max.is_finite() && max > 0.0 {
        max
    } else {
        100.0
    };
    let node = el(
        r,
        "div",
        &[
            ("role", "progressbar"),
            ("aria-label", &label),
            ("aria-valuemin", "0"),
            ("class", "penoos-progress"),
        ],
    );
    set_attribute(r, &node, "aria-valuemax", &max.to_string());

    let value = value.map(Prop::new);
    let current = move || {
        value
            .map(|v| v.get().clamp(0.0, max))
            .filter(|v| v.is_finite())
    };

    if let Some(buffer) = buffer {
        let behind = el(
            r,
            "div",
            &[
                ("class", "penoos-progress__buffer"),
                ("aria-hidden", "true"),
            ],
        );
        let buffer = Prop::new(buffer);
        bind(r, &behind, move |r, bar| {
            let width = buffer.get().clamp(0.0, max);
            let width = if width.is_finite() { width } else { 0.0 };
            set_style(r, bar, "width", &format!("{}%", width / max * 100.0));
        });
        append_child(r, &node, &behind);
    }

    let bar = el(
        r,
        "div",
        &[("class", "penoos-progress__bar"), ("aria-hidden", "true")],
    );
    append_child(r, &node, &bar);
    bind_attr(r, &node, "aria-valuenow", move || {
        current().map(|v| v.to_string())
    });
    bind(r, &bar, move |r, bar| match current() {
        Some(v) => set_style(r, bar, "width", &format!("{}%", v / max * 100.0)),
        None => set_style(r, bar, "width", ""),
    });
    bind(r, &node, move |r, node| {
        set_class(r, node, "is-indeterminate", current().is_none());
    });

    if let Some(count) = segments {
        let steps = el(
            r,
            "div",
            &[
                ("class", "penoos-progress__segments"),
                ("aria-hidden", "true"),
            ],
        );
        for index in 0..count {
            let step = el(r, "span", &[("class", "penoos-progress__segment")]);
            bind(r, &step, move |r, node| {
                let filled = current().is_some_and(|v| (index as f64) < v / max * count as f64);
                set_class(r, node, "is-filled", filled);
            });
            append_child(r, &steps, &step);
        }
        append_child(r, &node, &steps);
    }

    if !announce {
        return node;
    }
    let wrapper = el(r, "span", &[("class", "penoos-progress-wrap")]);
    let live = el(
        r,
        "span",
        &[("class", "penoos-visually-hidden"), ("aria-live", "polite")],
    );
    let text = create_text(r, "");
    append_child(r, &live, &text);
    let announced: Cell<Option<f64>> = Cell::new(None);
    bind(r, &text, move |r, node| {
        let Some(v) = current() else {
            return;
        };
        let percent = (v / max * 100.0).round();
        let moved_enough = announced
            .get()
            .is_none_or(|last| (percent - last).abs() >= ANNOUNCE_STEP);
        if moved_enough {
            announced.set(Some(percent));
            set_text(r, node, &format!("{percent} percent"));
        }
    });
    append_child(r, &wrapper, &node);
    append_child(r, &wrapper, &live);
    wrapper
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_ssr::render_to_string;
    use penoos_ui_view::testing::RecordingRenderer;
    use penoos_ui_view::{Mounted, mount};

    use super::{ProgressProps, progress, progress_with};
    use crate::util::has_class_attr;

    #[test]
    fn a_zero_negative_or_infinite_max_falls_back_to_one_hundred() {
        for max in [0.0, -5.0, f64::INFINITY] {
            let page = render_to_string(|r| progress(r, "Upload", None, max));
            assert!(
                page.html.contains("aria-valuemax=\"100\""),
                "{max}: {}",
                page.html
            );
        }
    }

    #[test]
    fn a_buffer_is_a_second_bar_behind_the_value() {
        let value = Signal::new(25.0);
        let buffered = Signal::new(50.0);
        let m = mount(
            move |r| {
                progress_with(
                    r,
                    ProgressProps::new("Stream", Some(value), 100.0).buffer(buffered),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let behind = r.children(m.root)[0];
        assert!(has_class_attr(&r, behind, "penoos-progress__buffer"));
        assert_eq!(r.style(behind, "width"), Some("50%"));
        assert_eq!(r.style(r.children(m.root)[1], "width"), Some("25%"));
    }

    #[test]
    fn segments_fill_up_to_the_value() {
        let value = Signal::new(50.0);
        let m = mount(
            move |r| {
                progress_with(
                    r,
                    ProgressProps::new("Steps", Some(value), 100.0).segments(4),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let steps = r.children(r.children(m.root)[1]);
        let filled: Vec<bool> = steps.iter().map(|s| r.has_class(*s, "is-filled")).collect();
        assert_eq!(filled, [true, true, false, false]);
    }

    #[test]
    fn announce_reads_the_percentage_when_the_value_moves_by_ten_points() {
        let value = Signal::new(0.0);
        let m = mount(
            move |r| {
                progress_with(
                    r,
                    ProgressProps::new("Upload", Some(value), 100.0).announce(true),
                )
            },
            RecordingRenderer::new(),
        );
        let live = m.renderer.borrow().children(m.root)[1];
        let said = |m: &Mounted<RecordingRenderer>| {
            let r = m.renderer.borrow();
            r.text(r.children(live)[0]).unwrap_or_default().to_owned()
        };
        assert_eq!(m.renderer.borrow().attr(live, "aria-live"), Some("polite"));
        assert_eq!(said(&m), "0 percent");
        value.set(5.0);
        assert_eq!(
            said(&m),
            "0 percent",
            "a move under ten points is not announced"
        );
        value.set(12.0);
        assert_eq!(said(&m), "12 percent");
        value.set(25.0);
        assert_eq!(said(&m), "25 percent");
    }
}
