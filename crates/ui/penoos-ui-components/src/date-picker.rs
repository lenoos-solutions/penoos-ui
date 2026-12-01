//! DatePicker: a labelled native date input bound to a `Model<String>` holding an ISO date.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The input's id. The error text id derives from it. |
//! | `label` | required | A visible `<label for>`. |
//! | `value` | required | A `Model<String>` in `yyyy-mm-dd`. Empty means no date. |
//! | `min`, `max` | none | Inclusive bounds in `yyyy-mm-dd`, set as the native `min` and `max`. |
//! | `disabled_when` | none | `fn(&str) -> bool` on a `yyyy-mm-dd` date. A date it returns `true` for is rejected, such as a weekend. |
//! | `format` | none | `fn(&str) -> String` that writes a valid date for display, such as "30 Nov 2026". The value stays `yyyy-mm-dd`. |
//! | `disabled` | `false` | Reactive. |
//!
//! A typed value that is not a real calendar date, that is outside `min` to `max`, or that
//! `disabled_when` rejects, is refused: the model keeps its last valid value and a message says
//! why. A model value that the parent sets to an invalid date shows the same message. The message
//! is a polite live region, linked with `aria-describedby`, and the input gets `aria-invalid`.
//!
//! The native input shows the date in the user's locale. `format` adds a line of help text under
//! the input with the date in the format the application wants.

use std::rc::Rc;

use penoos_reactive::Signal;
use penoos_view::{
    add_listener, append_child, create_text, set_attribute, set_text, Model, Prop, Renderer, Shared,
};

use crate::util::{aria_bool, bind, bind_attr, el, html_bool, text_in};

/// Decides whether a `yyyy-mm-dd` date is unavailable.
type DateRule = Rc<dyn Fn(&str) -> bool>;

/// Formats a valid `yyyy-mm-dd` date for display.
type DateFormat = Rc<dyn Fn(&str) -> String>;

/// The props of [`date_picker`].
pub struct DatePickerProps {
    id: String,
    label: String,
    value: Model<String>,
    min: Option<String>,
    max: Option<String>,
    disabled_when: Option<DateRule>,
    format: Option<DateFormat>,
    disabled: Option<Prop<bool>>,
}

impl DatePickerProps {
    /// Props for a picker with an input `id`, a visible `label`, and a bound `value`.
    pub fn new(id: &str, label: &str, value: Model<String>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            value,
            min: None,
            max: None,
            disabled_when: None,
            format: None,
            disabled: None,
        }
    }

    /// Sets the earliest allowed date, in `yyyy-mm-dd`.
    #[must_use]
    pub fn min(mut self, date: &str) -> Self {
        self.min = Some(date.to_owned());
        self
    }

    /// Sets the latest allowed date, in `yyyy-mm-dd`.
    #[must_use]
    pub fn max(mut self, date: &str) -> Self {
        self.max = Some(date.to_owned());
        self
    }

    /// Makes individual dates unavailable. The closure gets a `yyyy-mm-dd` date and returns `true`
    /// for a date that cannot be picked, such as a weekend.
    #[must_use]
    pub fn disabled_when(mut self, rule: impl Fn(&str) -> bool + 'static) -> Self {
        self.disabled_when = Some(Rc::new(rule));
        self
    }

    /// Sets the display format of a valid date. The value stays `yyyy-mm-dd`.
    #[must_use]
    pub fn format(mut self, format: impl Fn(&str) -> String + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }
}

/// The inclusive range a date must fall in, and the dates that are unavailable.
#[derive(Clone, Default)]
struct Bounds {
    min: Option<String>,
    max: Option<String>,
    disabled_when: Option<DateRule>,
}

