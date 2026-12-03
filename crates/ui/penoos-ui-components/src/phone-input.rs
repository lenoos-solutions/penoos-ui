//! PhoneInput: a labelled telephone input with a country selector, bound to a `Model<String>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `id` | required | The input's id. The country select, help text, and error text ids derive from it. |
//! | `label` | required | A visible `<label for>`. |
//! | `value` | required | A `Model<String>`: the national number as shown, two-way bound. |
//! | `country` | `US` | A `Model<String>` with the ISO code of the country. Changing it masks the digits again. |
//! | `pattern` | none | An HTML `pattern` the browser checks when the form is submitted. |
//! | `description` | none | Help text, linked with `aria-describedby`. |
//! | `error` | none | A `Signal<Option<String>>`. On blur the number is validated with [`validate_phone`], and the message, or `None`, is written here. |
//! | `disabled` | `false` | Reactive. |
//!
//! The national digits are masked for the country: a French number reads `6 12 34 56 78`, and an
//! Iranian one `912 345 6789`. Digits typed in Persian or Arabic-Indic form are converted to ASCII.
//! The input always sets `autocomplete="tel"`, so browsers offer saved numbers. A blank value is
//! not validated on blur, so a required rule belongs to the form.

use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Prop, Renderer, Shared, add_listener, append_child, set_attribute};

use crate::util::{aria_bool, bind, bind_attr, el, html_bool, text_in};

#[path = "phone-countries.rs"]
mod countries;

use countries::{COUNTRIES, Country, find};

/// The mask used when the country is unknown: any number of digits, with no separators.
const UNMASKED: &str = "################";

/// The props of [`phone_input`].
pub struct PhoneInputProps {
    id: String,
    label: String,
    value: Model<String>,
    country: Option<Model<String>>,
    pattern: Option<String>,
    description: Option<String>,
    error: Option<Signal<Option<String>>>,
    disabled: Option<Prop<bool>>,
}

impl PhoneInputProps {
    /// Props for a phone input with an input `id`, a visible `label`, and a bound `value`.
    pub fn new(id: &str, label: &str, value: Model<String>) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
            value,
            country: None,
            pattern: None,
            description: None,
            error: None,
            disabled: None,
        }
    }

    /// Binds the country to a `Model<String>` holding its ISO code, such as `"IR"`.
    #[must_use]
    pub fn country(mut self, iso: Model<String>) -> Self {
        self.country = Some(iso);
        self
    }

    /// Sets the HTML `pattern` that the value must match, such as `[0-9+ ()-]{7,20}`.
    #[must_use]
    pub fn pattern(mut self, pattern: &str) -> Self {
        self.pattern = Some(pattern.to_owned());
        self
    }

    /// Adds help text.
    #[must_use]
    pub fn description(mut self, text: &str) -> Self {
        self.description = Some(text.to_owned());
        self
    }

    /// Binds an error message. On blur the component validates the number and writes the message,
    /// or `None` when it is valid, into the signal.
    #[must_use]
    pub fn error(mut self, error: Signal<Option<String>>) -> Self {
        self.error = Some(error);
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }
}

/// Converts a Persian or Arabic-Indic digit to its ASCII form. Other characters are returned
/// unchanged.
fn ascii_digit(c: char) -> char {
    match c {
        '\u{06F0}'..='\u{06F9}' => char::from(b'0' + (c as u32 - 0x06F0) as u8),
        '\u{0660}'..='\u{0669}' => char::from(b'0' + (c as u32 - 0x0660) as u8),
        other => other,
    }
}

/// The mask of the country `iso`, or the unmasked pattern when the table does not have it.
fn mask_of(iso: &str) -> &'static str {
    find(iso).map_or(UNMASKED, |country| country.mask)
}

