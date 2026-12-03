# Tabs

Tabs show one panel at a time. A row of tab buttons lists the panels, and the selected tab's panel is the only one shown. The selection is a `Model<usize>`, so the owner can read it, set it, or react to it.

## When to use

- To split one screen into related views of the same thing, such as "Overview", "Activity" and "Settings" for one project.
- When the user is likely to switch between views and needs to see which one is selected.
- Do not use tabs for steps that must be done in order. Use a [stepper](stepper.md).
- Do not use tabs for more than about six or seven labels. A list or a select fits better.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{tabs, tabs_with_id};
use penoos_ui_view::{create_text, Model, Slot};

let selected = Model::new(Signal::new(0));
let panels = [
    Slot::new(|r| create_text(r, "Overview content")),
    Slot::new(|r| create_text(r, "Activity content")),
];
// The ids start with "penoos-tabs". Use tabs_with_id for a second tab set on the page.
let view = tabs(r, selected, &["Overview", "Activity"], &panels);
let other = tabs_with_id(r, "settings", selected, &["Profile", "Team"], &panels);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `active` | `Model<usize>` (argument) | required | The selected tab, from 0. A click writes it, and a write selects a tab from outside. |
| `labels` | `&[&str]` (argument) | required | One tab per label, in order. |
| `panels` | `&[Slot<R>]` (argument) | required | One panel per tab, in the same order. An empty slot leaves its panel empty. |
| `id` | `&str` (argument of `tabs_with_id`) | `penoos-tabs` for `tabs` | The prefix of the tab and panel ids. It must be unique on the page. |
| `disabled` | `&[bool]` (argument to `tabs_with_disabled`) | none | Marks tabs by position. A disabled tab is skipped by the arrow keys and ignores clicks. |
| `TabsProps` | constructor `TabsProps::new(id, active, labels)`, used with `tabs_with(r, props, panels)` | none | The builder for the options below. |
| `.disabled(index)` | `usize` | none | Disables the tab at `index`. Same behavior as `disabled` above. |
| `.vertical()` | flag | off | Stacks the tabs in a column. ArrowUp and ArrowDown move between them, and `aria-orientation="vertical"` is set on the tab list. |
| `.rtl(on)` | `bool` | `false` | Mirrors the horizontal arrows for a right-to-left page, so ArrowLeft selects the next tab. |
| `.closable(on_close)` | `Fn(usize)` | none | Adds a close button per tab, named "Close {label}". It calls `on_close` with the tab's index. The host removes the tab. |
| `.on_reorder(f)` | `Fn(usize, usize)` | none | Called with `(from, to)` when Shift and the forward or backward key move a tab by one place. The host moves the label and the panel. |

## Variants

The default is a horizontal tab list above the panels. `TabsProps::vertical` stacks the tabs in a column beside the panels. The selected tab has `aria-selected="true"` in both layouts.

## Behavior

- **Keyboard:** on a focused tab, ArrowRight and ArrowLeft select the next or previous tab and wrap at the ends. Home and End select the first and last tab. Focus moves to the selected tab, and the key's default action is cancelled. Keys with Control, Alt or Meta held are ignored. Tab moves past the tab list to the selected panel.
- **Roving tabindex:** only the selected tab has `tabindex="0"`. The other tabs have `-1`, so Tab reaches the list once. A selection past the last tab puts the last tab in the tab order.
- **Pointer and touch:** a click on a tab selects it.
- **State:** the model is the only source of the selection. A write to `active` updates the tabs and the panels in the same frame.
- **Accessibility:** a `tablist` of `tab` buttons with `aria-selected` and `aria-controls`. Each `tabpanel` has `aria-labelledby` and `tabindex="0"`. Inactive panels have the `hidden` attribute, so assistive technology skips them.
- **Disabled tabs:** a disabled tab has `disabled`, is skipped by ArrowRight, ArrowLeft, Home, and End, and ignores clicks. When the selected tab is disabled, the tab stop moves to the next enabled tab.
- **Vertical:** with `.vertical()`, ArrowDown and ArrowUp select the next or previous tab. ArrowLeft and ArrowRight do nothing.
- **Right-to-left:** with `.rtl(true)`, ArrowLeft selects the next tab and ArrowRight the previous one. Home and End are unchanged.
- **Closable:** with `.closable(on_close)`, each tab has a close button after it. Pressing it calls `on_close(index)` and does not change the selection. The tabs do not remove themselves; the host rebuilds them without the tab.
- **Reorder:** with Shift and the forward or backward key (ArrowRight or ArrowLeft, or the vertical and right-to-left equivalents), a focused tab asks for a move by one place with `on_reorder(from, to)`. The tabs do not reorder themselves. Nothing happens at the first or last tab.

## Related

- [Accordion](accordion.md) shows several sections in a stack instead of one at a time.
- [Bottom navigation](bottom-navigation.md) switches between top-level destinations on a small screen.

## Tests

Unit (`src/tabs.rs`):

- `selected_tab_is_the_model_index`
- `selection_past_the_end_keeps_the_last_tab_in_order`
- `tabs_and_panels_are_linked_by_id`
- `click_selects_a_tab_and_its_panel`
- `arrow_keys_move_focus_with_the_selection`
- `arrow_keys_select_the_next_or_previous_tab_and_wrap`
- `home_and_end_select_the_first_and_last_tab`
- `modified_and_unrelated_keys_do_nothing`
- `model_change_moves_the_tab_stop_and_the_visible_panel`
- `disabled_tabs_are_skipped_by_arrows_and_ignore_clicks`
- `vertical_tabs_move_with_up_and_down_and_ignore_left_and_right`
- `rtl_swaps_the_horizontal_arrows`
- `disabled_builder_skips_the_tab_in_the_arrow_order`
- `closable_tabs_have_a_close_button_that_reports_its_index`
- `shift_arrows_report_a_reorder_to_the_neighbour`

Integration (`tests/extended.rs`):

- `tabs_change_the_active_panel`

## Not yet

None.
