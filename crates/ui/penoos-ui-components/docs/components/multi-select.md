# Multi Select

A listbox where the user chooses several values. Each option toggles on its own, and the model holds the chosen values in the order they were chosen. Options stay visible, so the whole choice is always in view.

## When to use

Use a multi-select when the user picks any number of values from a list of known options, such as tags, labels, or permissions. For one value, use [Select](select.md). For a set of on/off options shown as buttons, use [Toggle Group](toggle-group.md).

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{multi_select, MultiSelectProps};
use penoos_view::Model;

let tags = Signal::new(vec!["Rust".to_owned()]);
let locked = Signal::new(false);

multi_select(
    r,
    MultiSelectProps::new("tags", "Tags", Model::new(tags))
        .options(&["Rust", "UI", "Web"])
        .disabled(locked),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (constructor) | required | The listbox id. Its options derive their ids from it. |
| `label` | `&str` (constructor) | required | The visible label. It names the listbox. |
| `value` | `Model<Vec<String>>` (constructor) | required | The chosen labels, in the order they were chosen. |
| `options` | `&[&str]` | empty | The choices, in display order. Each label is also the value. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Takes every option out of the tab order, sets `aria-disabled`, and ignores input. |

## Variants

None. The listbox has one look. Styling comes from the `penoos-multi-select`, `penoos-listbox`, and `penoos-option` classes. Selected options use `aria-selected`, and the highlighted option uses `is-active`.

## Behavior

- **Keyboard:** one option is the tab stop. Arrow Down and Arrow Up move focus to the next or previous option and stop at the ends. Home and End go to the first and last option. Space and Enter choose or release the focused option. Handled keys are default-prevented. Focusing an option makes it the tab stop.
- **Pointer:** a click toggles an option and highlights it.
- **Touch:** a tap toggles an option.
- **Disabled:** every option leaves the tab order and ignores keys and clicks.
- **Accessibility:** `role="listbox"` with `aria-multiselectable="true"`, named by its label. Each option is `role="option"` with a reactive `aria-selected`. Focus moves to the highlighted option itself (no `aria-activedescendant`).
- **Why not `<select multiple>`:** the renderer reads one value per form control, so a native multiple select cannot report its whole selection. A listbox can.

## Tests

In `src/multi-select.rs`:

- `the_listbox_is_multiselectable_and_named_by_its_label`
- `selected_options_mirror_the_model_and_follow_it_from_outside`
- `clicking_an_option_toggles_it_and_keeps_the_order_chosen`
- `arrow_keys_move_the_highlight_and_stop_at_the_ends`
- `home_and_end_jump_to_the_first_and_last_option`
- `space_and_enter_toggle_the_highlighted_option`
- `disabled_removes_the_tab_stop_and_ignores_input`
- `unrelated_keys_do_nothing`

## Not yet

- Filtering the options as the user types. Use [Combobox](combobox.md) for that.
- Select all and clear all controls.
- Options grouped under headings.
- Removing a chosen value from a chip list above the control.
- Type-ahead: typing a letter to jump to an option.
