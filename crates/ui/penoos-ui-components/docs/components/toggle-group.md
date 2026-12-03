# Toggle Group

A row of toggle buttons that groups related options. In single mode at most one item is pressed. In multiple mode any number of items can be pressed. Each item's `aria-pressed` follows the model.

## When to use

Use a toggle group for a small set of related options shown together, such as text alignment or filters. For one on/off setting, use a [Switch](switch.md). For a choice made in a form, use [Radio Group](radio-group.md).

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{toggle_group, ToggleGroupProps};
use penoos_ui_view::Model;

// Single: the model holds the pressed label, or "" for none.
let alignment = Signal::new(String::new());
toggle_group(
    r,
    ToggleGroupProps::single(&["Left", "Center", "Right"], Model::new(alignment))
        .label("Alignment"),
);

// Multiple: the model holds the pressed labels, in the order they were pressed.
let filters = Signal::new(Vec::<String>::new());
toggle_group(
    r,
    ToggleGroupProps::multiple(&["Open", "Assigned", "Urgent"], Model::new(filters)),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `items` | `&[&str]` (constructor) | required | The labels. Each label is also the value in the model. |
| `selection` | constructor | required | `ToggleGroupProps::single` binds a `Model<String>`. `ToggleGroupProps::multiple` binds a `Model<Vec<String>>`. |
| `label` | `&str` | none | The group's accessible name, set as `aria-label`. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Disables every item. |
| `aria_labels` | `&[&str]` (`ToggleGroupProps::aria_labels`) | none | One accessible name per item, by position. Use it for icon-only items. |
| `vertical` | `ToggleGroupProps::vertical()` | off | Stacks the items in a column. The group gets `aria-orientation="vertical"`, and ArrowUp and ArrowDown move between items. The left and right arrows do nothing. |
| `wrap` | `ToggleGroupProps::wrap()` | off | Lets the items wrap onto more lines when the row is too narrow (`flex-wrap`). Without it the items stay on one line. |

## Variants

- **Single** (`ToggleGroupProps::single`): at most one item is pressed. Pressing the pressed item releases it.
- **Multiple** (`ToggleGroupProps::multiple`): each item toggles on its own.

## Behavior

- **Keyboard:** a roving tab stop (APG toolbar). Tab enters at the item that last had focus. Arrow keys, Home, and End move focus between items and wrap at the ends. They do not press items. Space and Enter press the focused item. Handled keys are default-prevented.
- **Pointer:** a click presses or releases the item.
- **Touch:** a tap presses or releases the item.
- **Layout:** `.vertical()` stacks the items in a column and sets `aria-orientation="vertical"`. In that layout ArrowUp and ArrowDown move focus, and ArrowLeft and ArrowRight do nothing. `.wrap()` lets the items wrap onto a new line, with the class `penoos-toggle-group--wrap`.
- **Disabled:** every item is disabled and ignores presses.
- **Accessibility:** `role="group"`, named by `label` when set. Each item is a `<button type="button">` with a reactive `aria-pressed`. The pressed state is announced, not conveyed by colour alone.
- **Icon-only items:** the visible label can be a glyph, such as "B". `aria_labels` names each item for assistive technology, so the item is announced as "Bold". The model still stores the visible label.

## Tests

In `src/toggle-group.rs`:

- `single_mode_presses_one_item_and_releases_it_on_a_second_press`
- `multiple_mode_toggles_each_item_and_keeps_press_order`
- `aria_pressed_follows_the_model_from_outside`
- `multiple_mode_reflects_external_changes`
- `disabled_group_disables_every_item_and_ignores_presses`
- `the_group_is_named_and_items_stay_in_the_tab_order`
- `item_aria_label_names_an_icon_item_separately_from_its_glyph`
- `vertical_group_moves_with_up_and_down_and_ignores_left_and_right`
- `wrap_adds_the_wrapping_class_to_the_group`

## Not yet

None.
