//! OtpInput: one input per digit of a one-time code, bound to a `Model<String>`.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `length` | required | The number of digits, at least 1. |
//! | `value` | required | A `Model<String>`. Character `n` is the digit in slot `n`. |
//! | `label` | `One-time password` | The group's accessible name. Each slot is named "Digit n of length". |
//! | `mask` | `false` | Shows the digits as password dots, for a PIN. Sets `type="password"` on every slot. |
//! | `disabled` | `false` | Reactive. Disables every slot. |
//!
//! Each slot takes one digit, uses the numeric keypad (`inputmode="numeric"`), and has its own
//! `aria-label`. Letters are refused: the slot keeps its digit. A digit moves focus to the next
//! slot. ArrowLeft and ArrowRight move between slots, and Backspace on an empty slot moves back.
//! While the code is incomplete, empty slots are spaces in the model, and trailing spaces are
//! dropped.
//!
//! Pasting or autofilling a whole code works in the first slot. The first slot has no
//! `maxlength`, and its `autocomplete` is `one-time-code`, so SMS autofill fills it. Its digits
//! are spread over the slots from the start, and focus moves to the slot after the last digit.

use penoos_ui_reactive::Signal;
use penoos_ui_view::{
    KeyEvent, Model, Prop, Renderer, Shared, add_key_listener, add_listener, append_child, focus,
    set_attribute,
};

use crate::util::{bind, bind_attr, el, html_bool};

/// The props of [`otp_input`].
pub struct OtpInputProps {
    length: usize,
    value: Model<String>,
    label: String,
    masked: bool,
    disabled: Option<Prop<bool>>,
}

impl OtpInputProps {
    /// Props for a code of `length` digits bound to `value`.
    pub fn new(length: usize, value: Model<String>) -> Self {
        Self {
            length,
            value,
            label: "One-time password".to_owned(),
            masked: false,
            disabled: None,
        }
    }

    /// Sets the group's accessible name.
    #[must_use]
    pub fn label(mut self, label: &str) -> Self {
        self.label = label.to_owned();
        self
    }

    /// Hides the digits as password dots, as for a PIN.
    #[must_use]
    pub fn mask(mut self, on: bool) -> Self {
        self.masked = on;
        self
    }

    /// Binds `disabled` to the parent's signal.
    #[must_use]
    pub fn disabled(mut self, disabled: Signal<bool>) -> Self {
        self.disabled = Some(Prop::new(disabled));
        self
    }
}

/// The digit in slot `index`, or `None` when that slot is empty.
fn digit_at(code: &str, index: usize) -> Option<char> {
    code.chars().nth(index).filter(char::is_ascii_digit)
}

/// `code` with slot `index` set to `digit`, or cleared when `digit` is `None`.
fn with_digit(code: &str, index: usize, digit: Option<char>) -> String {
    let mut slots: Vec<char> = code.chars().collect();
    if slots.len() <= index {
        slots.resize(index + 1, ' ');
    }
    slots[index] = digit.unwrap_or(' ');
    slots.iter().collect::<String>().trim_end().to_owned()
}