impl Bounds {
    /// The message for `value`, or `None` when it is empty or a valid date in range.
    fn check(&self, value: &str) -> Option<String> {
        if value.is_empty() {
            return None;
        }
        if !is_iso_date(value) {
            return Some("Enter a date as yyyy-mm-dd.".to_owned());
        }
        if let Some(min) = &self.min {
            if value < min.as_str() {
                return Some(format!("Choose a date on or after {min}."));
            }
        }
        if let Some(max) = &self.max {
            if value > max.as_str() {
                return Some(format!("Choose a date on or before {max}."));
            }
        }
        if self
            .disabled_when
            .as_ref()
            .is_some_and(|rule| (**rule)(value))
        {
            return Some("That date is not available.".to_owned());
        }
        None
    }
}

/// Whether `value` is a real calendar date written as `yyyy-mm-dd`.
fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let number = |range: std::ops::Range<usize>| {
        let digits = &bytes[range];
        digits.iter().all(u8::is_ascii_digit).then(|| {
            digits
                .iter()
                .fold(0u32, |n, d| n * 10 + u32::from(d - b'0'))
        })
    };
    let (Some(year), Some(month), Some(day)) = (number(0..4), number(5..7), number(8..10)) else {
        return false;
    };
    (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day)
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// Builds a labelled date input.
pub fn date_picker<R: Renderer>(r: &Shared<R>, props: DatePickerProps) -> R::Node {
    let DatePickerProps {
        id,
        label,
        value,
        min,
        max,
        disabled_when,
        format,
        disabled,
    } = props;
    let error_id = format!("{id}-error");
    let bounds = Bounds {
        min,
        max,
        disabled_when,
    };
    let rejected: Signal<Option<String>> = Signal::new(None);
    // The rejection from the last input event wins; otherwise the model's value is checked.
    let error = {
        let bounds = bounds.clone();
        move || rejected.get().or_else(|| bounds.check(&value.get()))
    };

    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label_node = el(r, "label", &[("class", "penoos-label"), ("for", &id)]);
    text_in(r, &label_node, &label);
    append_child(r, &wrapper, &label_node);

    let input = el(
        r,
        "input",
        &[("id", &id), ("type", "date"), ("class", "penoos-input")],
    );
    for (name, bound) in [("min", &bounds.min), ("max", &bounds.max)] {
        if let Some(date) = bound {
            set_attribute(r, &input, name, date);
        }
    }
    bind_attr(r, &input, "disabled", move || {
        html_bool(disabled.is_some_and(|d| d.get()))
    });
    bind(r, &input, move |r, node| {
        let current = value.get();
        if r.borrow().read_value(node) != current {
            r.borrow_mut().write_value(node, &current);
        }
    });
    {
        let (listener_r, node) = (Shared::clone(r), input.clone());
        add_listener(
            r,
            &input,
            "input",
            Box::new(move || {
                let typed = listener_r.borrow().read_value(&node);
                match bounds.check(&typed) {
                    None => {
                        rejected.set(None);
                        value.set(typed);
                    }
                    Some(message) => rejected.set(Some(message)),
                }
            }),
        );
    }
    append_child(r, &wrapper, &input);

    // The error element always exists, so the live region is in place before a message arrives.
    let error_node = el(
        r,
        "p",
        &[
            ("id", &error_id),
            ("class", "penoos-error"),
            ("aria-live", "polite"),
        ],
    );
    let message = create_text(r, "");
    append_child(r, &error_node, &message);
    append_child(r, &wrapper, &error_node);
    {
        let current = error.clone();
        bind(r, &message, move |r, node| {
            set_text(r, node, &current().unwrap_or_default());
        });
    }
    {
        let current = error.clone();
        bind_attr(r, &input, "aria-invalid", move || {
            aria_bool(current().is_some())
        });
    }
    let shown_error = error.clone();
    if let Some(format) = format {
        let display = el(r, "p", &[("class", "penoos-help")]);
        let text = create_text(r, "");
        append_child(r, &display, &text);
        append_child(r, &wrapper, &display);
        bind(r, &text, move |r, node| {
            let current = value.get();
            let shown = if current.is_empty() || shown_error().is_some() {
                String::new()
            } else {
                (*format)(&current)
            };
            set_text(r, node, &shown);
        });
    }
    bind_attr(r, &input, "aria-describedby", move || {
        error().is_some().then(|| error_id.clone())
    });
    wrapper
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, Mounted};

    fn bounds(min: Option<&str>, max: Option<&str>) -> Bounds {
        Bounds {
            min: min.map(str::to_owned),
            max: max.map(str::to_owned),
            ..Bounds::default()
        }
    }

    #[test]
    fn a_disabled_date_is_refused_while_its_neighbours_are_not() {
        let weekends_off = Bounds {
            disabled_when: Some(Rc::new(|date: &str| date == "2026-11-28")),
            ..Bounds::default()
        };
        assert_eq!(weekends_off.check("2026-11-27"), None);
        assert_eq!(
            weekends_off.check("2026-11-28").as_deref(),
            Some("That date is not available.")
        );
    }

    #[test]
    fn a_format_shows_the_valid_date_while_the_value_stays_iso() {
        let value = Signal::new("2026-11-30".to_owned());
        let m = mount(
            move |r| {
                let props = DatePickerProps::new("start", "Start", Model::new(value))
                    .format(|date: &str| format!("{}/{}/{}", &date[8..], &date[5..7], &date[..4]));
                date_picker(r, props)
            },
            RecordingRenderer::new(),
        );
        let display = m.renderer.borrow().children(m.root)[3];
        let shown = |m: &Mounted<RecordingRenderer>| {
            let r = m.renderer.borrow();
            r.text(r.children(display)[0])
                .unwrap_or_default()
                .to_owned()
        };
        assert_eq!(shown(&m), "30/11/2026");
        assert_eq!(value.get(), "2026-11-30");
        value.set("2026-13-01".to_owned());
        assert_eq!(shown(&m), "", "an invalid date shows no formatted text");
    }

    #[test]
    fn accepts_leap_days_only_in_leap_years() {
        let any = Bounds::default();
        assert_eq!(any.check("2024-02-29"), None);
        assert_eq!(any.check("2000-02-29"), None);
        assert!(any.check("2026-02-29").is_some());
        assert!(any.check("1900-02-29").is_some());
    }

    #[test]
    fn rejects_malformed_and_impossible_dates() {
        let any = Bounds::default();
        for value in [
            "2026-1-05",
            "2026/11/30",
            "2026-13-01",
            "2026-11-31",
            "2026-00-10",
            "20２6-11-30",
        ] {
            assert!(any.check(value).is_some(), "{value} should be rejected");
        }
        assert_eq!(any.check(""), None, "an empty value means no date");
    }

    #[test]
    fn bounds_reject_dates_outside_the_range() {
        let range = bounds(Some("2026-01-01"), Some("2026-12-31"));
        assert_eq!(range.check("2026-01-01"), None);
        assert_eq!(range.check("2026-12-31"), None);
        assert_eq!(
            range.check("2025-12-31").as_deref(),
            Some("Choose a date on or after 2026-01-01.")
        );
        assert_eq!(
            range.check("2027-01-01").as_deref(),
            Some("Choose a date on or before 2026-12-31.")
        );
    }

    fn input_of(r: &RecordingRenderer, root: RecordedNode) -> RecordedNode {
        r.children(root)[1]
    }

    fn error_text(r: &RecordingRenderer, root: RecordedNode) -> String {
        let error = r.children(root)[2];
        r.text(r.children(error)[0]).unwrap_or_default().to_owned()
    }

    fn type_date(m: &Mounted<RecordingRenderer>, input: RecordedNode, value: &str) {
        m.renderer.borrow_mut().write_value(&input, value);
        RecordingRenderer::fire(&m.renderer, input, "input");
    }

    fn picker(value: &Signal<String>, min: Option<&str>, max: Option<&str>) -> DatePickerProps {
        let mut props = DatePickerProps::new("start", "Start", Model::new(*value));
        if let Some(min) = min {
            props = props.min(min);
        }
        if let Some(max) = max {
            props = props.max(max);
        }
        props
    }

    #[test]
    fn renders_a_labelled_date_input_with_bounds() {
        let value = Signal::new("2026-11-30".to_owned());
        let m = mount(
            |r| date_picker(r, picker(&value, Some("2026-01-01"), Some("2026-12-31"))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let label = r.children(m.root)[0];
        assert_eq!(r.attr(label, "for"), Some("start"));
        let input = input_of(&r, m.root);
        assert_eq!(r.attr(input, "type"), Some("date"));
        assert_eq!(r.attr(input, "value"), Some("2026-11-30"));
        assert_eq!(r.attr(input, "min"), Some("2026-01-01"));
        assert_eq!(r.attr(input, "max"), Some("2026-12-31"));
        assert_eq!(r.attr(input, "aria-invalid"), None);
    }

    #[test]
    fn typed_valid_date_writes_the_model() {
        let value = Signal::new("2026-11-30".to_owned());
        let m = mount(
            |r| date_picker(r, picker(&value, None, None)),
            RecordingRenderer::new(),
        );
        let input = input_of(&m.renderer.borrow(), m.root);
        type_date(&m, input, "2026-05-01");
        assert_eq!(value.get(), "2026-05-01");
        assert_eq!(error_text(&m.renderer.borrow(), m.root), "");
    }

    #[test]
    fn typed_out_of_range_date_is_rejected_until_a_valid_one_arrives() {
        let value = Signal::new("2026-11-30".to_owned());
        let m = mount(
            |r| date_picker(r, picker(&value, None, Some("2026-12-31"))),
            RecordingRenderer::new(),
        );
        let input = input_of(&m.renderer.borrow(), m.root);
        type_date(&m, input, "2027-01-01");
        assert_eq!(
            value.get(),
            "2026-11-30",
            "the model keeps its last valid value"
        );
        {
            let r = m.renderer.borrow();
            assert_eq!(r.attr(input, "aria-invalid"), Some("true"));
            assert_eq!(
                error_text(&r, m.root),
                "Choose a date on or before 2026-12-31."
            );
        }
        type_date(&m, input, "2026-12-01");
        assert_eq!(value.get(), "2026-12-01");
        assert_eq!(m.renderer.borrow().attr(input, "aria-invalid"), None);
    }

    #[test]
    fn invalid_model_value_shows_error_and_links_it() {
        let value = Signal::new("2026-11-30".to_owned());
        let m = mount(
            |r| date_picker(r, picker(&value, None, None)),
            RecordingRenderer::new(),
        );
        value.set("2026-02-30".to_owned());
        let r = m.renderer.borrow();
        let input = input_of(&r, m.root);
        assert_eq!(error_text(&r, m.root), "Enter a date as yyyy-mm-dd.");
        assert_eq!(r.attr(input, "aria-invalid"), Some("true"));
        assert_eq!(r.attr(input, "aria-describedby"), Some("start-error"));
    }

    #[test]
    fn model_changes_update_the_input() {
        let value = Signal::new("2026-11-30".to_owned());
        let m = mount(
            |r| date_picker(r, picker(&value, None, None)),
            RecordingRenderer::new(),
        );
        value.set("2026-01-02".to_owned());
        let r = m.renderer.borrow();
        assert_eq!(r.attr(input_of(&r, m.root), "value"), Some("2026-01-02"));
    }

    #[test]
    fn disabled_follows_the_signal() {
        let value = Signal::new(String::new());
        let disabled = Signal::new(true);
        let m = mount(
            |r| date_picker(r, picker(&value, None, None).disabled(disabled)),
            RecordingRenderer::new(),
        );
        let input = input_of(&m.renderer.borrow(), m.root);
        assert_eq!(m.renderer.borrow().attr(input, "disabled"), Some(""));
        disabled.set(false);
        assert_eq!(m.renderer.borrow().attr(input, "disabled"), None);
    }
}
