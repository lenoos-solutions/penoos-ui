//! A labelled native range input bound to a `Model<f64>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The input's id. The visible label points at it with `for`. |
//! | `label` | required | A visible `<label>`, which is the accessible name. |
//! | `value` | required | A `Model<f64>`. Dragging or the keyboard writes it, and writing it moves the thumb. |
//! | `range` | `0` to `100` | `min` and `max`. Set with [`SliderProps::range`]. |
//! | `step` | `1` | The distance between two values. Set with [`SliderProps::step`]. |
//! | `value_text` | none | Formats the value for `aria-valuetext`, such as `"50 percent"`. Reactive. |
//! | `disabled` | `false` | Reactive. Removes the slider from the tab order and ignores input. |
//!
//! Keyboard: the browser's native range handling. Arrow keys move by one step, Home and End go
//! to the ends, and Page Up and Page Down move by a larger amount. Pointer dragging and touch
//! work the same way. Values the browser reports that are not numbers are ignored.
//!
//! Native range inputs report their own `aria-valuemin`, `aria-valuemax`, and `aria-valuenow`,
//! so this component sets only `aria-valuetext`.
//!
//! [`SliderProps::ticks`], [`SliderProps::value_labels`], [`SliderProps::vertical`], and
//! [`SliderProps::named_values`] add decoration and snapping. [`range_slider`] adds a second thumb.

use std::rc::Rc;

use penoos_ui_reactive::{Signal, effect};
use penoos_ui_view::{
    Model, Prop, Renderer, Shared, add_listener, append_child, create_text, set_attribute,
    set_style, set_text,
};

use crate::util::{bind, bind_attr, el, html_bool, text_in};

/// The props of [`slider`].
pub struct SliderProps {
    id: String,
    label: String,
    value: Model<f64>,
    min: f64,
    max: f64,
    step: f64,
    value_text: Option<Box<dyn Fn(f64) -> String>>,
    disabled: Option<Prop<bool>>,
    ticks: Option<f64>,
    value_labels: bool,
    vertical: bool,
    named: Vec<(String, f64)>,
}

impl SliderProps {
    /// Props for a slider with `id`, a visible `label`, and a bound `value`.
    pub fn new(id: &str, label: &str, value: Model<f64>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            value_text: None,
            disabled: None,
            ticks: None,
            value_labels: false,
            vertical: false,
            named: Vec::new(),
        }
    }

    /// Sets the smallest and largest value.
    #[must_use]
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    /// Sets the distance between two values. It must be positive.
    #[must_use]
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Sets how the value is spoken, such as `"50 percent"`.
    #[must_use]
    pub fn value_text(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.value_text = Some(Box::new(format));
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }

    /// Draws a tick mark every `step` from the smallest value, under the track. Marks are hidden
    /// from assistive technology, which reads the value.
    #[must_use]
    pub fn ticks(mut self, step: f64) -> Self {
        self.ticks = Some(step);
        self
    }

    /// Shows the current value as text beside the track.
    #[must_use]
    pub fn value_labels(mut self, on: bool) -> Self {
        self.value_labels = on;
        self
    }

    /// Lays the slider out vertically. The up and down arrows then move it, as the browser
    /// already does for a vertical range.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Snaps the value to the nearest of `names`, and shows the chosen name beside the track.
    /// The name also becomes `aria-valuetext`, unless [`SliderProps::value_text`] is set.
    #[must_use]
    pub fn named_values(mut self, names: &[(&str, f64)]) -> Self {
        self.named = names
            .iter()
            .map(|(name, value)| ((*name).to_owned(), *value))
            .collect();
        self
    }
}

/// The bounds and orientation shared by the thumbs of one slider.
#[derive(Clone, Copy)]
struct Bounds {
    min: f64,
    max: f64,
    step: f64,
    vertical: bool,
}

/// How a thumb's value is kept within its partner's value in a range slider.
#[derive(Clone, Copy)]
enum Limit {
    Free,
    AtMost(Model<f64>),
    AtLeast(Model<f64>),
}

