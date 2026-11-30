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

use std::rc::Rc;

use penoos_reactive::Signal;
use penoos_view::{add_listener, append_child, Model, Prop, Renderer, Shared};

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
    } = props;

    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label_node = el(r, "label", &[("for", &id), ("class", "penoos-label")]);
    text_in(r, &label_node, &label);
    let input = el(
        r,
        "input",
        &[
            ("id", &id),
            ("type", "range"),
            ("class", "penoos-slider"),
            ("min", &min.to_string()),
            ("max", &max.to_string()),
            ("step", &step.to_string()),
        ],
    );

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
                value.set(number);
            }
        }),
    );

    bind_attr(r, &input, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });
    bind_attr(r, &input, "aria-valuetext", move || {
        value_text.as_ref().map(|format| format(value.get()))
    });

    append_child(r, &wrapper, &label_node);
    append_child(r, &wrapper, &input);
    wrapper
}

#[cfg(test)]
mod tests {
    use penoos_reactive::Signal;
    use penoos_ssr::render_to_string;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, set_attribute, Model};

    use super::{slider, SliderProps};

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
}