/// Fills `mask` with the digits of `typed`, in order. Separators are written only when a digit
/// follows them, so a partial number shows no trailing separator. Extra digits are dropped.
fn format_national(mask: &str, typed: &str) -> String {
    let mut digits = typed
        .chars()
        .map(ascii_digit)
        .filter(char::is_ascii_digit)
        .peekable();
    let mut out = String::new();
    for slot in mask.chars() {
        if digits.peek().is_none() {
            break;
        }
        if slot == '#' {
            out.extend(digits.next());
        } else {
            out.push(slot);
        }
    }
    out
}

/// Checks a national number against the country's digit count. Spaces, dashes, and parentheses
/// are ignored, so the formatted text is accepted too.
///
/// Returns the message to show when the number is not valid.
pub fn validate_phone(country_iso: &str, digits: &str) -> Result<(), String> {
    let Some(country) = find(country_iso) else {
        return Err(format!("Unknown country code {country_iso}."));
    };
    let normalized: String = digits
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '(' | ')'))
        .map(ascii_digit)
        .collect();
    if !normalized.chars().all(|c| c.is_ascii_digit()) {
        return Err("Use digits only.".to_owned());
    }
    let expected = country.digit_count();
    if normalized.len() != expected {
        return Err(length_message(country, expected));
    }
    Ok(())
}

fn length_message(country: &Country, expected: usize) -> String {
    format!("{} numbers have {expected} digits.", country.name)
}