/// The named value nearest to `value`.
fn nearest(names: &[(String, f64)], value: f64) -> Option<&(String, f64)> {
    names
        .iter()
        .min_by(|a, b| (a.1 - value).abs().total_cmp(&(b.1 - value).abs()))
}

/// What the slider shows for `value`: the nearest name when there are names, else the number.
fn display(names: &[(String, f64)], value: f64) -> String {
    nearest(names, value).map_or_else(|| value.to_string(), |(name, _)| name.clone())
}

/// `value`, snapped to the nearest named value when there are names.
fn snap(names: &[(String, f64)], value: f64) -> f64 {
    nearest(names, value).map_or(value, |(_, v)| *v)
}

/// A native range input bound to `value`. Its input events write `value`, limited by `limit`,
/// and snapped to `names`.
fn thumb<R: Renderer>(
    r: &Shared<R>,
    id: &str,
    bounds: Bounds,
    value: Model<f64>,
    limit: Limit,
    names: Rc<Vec<(String, f64)>>,
) -> R::Node {
    let class = if bounds.vertical {
        "penoos-slider penoos-slider--vertical"
    } else {
        "penoos-slider"
    };
    let input = el(
        r,
        "input",
        &[
            ("id", id),
            ("type", "range"),
            ("class", class),
            ("min", &bounds.min.to_string()),
            ("max", &bounds.max.to_string()),
            ("step", &bounds.step.to_string()),
        ],
    );
    if bounds.vertical {
        set_attribute(r, &input, "aria-orientation", "vertical");
    }

    bind(r, &input, move |r, node| {
        let text = value.get().to_string();
        let current = r.borrow().read_value(node);
        if current != text {
            r.borrow_mut().write_value(node, &text);
        }
    });
    let shared = Rc::clone(r);
    let node = input.clone();
    add_listener(
        r,
        &input,
        "input",
        Box::new(move || {
            let raw = shared.borrow().read_value(&node);
            if let Ok(number) = raw.parse::<f64>() {
                let number = match limit {
                    Limit::Free => number,
                    Limit::AtMost(high) => number.min(high.get()),
                    Limit::AtLeast(low) => number.max(low.get()),
                };
                value.set(snap(&names, number));
            }
        }),
    );
    input
}

/// A text node that shows [`display`] of `value`, inside a hidden `output`.
fn value_output<R: Renderer>(
    r: &Shared<R>,
    id: &str,
    value: Model<f64>,
    names: Rc<Vec<(String, f64)>>,
) -> R::Node {
    let output = el(
        r,
        "output",
        &[
            ("class", "penoos-slider-value"),
            ("for", id),
            ("aria-hidden", "true"),
        ],
    );
    let text = create_text(r, "");
    append_child(r, &output, &text);
    bind(r, &text, move |r, node| {
        set_text(r, node, &display(&names, value.get()));
    });
    output
}

/// Tick marks every `every` from `min` to `max`, positioned along the track. The count is capped
/// so that a tiny step cannot build a huge tree.
fn tick_marks<R: Renderer>(r: &Shared<R>, min: f64, max: f64, every: f64) -> R::Node {
    const MAX_TICKS: f64 = 1000.0;
    let marks = el(
        r,
        "div",
        &[("class", "penoos-slider-ticks"), ("aria-hidden", "true")],
    );
    let span = max - min;
    if every > 0.0 && span > 0.0 {
        let last = (span / every).floor().min(MAX_TICKS) as usize;
        for k in 0..=last {
            let offset = k as f64 * every / span * 100.0;
            let tick = el(r, "span", &[("class", "penoos-slider-tick")]);
            set_style(r, &tick, "inset-inline-start", &format!("{offset}%"));
            append_child(r, &marks, &tick);
        }
    }
    marks
}

fn label_for<R: Renderer>(r: &Shared<R>, id: &str, label: &str) -> R::Node {
    let label_node = el(r, "label", &[("for", id), ("class", "penoos-label")]);
    text_in(r, &label_node, label);
    label_node
}

