# Progress

A progress bar shows how far along a task is. It is a `<div>` with `role="progressbar"`, a name, and a value. With a value signal it is determinate, and the bar grows as the value changes. Without one it is indeterminate and only shows that work is ongoing.

## When to use

- For a task with a known amount of work: an upload, an import, a step in a wizard.
- Use an indeterminate bar (no value) when the amount of work is not known.
- Use a [spinner](spinner.md) for a short wait with no progress to report.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::progress;

let uploaded = Signal::new(0.0_f64);
let bar = progress(r, "Upload", Some(uploaded), 100.0);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `label` | `&str` (argument to `progress`) | required | The accessible name, such as "Upload". |
| `value` | `Option<Signal<f64>>` (argument to `progress`) | `None` | Reactive. A value from 0 to `max`. `None` makes the bar indeterminate. |
| `max` | `f64` (argument to `progress`) | required | The value that means complete. Pass `100.0` for a percentage. A value that is not finite or not above zero falls back to `100`. |

The `max` argument has no default: pass it explicitly. The fallback of `100` only applies to an invalid value.

## Variants

- Determinate: a `value` signal is given. The bar width follows the value.
- Indeterminate: `value` is `None`. The bar animates, and `aria-valuenow` is absent.

## Behavior

- **Keyboard:** not focusable.
- **Pointer and touch:** no response to clicks or taps.
- **Range:** values outside 0 to `max` are clamped, so the bar never overflows its track. A value that is not a number makes the bar indeterminate.
- **Accessibility:** `aria-valuemin`, `aria-valuemax`, and `aria-valuenow` describe the value. The name comes from `label`. The animation stops under reduced motion.

## Related

- [Spinner](spinner.md) announces a loading state, which a skeleton does not.
- [Badge](badge.md) is for a short status on a row, not for a bar showing progress.

## Tests

Integration (`tests/components.rs`):

- `progress_reports_its_value_and_clamps_out_of_range_input`
- `indeterminate_progress_has_no_value_and_a_bad_max_falls_back`

Unit (`src/progress.rs`):

- `a_zero_negative_or_infinite_max_falls_back_to_one_hundred`

## Not yet

- A buffer value for streamed content.
- Segmented progress for steps in a wizard.
- Live announcements of each change. Screen readers read the bar when the user reaches it.
