# Chips

A list of removable chips bound to a model that holds a list of strings. Each chip has a remove
button named after the chip, and a focused chip can be removed with Backspace or Delete. Removing a
chip writes the shorter list back to the model, so the parent always has the current selection.

## When to use

- A set of tags, labels, or filters that the user builds and trims.
- A selected-recipients or selected-items list that the user can edit.

Use a multi-select control to choose items from a fixed list.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{chips, ChipsProps};
use penoos_ui_view::Model;

let tags = Signal::new(vec!["Rust".to_owned(), "UI".to_owned()]);
let props = ChipsProps::new("Selected tags", Model::new(tags));
chips(&renderer, props);

// Add a chip from the parent:
tags.update(|list| list.push("Web".to_owned()));
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `label` | `&str` (constructor) | required | The list's accessible name, set as `aria-label`. |
| `items` | `Model<Vec<String>>` (constructor) | required | The chips in order. Removing a chip writes the list back. Two-way bound. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Disables the remove buttons and ignores Backspace and Delete. |
| `max_visible` | `.max_visible(count)` | none | Shows the first `count` chips and a "+N more" button. Pressing it shows every chip, and the button then reads "Show fewer". The button is hidden when every chip fits. |
| `add_input` | `.add_input(placeholder, on_add)` | none | Adds a text input after the chips. Enter sends the trimmed text to `on_add` when it is not empty, then clears the input. The host adds the chip to the model. |

## Variants

None. Every chip has the same look, set by the `penoos-chip` and `penoos-chip__remove` classes.

## Behavior

**Keyboard.** Each chip is focusable with Tab. On a focused chip:

- Backspace or Delete removes the chip. The key is default-prevented, and focus moves to the chip
  that takes its place, or the new last chip.
- Alt with ArrowLeft or ArrowRight moves the chip one place earlier or later. The key is
  default-prevented, and focus follows the chip to its new place. At either end nothing happens.
- Other keys do nothing.

Each remove button is also in the tab order and works with Enter or Space, as a button does. The
"+N more" button and the add input are in the tab order too.

**Pointer and touch.** Clicking or tapping a chip's remove button removes that chip.

**Reactive list.** Changes to the model are shown at once: added items appear, and removed items
disappear. Chips are keyed by position, so duplicate names work, and only chips whose text changed
are rebuilt.

**Accessibility.** The list has `aria-label` and the chips are list items. Each remove button is
named "Remove {name}", so the screen reader does not say only "×".

## Tests

Unit tests in `src/chips.rs`:

- `renders_one_named_chip_per_item`
- `clicking_remove_writes_the_shorter_list_back`
- `duplicate_names_are_removed_by_position`
- `backspace_and_delete_remove_the_focused_chip`
- `the_list_follows_the_model`
- `disabled_blocks_clicks_and_keys_and_disables_the_buttons`
- `removing_a_chip_focuses_the_one_that_takes_its_place`
- `removing_the_last_chip_focuses_the_new_last_chip`
- `a_removal_key_is_default_prevented_and_other_keys_are_not`
- `a_disabled_list_does_not_prevent_the_removal_key`
- `max_visible_shows_the_first_chips_and_a_button_that_expands`
- `overflow_button_is_hidden_when_every_chip_fits`
- `add_input_sends_the_trimmed_text_on_enter_and_clears_the_input`
- `alt_arrows_reorder_the_chip_and_follow_it_with_focus`

## Out of scope

- **Reordering chips by drag and drop.** Pointer drag is not built. Keyboard reorder with Alt and ArrowLeft or ArrowRight is provided instead, and it works the same for every chip.

## Not yet

- Moving focus to the next chip after a removal is done; see the keyboard section.