/// Builds a labelled slider.
pub fn slider<R: Renderer>(r: &Shared<R>, props: SliderProps) -> R::Node {
    let SliderProps {
        id,
        label,
        value,
        min,
        max,
        step,
        value_text,
        disabled,
        ticks,
        value_labels,
        vertical,
        named,
    } = props;
    let names = Rc::new(named);

    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label_node = label_for(r, &id, &label);
    let input = thumb(
        r,
        &id,
        Bounds {
            min,
            max,
            step,
            vertical,
        },
        value,
        Limit::Free,
        Rc::clone(&names),
    );

    bind_attr(r, &input, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });
    let value_names = Rc::clone(&names);
    bind_attr(r, &input, "aria-valuetext", move || match &value_text {
        Some(format) => Some(format(value.get())),
        None => (!value_names.is_empty()).then(|| display(&value_names, value.get())),
    });

    append_child(r, &wrapper, &label_node);
    append_child(r, &wrapper, &input);
    if let Some(every) = ticks {
        append_child(r, &wrapper, &tick_marks(r, min, max, every));
    }
    if value_labels || !names.is_empty() {
        append_child(r, &wrapper, &value_output(r, &id, value, names));
    }
    wrapper
}

/// Builds a labelled range slider with two thumbs: `props.value` is the lower value and `high`
/// the upper one. The lower value never passes the upper one, from a drag or from a write.
///
/// It uses the bounds, step, disabled signal, ticks, and orientation of `props`. Value text and
/// named values apply to the single-thumb [`slider`] only.
pub fn range_slider<R: Renderer>(r: &Shared<R>, props: SliderProps, high: Model<f64>) -> R::Node {
    let SliderProps {
        id,
        label,
        value: low,
        min,
        max,
        step,
        disabled,
        ticks,
        vertical,
        ..
    } = props;
    let high_id = format!("{id}-high");
    let bounds = Bounds {
        min,
        max,
        step,
        vertical,
    };
    let no_names = Rc::new(Vec::new());

    let wrapper = el(r, "div", &[("class", "penoos-field penoos-range-slider")]);
    let label_node = label_for(r, &id, &label);
    let low_input = thumb(
        r,
        &id,
        bounds,
        low,
        Limit::AtMost(high),
        Rc::clone(&no_names),
    );
    let high_input = thumb(r, &high_id, bounds, high, Limit::AtLeast(low), no_names);
    set_attribute(
        r,
        &high_input,
        "aria-label",
        &format!("{label}, upper value"),
    );
    for input in [&low_input, &high_input] {
        bind_attr(r, input, "disabled", move || {
            html_bool(disabled.is_some_and(|d| d.get()))
        });
    }
    // Writes from outside can also cross the thumbs, so the lower value is pulled back.
    effect(move || {
        if low.get() > high.get() {
            low.set(high.get());
        }
    });

    append_child(r, &wrapper, &label_node);
    append_child(r, &wrapper, &low_input);
    append_child(r, &wrapper, &high_input);
    if let Some(every) = ticks {
        append_child(r, &wrapper, &tick_marks(r, min, max, every));
    }
    wrapper
}

