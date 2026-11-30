# Slider

A labelled native range input bound to a `Model<f64>`. The user picks a number between a minimum and a maximum, in steps. Dragging or the keyboard writes the model, and writing the model moves the thumb.

## When to use

Use a slider when the exact number matters less than the rough amount, such as volume, brightness, or a zoom level. When the user needs an exact value, use a number field.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{slider, SliderProps};
use penoos_view::Model;

let volume = Signal::new(40.0);
let muted = Signal::new(false);

slider(
    r,
    SliderProps::new("volume", "Volume", Model::new(volume))
        .range(0.0, 100.0)
        .step(5.0)
        .value_text(|v| format!("{v} percent"))
        .disabled(muted),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (constructor) | required | The input's id. The label points at it with `for`. |
| `label` | `&str` (constructor) | required | The visible label and the accessible name. |
| `value` | `Model<f64>` (constructor) | required | The current value. Input writes it, and writing it moves the thumb. |
| `range` | `(min, max)` | `0` to `100` | The smallest and largest value. |
| `step` | `f64` | `1` | The distance between two values. Must be positive. |
| `value_text` | `Fn(f64) -> String` | none | Formats the value for `aria-valuetext`. Reactive to the value. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Removes the slider from the tab order and ignores input. |

## Variants

None. The slider has one look. Styling comes from the `penoos-slider` class.

## Behavior

- **Keyboard:** the native range keys. Arrow keys move by one step, Home and End go to the ends, and Page Up and Page Down move by a larger amount.
- **Pointer:** dragging the thumb or clicking the track sets the value.
- **Touch:** dragging with a finger sets the value.
- **Values:** a value the browser reports that is not a number is ignored. The model keeps its last valid value.
- **Disabled:** the input is disabled, so it leaves the tab order and ignores pointer input.
- **Accessibility:** the native range is announced with its name, value, and range. `value_text` adds a spoken value such as "40 percent". The component does not set `aria-valuenow`, because the native input already reports it.

## Tests

In `src/slider.rs`:

- `range_step_and_value_are_written_to_the_native_input`
- `the_model_moves_the_thumb_and_input_events_write_the_model`
- `an_input_that_is_not_a_number_leaves_the_model_alone`
- `value_text_is_formatted_from_the_current_value`
- `without_value_text_there_is_no_aria_valuetext`
- `disabled_signal_disables_the_input_and_can_be_cleared`
- `the_label_is_bound_to_the_input`

## Not yet

- Two-thumb range selection.
- Tick marks and value labels drawn on the track.
- Vertical orientation.
- Custom pointer dragging. The native range handles pointer and touch input.
- Snapping to a list of named values.
