# Slider

A labelled native range input bound to a `Model<f64>`. The user picks a number between a minimum and a maximum, in steps. Dragging or the keyboard writes the model, and writing the model moves the thumb.

## When to use

Use a slider when the exact number matters less than the rough amount, such as volume, brightness, or a zoom level. When the user needs an exact value, use a number field.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{slider, SliderProps};
use penoos_ui_view::Model;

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
| `ticks` | `.ticks(step)`, `f64` | none | Draws a tick mark every `step` from the smallest value, under the track. The marks are `aria-hidden`. |
| `value_labels` | `.value_labels(bool)` | `false` | Shows the current value as text beside the track, in an `output` that is `aria-hidden`. |
| `vertical` | `.vertical()` | off | Lays the slider out in a column. The input gets `aria-orientation="vertical"`. |
| `named_values` | `.named_values(&[(&str, f64)])` | none | Snaps the value to the nearest named value on input, shows the name beside the track, and uses it as `aria-valuetext`. |
| `range_slider` | `range_slider(r, props, high)` | none | A second thumb. `props.value` is the lower value and `high` the upper one. The lower value never passes the upper one, from a drag or a write. |

`range` is the minimum and maximum, so the two-thumb builder is the free function `range_slider` rather than a second `range` method.

## Variants

- **Single:** `slider`, one thumb. The default.
- **Vertical:** `.vertical()`, a column with the class `penoos-slider--vertical`.
- **Range:** `range_slider`, two thumbs. The lower thumb has the id `id`, and the upper thumb has `{id}-high`. Its accessible name is `{label}, upper value`.

## Behavior

- **Keyboard:** the native range keys. Arrow keys move by one step, Home and End go to the ends, and Page Up and Page Down move by a larger amount.
- **Pointer:** dragging the thumb or clicking the track sets the value.
- **Touch:** dragging with a finger sets the value.
- **Values:** a value the browser reports that is not a number is ignored. The model keeps its last valid value.
- **Disabled:** the input is disabled, so it leaves the tab order and ignores pointer input.
- **Accessibility:** the native range is announced with its name, value, and range. `value_text` adds a spoken value such as "40 percent". The component does not set `aria-valuenow`, because the native input already reports it.
- **Two thumbs:** with `range_slider`, the lower thumb cannot move above the upper one, and the upper thumb cannot move below the lower one. A write from outside that crosses them moves the lower value down to the upper one.
- **Ticks and value label:** ticks are decorative, so they are hidden from assistive technology. The value label is too, because the native input already announces the value.
- **Named values:** a change snaps to the nearest name, so the model only ever holds one of the named values. The name shows beside the track and is the spoken value.

## Tests

In `src/slider.rs`:

- `range_step_and_value_are_written_to_the_native_input`
- `the_model_moves_the_thumb_and_input_events_write_the_model`
- `an_input_that_is_not_a_number_leaves_the_model_alone`
- `value_text_is_formatted_from_the_current_value`
- `without_value_text_there_is_no_aria_valuetext`
- `disabled_signal_disables_the_input_and_can_be_cleared`
- `the_label_is_bound_to_the_input`
- `range_slider_keeps_the_lower_value_at_or_below_the_upper_one`
- `writes_from_outside_cannot_cross_the_thumbs`
- `ticks_are_hidden_and_spaced_along_the_track`
- `value_label_shows_the_current_value`
- `vertical_slider_sets_its_orientation_and_class`
- `named_values_snap_to_the_nearest_name_on_input`

## Out of scope

- **Custom pointer dragging.** The native range input already handles pointer and touch input, including dragging and taps on the track, so the component does not draw its own thumb. A custom slider would duplicate that and lose the native keyboard and screen-reader behavior.

## Not yet

None.
