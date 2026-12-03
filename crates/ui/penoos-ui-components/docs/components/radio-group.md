# Radio Group

A labelled group of radio buttons that share one `Model<String>`. Exactly one option is checked: the one whose value matches the model. Choosing an option writes the model, and writing the model checks the matching option.

## When to use

Use a radio group when the user must pick exactly one option from a short list and every option should stay visible (roughly up to seven). For longer lists, use [Select](select.md).

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{radio_group, RadioOption, RadioProps};
use penoos_ui_view::Model;

let size = Signal::new(String::from("m"));

radio_group(
    r,
    RadioProps {
        name: "Size".into(),
        value: Model::new(size),
        options: vec![
            RadioOption { value: "s".into(), label: "Small".into(), disabled: false },
            RadioOption { value: "m".into(), label: "Medium".into(), disabled: false },
            RadioOption { value: "l".into(), label: "Large".into(), disabled: false },
        ],
        disabled: false,
    },
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `name` | `String` | required | The group's accessible name, set as `aria-label`. |
| `value` | `Model<String>` | required | The checked option's value. An empty or unknown value checks nothing. |
| `options` | `Vec<RadioOption>` | required | The options, in display order. Each has a `value`, a `label`, and a `disabled` flag. |
| `disabled` | `bool` (field of `RadioProps`) | `false` | Disables every option. |

## Variants

None. The group has one look. Layout comes from the `penoos-radio-group` class, which wraps the options.

## Behavior

- **Keyboard:** Arrow Down and Arrow Right check the next option. Arrow Up and Arrow Left check the previous one. Both wrap at the ends. Home and End check the first and last option. Modified arrow keys are ignored.
- **Focus:** focus moves to the newly checked option, so the focus ring and screen readers follow the arrows.
- **Prevention:** handled arrow, Home, and End keys are default-prevented, so the page does not scroll. Modified keys are left alone.
- **Stepping:** arrows step from the checked option, so repeated presses keep moving.
- **Tab order:** a roving `tabindex`. The checked option is the only tab stop. With nothing checked, the first option is.
- **Pointer:** a click checks the option.
- **Touch:** a tap checks the option.
- **Accessibility:** `role="radiogroup"` named by `name`. Each option is `role="radio"` with a reactive `aria-checked`, and the model drives every state.
- **Disabled:** a disabled option has `disabled` and ignores clicks. The arrow keys skip disabled options, and a disabled group disables every option.

## Tests

In `src/radio-group.rs`:

- `the_group_is_named_and_each_option_is_a_radio`
- `aria_checked_follows_the_model_in_both_directions`
- `only_the_checked_option_is_in_the_tab_order`
- `with_no_checked_option_the_first_one_is_the_tab_stop`
- `arrow_keys_check_the_next_option_and_wrap`
- `repeated_arrows_keep_moving_even_when_fired_on_the_same_option`
- `home_and_end_check_the_first_and_last_option`
- `modified_arrows_and_other_keys_are_ignored`
- `disabled_option_is_skipped_by_arrows_and_cannot_be_clicked`
- `disabled_group_disables_every_option_and_ignores_input`

## Not yet

- Right-to-left: Left and Right keep their logical meaning, so they do not swap.
- Native `<input type="radio">` semantics. The buttons keep `role="radio"` so the group can be driven by the model.
