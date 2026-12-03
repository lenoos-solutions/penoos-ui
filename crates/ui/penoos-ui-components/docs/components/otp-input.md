# OTP Input

A one-time code entered into one input per digit. Each slot takes a single digit and opens the
numeric keypad on touch devices. The value is a model holding the whole code, so the parent can read
it, prefill it, or reset it.

## When to use

- Verifying a sign-in or payment with a one-time code sent by SMS or an authenticator app.
- Any short numeric code where a single field would hide how many digits are expected.

Use [`text_field`](text-field.md) for longer or alphanumeric codes.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{otp_input, OtpInputProps};
use penoos_ui_view::Model;

let code = Signal::new(String::new());
let props = OtpInputProps::new(6, Model::new(code)).label("Verification code");
otp_input(&renderer, props);

// Read the finished code later:
let complete = code.get().chars().count() == 6;
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `length` | `usize` (constructor) | required | The number of digits. Values below 1 become 1. |
| `value` | `Model<String>` (constructor) | required | The code. Character `n` is the digit in slot `n`. Two-way bound. |
| `label` | `&str` | `One-time password` | The group's accessible name. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Disables every slot. |
| `mask` | `bool` (`OtpInputProps::mask`) | `false` | Shows the digits as password dots, for a PIN. Sets `type="password"` on every slot. |

## Variants

None. Every slot has the same look; the stylesheet's `penoos-otp` and `penoos-otp__digit` classes
set the spacing and size.

## Behavior

**Model.** While the code is incomplete, empty slots are spaces in the model, and trailing spaces
are removed. Clearing the last digit therefore gives a shorter string. Reading `code.get()` gives
the digits in order.

**Keyboard.** Typing a digit fills its slot and moves focus to the next slot; the last slot keeps
focus. Clearing a slot (Backspace or Delete on a digit) empties it and keeps focus. A letter is
refused: the slot keeps the digit it had. ArrowLeft and ArrowRight move between slots. Backspace on
an empty slot moves focus back. These keys are default-prevented; the others are left alone.

**Pointer and touch.** Each slot is an ordinary text input. Tapping a slot focuses it, and touch
devices open the numeric keypad because each slot sets `inputmode="numeric"`.

**Accessibility.** The group has `role="group"` and an accessible name. Each slot has its own name,
such as "Digit 3 of 6", and `maxlength="1"` so a slot never holds more than one character.

- **Paste and autofill:** a whole code pasted or autofilled into the first slot is spread over the slots from the start, and focus moves to the slot after the last digit. Letters and separators are dropped, so a paste with no digit is refused.
- **SMS autofill:** the first slot has `autocomplete="one-time-code"` and no `maxlength`, so a browser can fill the full code into it. The other slots keep `maxlength="1"`.
- **Mask:** `mask(true)` sets `type="password"` on every slot, so a PIN is not shown on screen.

## Tests

Unit tests in `src/otp-input.rs`:

- `one_numeric_input_per_digit_with_its_own_name`
- `slots_show_the_digits_of_the_model_and_follow_it`
- `typing_a_digit_sets_its_slot`
- `clearing_a_middle_slot_keeps_a_gap_and_clearing_the_end_trims_it`
- `a_letter_is_refused_and_the_slot_keeps_its_digit`
- `typing_a_digit_moves_focus_to_the_next_slot`
- `the_last_digit_keeps_focus_where_it_is`
- `arrow_keys_move_focus_between_slots_and_prevent_default`
- `arrows_at_the_ends_stay_put_but_are_still_handled`
- `backspace_on_an_empty_slot_moves_back_and_prevents_default`
- `other_keys_are_not_handled`
- `disabled_disables_every_slot_and_follows_the_signal`
- `pasting_a_code_into_the_first_slot_fills_every_slot`
- `a_paste_keeps_the_digits_after_it_and_ignores_separators`
- `the_first_slot_accepts_one_time_codes_and_the_others_keep_their_limit`
- `mask_hides_every_digit_as_a_password_field`

## Not yet

None for this component.