/// Builds a one-time code input.
pub fn otp_input<R: Renderer>(r: &Shared<R>, props: OtpInputProps) -> R::Node {
    let OtpInputProps {
        length,
        value,
        label,
        masked,
        disabled,
    } = props;
    let length = length.max(1);
    let input_type = if masked { "password" } else { "text" };
    let group = el(
        r,
        "div",
        &[
            ("class", "penoos-otp"),
            ("role", "group"),
            ("aria-label", &label),
        ],
    );
    let slots: Vec<R::Node> = (0..length)
        .map(|index| {
            let slot = el(
                r,
                "input",
                &[
                    ("type", input_type),
                    ("inputmode", "numeric"),
                    ("class", "penoos-otp__digit"),
                    ("aria-label", &format!("Digit {} of {length}", index + 1)),
                ],
            );
            if index == 0 {
                // No maxlength here, so a pasted or autofilled code is accepted in full.
                set_attribute(r, &slot, "autocomplete", "one-time-code");
            } else {
                set_attribute(r, &slot, "maxlength", "1");
                set_attribute(r, &slot, "autocomplete", "off");
            }
            slot
        })
        .collect();
    for (index, slot) in slots.iter().enumerate() {
        bind_attr(r, slot, "disabled", move || {
            html_bool(disabled.is_some_and(|d| d.get()))
        });
        bind(r, slot, move |r, node| {
            let desired = digit_at(&value.get(), index).map_or_else(String::new, String::from);
            if r.borrow().read_value(node) != desired {
                r.borrow_mut().write_value(node, &desired);
            }
        });
        {
            let (listener_r, node, siblings) = (Shared::clone(r), slot.clone(), slots.clone());
            add_listener(
                r,
                slot,
                "input",
                Box::new(move || {
                    let typed = listener_r.borrow().read_value(&node);
                    if index == 0 && typed.chars().count() > 1 {
                        // A paste or autofill: spread the digits over the slots from the start.
                        let digits: Vec<char> = typed
                            .chars()
                            .filter(char::is_ascii_digit)
                            .take(length)
                            .collect();
                        if digits.is_empty() {
                            let kept = digit_at(&value.get(), index)
                                .map_or_else(String::new, String::from);
                            listener_r.borrow_mut().write_value(&node, &kept);
                            return;
                        }
                        let mut code = value.get();
                        for (offset, digit) in digits.iter().enumerate() {
                            code = with_digit(&code, offset, Some(*digit));
                        }
                        value.set(code);
                        focus(&listener_r, &siblings[digits.len().min(length - 1)]);
                        return;
                    }
                    match typed.chars().last() {
                        Some(c) if !c.is_ascii_digit() => {
                            // Refuse the letter: show the digit the slot already holds.
                            let kept = digit_at(&value.get(), index)
                                .map_or_else(String::new, String::from);
                            listener_r.borrow_mut().write_value(&node, &kept);
                        }
                        digit => {
                            value.set(with_digit(&value.get(), index, digit));
                            // A digit moves the cursor on; the last slot keeps focus.
                            if digit.is_some()
                                && let Some(next) = siblings.get(index + 1)
                            {
                                focus(&listener_r, next);
                            }
                        }
                    }
                }),
            );
        }
        {
            let (key_r, node, siblings) = (Shared::clone(r), slot.clone(), slots.clone());
            add_key_listener(r, slot, move |event: &KeyEvent| {
                let target = match event.key.as_str() {
                    "ArrowLeft" => index.checked_sub(1),
                    "ArrowRight" => (index + 1 < siblings.len()).then_some(index + 1),
                    "Backspace" if key_r.borrow().read_value(&node).is_empty() => {
                        index.checked_sub(1)
                    }
                    _ => return,
                };
                event.prevent_default();
                if let Some(target) = target {
                    focus(&key_r, &siblings[target]);
                }
            });
        }
        append_child(r, &group, slot);
    }
    group
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    fn slots(m: &Mounted<RecordingRenderer>) -> Vec<RecordedNode> {
        m.renderer.borrow().children(m.root).to_vec()
    }

    fn type_into(m: &Mounted<RecordingRenderer>, slot: RecordedNode, typed: &str) {
        m.renderer.borrow_mut().write_value(&slot, typed);
        RecordingRenderer::fire(&m.renderer, slot, "input");
    }

    fn press(m: &Mounted<RecordingRenderer>, slot: RecordedNode, key: &str) -> KeyEvent {
        let event = KeyEvent::new(key);
        RecordingRenderer::fire_key_event(&m.renderer, slot, &event);
        event
    }

    #[test]
    fn typing_a_digit_moves_focus_to_the_next_slot() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(3, Model::new(code))),
            RecordingRenderer::new(),
        );
        type_into(&m, slots(&m)[0], "4");
        assert_eq!(m.renderer.borrow().focused(), Some(slots(&m)[1]));
        type_into(&m, slots(&m)[1], "");
        assert_eq!(
            m.renderer.borrow().focused(),
            Some(slots(&m)[1]),
            "clearing a slot keeps focus"
        );
    }

    #[test]
    fn the_last_digit_keeps_focus_where_it_is() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(2, Model::new(code))),
            RecordingRenderer::new(),
        );
        type_into(&m, slots(&m)[1], "9");
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    #[test]
    fn arrow_keys_move_focus_between_slots_and_prevent_default() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(3, Model::new(code))),
            RecordingRenderer::new(),
        );
        let right = press(&m, slots(&m)[0], "ArrowRight");
        assert_eq!(m.renderer.borrow().focused(), Some(slots(&m)[1]));
        assert!(right.is_default_prevented());
        let left = press(&m, slots(&m)[1], "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), Some(slots(&m)[0]));
        assert!(left.is_default_prevented());
    }

    #[test]
    fn arrows_at_the_ends_stay_put_but_are_still_handled() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(2, Model::new(code))),
            RecordingRenderer::new(),
        );
        let left = press(&m, slots(&m)[0], "ArrowLeft");
        assert_eq!(m.renderer.borrow().focused(), None);
        assert!(left.is_default_prevented());
        let right = press(&m, slots(&m)[1], "ArrowRight");
        assert_eq!(m.renderer.borrow().focused(), None);
        assert!(right.is_default_prevented());
    }

    #[test]
    fn backspace_on_an_empty_slot_moves_back_and_prevents_default() {
        let code = Signal::new("12".to_owned());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(4, Model::new(code))),
            RecordingRenderer::new(),
        );
        let on_filled = press(&m, slots(&m)[1], "Backspace");
        assert_eq!(m.renderer.borrow().focused(), None);
        assert!(
            !on_filled.is_default_prevented(),
            "a filled slot deletes its digit"
        );
        let on_empty = press(&m, slots(&m)[2], "Backspace");
        assert_eq!(m.renderer.borrow().focused(), Some(slots(&m)[1]));
        assert!(on_empty.is_default_prevented());
    }

    #[test]
    fn other_keys_are_not_handled() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(2, Model::new(code))),
            RecordingRenderer::new(),
        );
        let event = press(&m, slots(&m)[0], "5");
        assert!(!event.is_default_prevented());
        assert_eq!(m.renderer.borrow().focused(), None);
    }

    fn values(m: &Mounted<RecordingRenderer>) -> Vec<String> {
        let r = m.renderer.borrow();
        slots(m)
            .iter()
            .map(|s| r.attr(*s, "value").unwrap_or_default().to_owned())
            .collect()
    }

    #[test]
    fn one_numeric_input_per_digit_with_its_own_name() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(4, Model::new(code))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("group"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("One-time password"));
        let slots = r.children(m.root);
        assert_eq!(slots.len(), 4);
        assert_eq!(r.attr(slots[2], "inputmode"), Some("numeric"));
        assert_eq!(r.attr(slots[2], "maxlength"), Some("1"));
        assert_eq!(r.attr(slots[2], "aria-label"), Some("Digit 3 of 4"));
    }

    #[test]
    fn slots_show_the_digits_of_the_model_and_follow_it() {
        let code = Signal::new("12".to_owned());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(4, Model::new(code))),
            RecordingRenderer::new(),
        );
        assert_eq!(values(&m), ["1", "2", "", ""]);
        code.set("9".to_owned());
        assert_eq!(values(&m), ["9", "", "", ""]);
    }

    #[test]
    fn typing_a_digit_sets_its_slot() {
        let code = Signal::new("12".to_owned());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(4, Model::new(code))),
            RecordingRenderer::new(),
        );
        type_into(&m, slots(&m)[2], "3");
        assert_eq!(code.get(), "123");
        assert_eq!(values(&m), ["1", "2", "3", ""]);
    }

    #[test]
    fn clearing_a_middle_slot_keeps_a_gap_and_clearing_the_end_trims_it() {
        let code = Signal::new("123".to_owned());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(4, Model::new(code))),
            RecordingRenderer::new(),
        );
        type_into(&m, slots(&m)[1], "");
        assert_eq!(code.get(), "1 3");
        type_into(&m, slots(&m)[2], "");
        assert_eq!(code.get(), "1");
    }

    #[test]
    fn a_letter_is_refused_and_the_slot_keeps_its_digit() {
        let code = Signal::new("5".to_owned());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(2, Model::new(code))),
            RecordingRenderer::new(),
        );
        type_into(&m, slots(&m)[0], "a");
        assert_eq!(code.get(), "5");
        assert_eq!(values(&m), ["5", ""]);
    }

    #[test]
    fn disabled_disables_every_slot_and_follows_the_signal() {
        let code = Signal::new(String::new());
        let disabled = Signal::new(true);
        let m = mount(
            |r| {
                otp_input(
                    r,
                    OtpInputProps::new(3, Model::new(code)).disabled(disabled),
                )
            },
            RecordingRenderer::new(),
        );
        assert!(
            slots(&m)
                .iter()
                .all(|s| m.renderer.borrow().attr(*s, "disabled") == Some(""))
        );
        disabled.set(false);
        assert!(
            slots(&m)
                .iter()
                .all(|s| m.renderer.borrow().attr(*s, "disabled").is_none())
        );
    }

    #[test]
    fn pasting_a_code_into_the_first_slot_fills_every_slot() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(4, Model::new(code))),
            RecordingRenderer::new(),
        );
        type_into(&m, slots(&m)[0], "4821");
        assert_eq!(code.get(), "4821");
        assert_eq!(values(&m), ["4", "8", "2", "1"]);
        assert_eq!(m.renderer.borrow().focused(), Some(slots(&m)[3]));
    }

    #[test]
    fn a_paste_keeps_the_digits_after_it_and_ignores_separators() {
        let code = Signal::new("1234".to_owned());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(4, Model::new(code))),
            RecordingRenderer::new(),
        );
        type_into(&m, slots(&m)[0], "9-8");
        assert_eq!(
            code.get(),
            "9834",
            "the pasted digits overwrite the start of the code"
        );
        type_into(&m, slots(&m)[0], "ab");
        assert_eq!(code.get(), "9834", "a paste with no digit is refused");
    }

    #[test]
    fn the_first_slot_accepts_one_time_codes_and_the_others_keep_their_limit() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(3, Model::new(code))),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let first = r.children(m.root)[0];
        let second = r.children(m.root)[1];
        assert_eq!(r.attr(first, "autocomplete"), Some("one-time-code"));
        assert_eq!(r.attr(first, "maxlength"), None);
        assert_eq!(r.attr(second, "maxlength"), Some("1"));
        assert_eq!(r.attr(second, "autocomplete"), Some("off"));
    }

    #[test]
    fn mask_hides_every_digit_as_a_password_field() {
        let code = Signal::new(String::new());
        let m = mount(
            |r| otp_input(r, OtpInputProps::new(2, Model::new(code)).mask(true)),
            RecordingRenderer::new(),
        );
        assert!(
            slots(&m)
                .iter()
                .all(|s| m.renderer.borrow().attr(*s, "type") == Some("password"))
        );
    }
}