#[cfg(test)]
mod tests {
    use penoos_ui_reactive::Signal;
    use penoos_ui_ssr::render_to_string;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Model, mount, set_attribute};

    use super::{SliderProps, range_slider, slider};

    fn find(r: &RecordingRenderer, node: RecordedNode, tag: &str) -> Option<RecordedNode> {
        if r.tag(node) == Some(tag) {
            return Some(node);
        }
        r.children(node).iter().find_map(|c| find(r, *c, tag))
    }

    #[test]
    fn range_step_and_value_are_written_to_the_native_input() {
        let value = Signal::new(25.0);
        let m = mount(
            |r| {
                slider(
                    r,
                    SliderProps::new("volume", "Volume", Model::new(value))
                        .range(10.0, 50.0)
                        .step(5.0),
                )
            },
            RecordingRenderer::new(),
        );
        let input = find(&m.renderer.borrow(), m.root, "input").unwrap();
        let r = m.renderer.borrow();
        assert_eq!(r.attr(input, "type"), Some("range"));
        assert_eq!(r.attr(input, "min"), Some("10"));
        assert_eq!(r.attr(input, "max"), Some("50"));
        assert_eq!(r.attr(input, "step"), Some("5"));
        assert_eq!(r.attr(input, "value"), Some("25"));
        assert_eq!(r.attr(input, "aria-valuenow"), None);
    }

    #[test]
    fn the_model_moves_the_thumb_and_input_events_write_the_model() {
        let value = Signal::new(40.0);
        let m = mount(
            |r| slider(r, SliderProps::new("v", "Volume", Model::new(value))),
            RecordingRenderer::new(),
        );
        let input = find(&m.renderer.borrow(), m.root, "input").unwrap();

        value.set(72.5);
        assert_eq!(m.renderer.borrow().attr(input, "value"), Some("72.5"));

        set_attribute(&m.renderer, &input, "value", "13");
        RecordingRenderer::fire(&m.renderer, input, "input");
        assert_eq!(value.get(), 13.0);
    }

    #[test]
    fn an_input_that_is_not_a_number_leaves_the_model_alone() {
        let value = Signal::new(40.0);
        let m = mount(
            |r| slider(r, SliderProps::new("v", "Volume", Model::new(value))),
            RecordingRenderer::new(),
        );
        let input = find(&m.renderer.borrow(), m.root, "input").unwrap();
        set_attribute(&m.renderer, &input, "value", "");
        RecordingRenderer::fire(&m.renderer, input, "input");
        assert_eq!(value.get(), 40.0);
    }

    #[test]
    fn value_text_is_formatted_from_the_current_value() {
        let value = Signal::new(50.0);
        let m = mount(
            |r| {
                slider(
                    r,
                    SliderProps::new("v", "Volume", Model::new(value))
                        .value_text(|v| format!("{v} percent")),
                )
            },
            RecordingRenderer::new(),
        );
        let input = find(&m.renderer.borrow(), m.root, "input").unwrap();
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-valuetext"),
            Some("50 percent")
        );
        value.set(80.0);
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-valuetext"),
            Some("80 percent")
        );
    }

    #[test]
    fn without_value_text_there_is_no_aria_valuetext() {
        let value = Signal::new(50.0);
        let m = mount(
            |r| slider(r, SliderProps::new("v", "Volume", Model::new(value))),
            RecordingRenderer::new(),
        );
        let input = find(&m.renderer.borrow(), m.root, "input").unwrap();
        assert_eq!(m.renderer.borrow().attr(input, "aria-valuetext"), None);
    }

    #[test]
    fn disabled_signal_disables_the_input_and_can_be_cleared() {
        let value = Signal::new(50.0);
        let disabled = Signal::new(true);
        let m = mount(
            |r| {
                slider(
                    r,
                    SliderProps::new("v", "Volume", Model::new(value)).disabled(disabled),
                )
            },
            RecordingRenderer::new(),
        );
        let input = find(&m.renderer.borrow(), m.root, "input").unwrap();
        assert_eq!(m.renderer.borrow().attr(input, "disabled"), Some(""));
        disabled.set(false);
        assert_eq!(m.renderer.borrow().attr(input, "disabled"), None);
    }

    #[test]
    fn the_label_is_bound_to_the_input() {
        let page = render_to_string(|r| {
            slider(
                r,
                SliderProps::new("v", "Volume", Model::new(Signal::new(5.0))),
            )
        });
        assert!(page.html.contains("for=\"v\""), "{}", page.html);
        assert!(page.html.contains(">Volume</label>"), "{}", page.html);
    }

    fn inputs(r: &RecordingRenderer, node: RecordedNode, out: &mut Vec<RecordedNode>) {
        if r.tag(node) == Some("input") {
            out.push(node);
        }
        for child in r.children(node) {
            inputs(r, *child, out);
        }
    }

    fn texts(r: &RecordingRenderer, node: RecordedNode) -> String {
        let mut out = r.text(node).unwrap_or_default().to_owned();
        for child in r.children(node) {
            out.push_str(&texts(r, *child));
        }
        out
    }

    #[test]
    fn range_slider_keeps_the_lower_value_at_or_below_the_upper_one() {
        let (low, high) = (Signal::new(20.0), Signal::new(60.0));
        let m = mount(
            |r| {
                range_slider(
                    r,
                    SliderProps::new("p", "Price", Model::new(low)),
                    Model::new(high),
                )
            },
            RecordingRenderer::new(),
        );
        let mut found = Vec::new();
        inputs(&m.renderer.borrow(), m.root, &mut found);
        let (low_input, high_input) = (found[0], found[1]);
        assert_eq!(m.renderer.borrow().attr(high_input, "id"), Some("p-high"));

        set_attribute(&m.renderer, &low_input, "value", "90");
        RecordingRenderer::fire(&m.renderer, low_input, "input");
        assert_eq!(low.get(), 60.0, "a drag past the upper thumb stops at it");

        set_attribute(&m.renderer, &low_input, "value", "20");
        RecordingRenderer::fire(&m.renderer, low_input, "input");
        assert_eq!(low.get(), 20.0);

        set_attribute(&m.renderer, &high_input, "value", "10");
        RecordingRenderer::fire(&m.renderer, high_input, "input");
        assert_eq!(high.get(), 20.0, "the upper thumb stops at the lower one");
    }

    #[test]
    fn writes_from_outside_cannot_cross_the_thumbs() {
        let (low, high) = (Signal::new(20.0), Signal::new(60.0));
        let _m = mount(
            |r| {
                range_slider(
                    r,
                    SliderProps::new("p", "Price", Model::new(low)),
                    Model::new(high),
                )
            },
            RecordingRenderer::new(),
        );
        high.set(10.0);
        assert_eq!(low.get(), 10.0);
    }

    #[test]
    fn ticks_are_hidden_and_spaced_along_the_track() {
        let m = mount(
            |r| {
                slider(
                    r,
                    SliderProps::new("v", "Volume", Model::new(Signal::new(0.0)))
                        .range(0.0, 100.0)
                        .ticks(25.0),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let marks = r.children(m.root)[2];
        assert_eq!(r.attr(marks, "aria-hidden"), Some("true"));
        let offsets: Vec<&str> = r
            .children(marks)
            .iter()
            .map(|tick| r.style(*tick, "inset-inline-start").unwrap())
            .collect();
        assert_eq!(offsets, ["0%", "25%", "50%", "75%", "100%"]);
    }

    #[test]
    fn value_label_shows_the_current_value() {
        let value = Signal::new(30.0);
        let m = mount(
            |r| {
                slider(
                    r,
                    SliderProps::new("v", "Volume", Model::new(value)).value_labels(true),
                )
            },
            RecordingRenderer::new(),
        );
        let output = m.renderer.borrow().children(m.root)[2];
        assert_eq!(texts(&m.renderer.borrow(), output), "30");
        value.set(45.0);
        assert_eq!(texts(&m.renderer.borrow(), output), "45");
    }

    #[test]
    fn vertical_slider_sets_its_orientation_and_class() {
        let m = mount(
            |r| {
                slider(
                    r,
                    SliderProps::new("v", "Volume", Model::new(Signal::new(5.0))).vertical(),
                )
            },
            RecordingRenderer::new(),
        );
        let input = find(&m.renderer.borrow(), m.root, "input").unwrap();
        let r = m.renderer.borrow();
        assert_eq!(r.attr(input, "aria-orientation"), Some("vertical"));
        assert!(crate::util::has_class_attr(
            &r,
            input,
            "penoos-slider--vertical"
        ));
    }

    #[test]
    fn named_values_snap_to_the_nearest_name_on_input() {
        let value = Signal::new(0.0);
        let m = mount(
            |r| {
                slider(
                    r,
                    SliderProps::new("s", "Size", Model::new(value)).named_values(&[
                        ("Small", 0.0),
                        ("Medium", 50.0),
                        ("Large", 100.0),
                    ]),
                )
            },
            RecordingRenderer::new(),
        );
        let input = find(&m.renderer.borrow(), m.root, "input").unwrap();
        set_attribute(&m.renderer, &input, "value", "47");
        RecordingRenderer::fire(&m.renderer, input, "input");
        assert_eq!(value.get(), 50.0);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(input, "aria-valuetext"), Some("Medium"));
        let output = r.children(m.root)[2];
        assert_eq!(texts(&r, output), "Medium");
    }
}
