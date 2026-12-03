# Date Picker

A labelled native date input bound to a model that holds an ISO date (`yyyy-mm-dd`). The browser
provides the calendar UI. The component adds a label, optional `min` and `max` bounds, a `disabled`
state, and validation: a value that is not a real date, or that falls outside the bounds, is
rejected and explained in a message.

## When to use

- A form field that needs one calendar date, such as a start date or a birthday.
- A date that must stay inside a range, such as bookings from today to the end of the year.

Use [`text_field`](text-field.md) with `InputKind::Text` when the date format is free text.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{date_picker, DatePickerProps};
use penoos_ui_view::Model;

let start = Signal::new(String::from("2026-11-30"));
let props = DatePickerProps::new("start", "Start date", Model::new(start))
    .min("2026-01-01")
    .max("2026-12-31");
date_picker(&renderer, props);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (constructor) | required | The input's id. The error element's id derives from it. |
| `label` | `&str` (constructor) | required | The visible `<label for>`. |
| `value` | `Model<String>` (constructor) | required | The date in `yyyy-mm-dd`. Empty means no date. Two-way bound. |
| `min` | `&str` | none | The earliest allowed date, inclusive. Set as the native `min`. |
| `max` | `&str` | none | The latest allowed date, inclusive. Set as the native `max`. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Sets `disabled`, which removes the input from the tab order. |
| `disabled_when` | `Fn(&str) -> bool` (`DatePickerProps::disabled_when`) | none | Makes individual dates unavailable. It receives a `yyyy-mm-dd` date and returns `true` for a date that cannot be picked, such as a weekend. A typed date it rejects shows "That date is not available." |
| `format` | `Fn(&str) -> String` (`DatePickerProps::format`) | none | Formats a valid date for display, such as "30 Nov 2026", in a line of help text under the input. The value stays `yyyy-mm-dd`. |

## Variants

None. The picker has one look; size and colour come from the stylesheet.

## Behavior

**Validation.** A typed value is accepted only when it is empty or a real calendar date within
`min` to `max`. Leap years are checked, so `2026-02-29` is rejected and `2024-02-29` is accepted.
A rejected value does not reach the model: the model keeps its last valid value, and the message
explains the rule:

- `Enter a date as yyyy-mm-dd.` for a malformed or impossible date.
- `Choose a date on or after <min>.` and `Choose a date on or before <max>.` for out-of-range dates.

A model value that the parent sets to an invalid or out-of-range date shows the same messages.

**Keyboard.** The native input handles the keys: arrow keys move between day, month, and year
segments, and typing digits fills them. The component adds no shortcuts.

**Pointer.** The native calendar popup opens from the browser's date control.

**Touch.** Mobile browsers show their native date wheel. Nothing extra is needed.

**Accessibility.** The label is bound with `for`. The error element is a polite live region that
exists before any message, so it is announced without moving focus. While an error shows, the input
has `aria-invalid="true"` and `aria-describedby` points at the message.

## Tests

Unit tests in `src/date-picker.rs`:

- `accepts_leap_days_only_in_leap_years`
- `rejects_malformed_and_impossible_dates`
- `bounds_reject_dates_outside_the_range`
- `renders_a_labelled_date_input_with_bounds`
- `typed_valid_date_writes_the_model`
- `typed_out_of_range_date_is_rejected_until_a_valid_one_arrives`
- `invalid_model_value_shows_error_and_links_it`
- `model_changes_update_the_input`
- `disabled_follows_the_signal`
- `a_disabled_date_is_refused_while_its_neighbours_are_not`
- `a_format_shows_the_valid_date_while_the_value_stays_iso`

## Not yet

None for this component.

## Out of scope

- Custom calendar popup and keyboard navigation of a calendar grid. The reason: the native date control is used, so the browser provides the calendar and its keys.
- Date-and-time and date-range pickers. The reason: a native date-time-local or range control is not part of this crate. Use two date pickers for a range, or a separate component.