/// Builds a labelled telephone input with a country selector and returns its wrapper.
pub fn phone_input<R: Renderer>(r: &Shared<R>, props: PhoneInputProps) -> R::Node {
    let PhoneInputProps {
        id,
        label,
        value,
        country,
        pattern,
        description,
        error,
        disabled,
    } = props;
    let desc_id = format!("{id}-description");
    let error_id = format!("{id}-error");
    let country_id = format!("{id}-country");
    let country = country.unwrap_or_else(|| Model::new(Signal::new("US".to_owned())));
    let is_disabled = move || disabled.is_some_and(|d| d.get());

    let wrapper = el(r, "div", &[("class", "penoos-field")]);
    let label_node = el(r, "label", &[("class", "penoos-label"), ("for", &id)]);
    text_in(r, &label_node, &label);
    append_child(r, &wrapper, &label_node);

    let row = el(r, "div", &[("class", "penoos-phone-input__row")]);
    let select = el(
        r,
        "select",
        &[
            ("id", &country_id),
            ("class", "penoos-select"),
            ("aria-label", "Country"),
        ],
    );
    for entry in COUNTRIES {
        let option = el(r, "option", &[("value", entry.iso)]);
        text_in(r, &option, &format!("{} ({})", entry.name, entry.dial));
        append_child(r, &select, &option);
    }
    bind_attr(r, &select, "disabled", move || html_bool(is_disabled()));
    bind(r, &select, move |r, node| {
        let current = country.get();
        if r.borrow().read_value(node) != current {
            r.borrow_mut().write_value(node, &current);
        }
    });
    {
        let (listener_r, node) = (Shared::clone(r), select.clone());
        add_listener(
            r,
            &select,
            "change",
            Box::new(move || {
                let chosen = listener_r.borrow().read_value(&node);
                country.set(chosen.clone());
                value.set(format_national(mask_of(&chosen), &value.get()));
            }),
        );
    }
    append_child(r, &row, &select);

    let input = el(
        r,
        "input",
        &[
            ("id", &id),
            ("type", "tel"),
            ("class", "penoos-input"),
            ("autocomplete", "tel"),
        ],
    );
    if let Some(pattern) = &pattern {
        set_attribute(r, &input, "pattern", pattern);
    }
    bind_attr(r, &input, "disabled", move || html_bool(is_disabled()));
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
                let formatted = format_national(mask_of(&country.get()), &typed);
                listener_r.borrow_mut().write_value(&node, &formatted);
                value.set(formatted);
            }),
        );
    }
    append_child(r, &row, &input);
    append_child(r, &wrapper, &row);

    if let Some(text) = &description {
        let help = el(r, "p", &[("id", &desc_id), ("class", "penoos-help")]);
        text_in(r, &help, text);
        append_child(r, &wrapper, &help);
    }

    if let Some(error) = error {
        let message_node = el(
            r,
            "p",
            &[
                ("id", &error_id),
                ("class", "penoos-error"),
                ("aria-live", "polite"),
            ],
        );
        let message = penoos_ui_view::create_text(r, "");
        append_child(r, &message_node, &message);
        append_child(r, &wrapper, &message_node);
        bind(r, &message, move |r, node| {
            penoos_ui_view::set_text(r, node, &error.get().unwrap_or_default());
        });
        bind_attr(r, &input, "aria-invalid", move || {
            aria_bool(error.with(Option::is_some))
        });
        let has_description = description.is_some();
        bind_attr(r, &input, "aria-describedby", move || {
            let mut ids: Vec<&str> = Vec::new();
            if has_description {
                ids.push(&desc_id);
            }
            if error.with(Option::is_some) {
                ids.push(&error_id);
            }
            (!ids.is_empty()).then(|| ids.join(" "))
        });
        let (blur_value, blur_country) = (value, country);
        add_listener(
            r,
            &input,
            "blur",
            Box::new(move || {
                let typed = blur_value.get();
                let message = if typed.is_empty() {
                    None
                } else {
                    validate_phone(&blur_country.get(), &typed).err()
                };
                error.set(message);
            }),
        );
    } else if description.is_some() {
        set_attribute(r, &input, "aria-describedby", &desc_id);
    }
    wrapper
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    fn input_of(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        let r = m.renderer.borrow();
        let row = r.children(m.root)[1];
        r.children(row)[1]
    }

    fn country_select_of(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        let r = m.renderer.borrow();
        let row = r.children(m.root)[1];
        r.children(row)[0]
    }

    #[test]
    fn renders_a_labelled_tel_input_with_autocomplete() {
        let phone = Signal::new(String::new());
        let m = mount(
            |r| phone_input(r, PhoneInputProps::new("phone", "Phone", Model::new(phone))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let label = r.children(m.root)[0];
        assert_eq!(r.attr(label, "for"), Some("phone"));
        drop(r);
        let input = input_of(&m);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(input, "type"), Some("tel"));
        assert_eq!(r.attr(input, "autocomplete"), Some("tel"));
        assert_eq!(r.attr(input, "pattern"), None);
        assert_eq!(r.attr(input, "aria-describedby"), None);
    }

    #[test]
    fn pattern_is_set_on_the_input() {
        let phone = Signal::new(String::new());
        let m = mount(
            |r| {
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone))
                        .pattern("[0-9+ ()-]{7,20}"),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(
            m.renderer.borrow().attr(input_of(&m), "pattern"),
            Some("[0-9+ ()-]{7,20}")
        );
    }

    #[test]
    fn description_is_linked_with_aria_describedby() {
        let phone = Signal::new(String::new());
        let m = mount(
            |r| {
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone))
                        .description("Include the country code."),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(
            r.attr(input_of(&m), "aria-describedby"),
            Some("phone-description")
        );
        let help = r.children(m.root)[2];
        assert_eq!(r.attr(help, "id"), Some("phone-description"));
        assert_eq!(
            r.text(r.children(help)[0]),
            Some("Include the country code.")
        );
    }

    fn typed(m: &Mounted<RecordingRenderer>, text: &str) {
        let input = input_of(m);
        m.renderer.borrow_mut().write_value(&input, text);
        RecordingRenderer::fire(&m.renderer, input, "input");
    }

    fn iran(phone: Signal<String>) -> Mounted<RecordingRenderer> {
        mount(
            move |r| {
                let country = Model::new(Signal::new("IR".to_owned()));
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone)).country(country),
                )
            },
            RecordingRenderer::new(),
        )
    }

    #[test]
    fn typing_is_masked_for_the_country_and_writes_the_model() {
        let phone = Signal::new(String::new());
        let m = iran(phone);
        let input = input_of(&m);
        typed(&m, "9123456789");
        assert_eq!(phone.get(), "912 345 6789");
        assert_eq!(
            m.renderer.borrow().attr(input, "value"),
            Some("912 345 6789")
        );
        typed(&m, "912345");
        assert_eq!(
            phone.get(),
            "912 345",
            "a partial number has no trailing separator"
        );
        phone.set("912 3".to_owned());
        assert_eq!(m.renderer.borrow().attr(input, "value"), Some("912 3"));
    }

    #[test]
    fn persian_digits_are_converted_before_masking() {
        let phone = Signal::new(String::new());
        let m = iran(phone);
        typed(&m, "۰۹۱۲۳۴۵۶۷۸۹");
        assert_eq!(
            phone.get(),
            "091 234 5678",
            "the leading zero is part of the typed digits"
        );
    }

    #[test]
    fn changing_the_country_masks_the_digits_again() {
        let phone = Signal::new(String::new());
        let country = Signal::new("US".to_owned());
        let m = mount(
            move |r| {
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone))
                        .country(Model::new(country)),
                )
            },
            RecordingRenderer::new(),
        );
        typed(&m, "5551234567");
        assert_eq!(phone.get(), "555 123 4567");
        let select = country_select_of(&m);
        m.renderer.borrow_mut().write_value(&select, "FR");
        RecordingRenderer::fire(&m.renderer, select, "change");
        assert_eq!(country.get(), "FR");
        assert_eq!(
            phone.get(),
            "5 55 12 34 56",
            "France has nine national digits"
        );
    }

    #[test]
    fn the_country_select_lists_every_country_with_its_dial_code() {
        let m = iran(Signal::new(String::new()));
        let select = country_select_of(&m);
        let r = m.renderer.borrow();
        let options = r.children(select);
        assert_eq!(options.len(), COUNTRIES.len());
        assert_eq!(r.attr(select, "aria-label"), Some("Country"));
        let iran = options
            .iter()
            .find(|o| r.attr(**o, "value") == Some("IR"))
            .expect("Iran is listed");
        assert_eq!(r.text(r.children(*iran)[0]), Some("Iran (+98)"));
    }

    #[test]
    fn validate_phone_checks_the_digit_count_of_the_country() {
        assert_eq!(validate_phone("IR", "912 345 6789"), Ok(()));
        assert_eq!(
            validate_phone("IR", "912345678"),
            Err("Iran numbers have 10 digits.".to_owned())
        );
        assert_eq!(
            validate_phone("XX", "1"),
            Err("Unknown country code XX.".to_owned())
        );
        assert_eq!(
            validate_phone("IR", "91234abcde"),
            Err("Use digits only.".to_owned())
        );
    }

    #[test]
    fn blur_validates_the_number_and_writes_the_message_to_the_error_signal() {
        let phone = Signal::new(String::new());
        let error = Signal::new(None::<String>);
        let m = mount(
            move |r| {
                let country = Model::new(Signal::new("IR".to_owned()));
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone))
                        .country(country)
                        .error(error),
                )
            },
            RecordingRenderer::new(),
        );
        let input = input_of(&m);
        typed(&m, "91234");
        RecordingRenderer::fire(&m.renderer, input, "blur");
        assert_eq!(error.get(), Some("Iran numbers have 10 digits.".to_owned()));
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-invalid"),
            Some("true")
        );
        assert_eq!(
            m.renderer.borrow().attr(input, "aria-describedby"),
            Some("phone-error")
        );

        typed(&m, "9123456789");
        RecordingRenderer::fire(&m.renderer, input, "blur");
        assert_eq!(error.get(), None);
        assert_eq!(m.renderer.borrow().attr(input, "aria-invalid"), None);
    }

    #[test]
    fn disabled_follows_the_signal() {
        let phone = Signal::new(String::new());
        let disabled = Signal::new(true);
        let m = mount(
            |r| {
                phone_input(
                    r,
                    PhoneInputProps::new("phone", "Phone", Model::new(phone)).disabled(disabled),
                )
            },
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().attr(input_of(&m), "disabled"), Some(""));
        disabled.set(false);
        assert_eq!(m.renderer.borrow().attr(input_of(&m), "disabled"), None);
    }
}
