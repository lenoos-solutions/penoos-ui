# Textarea

A labelled, multi-line text field bound to a model. It sets the visible row count, can limit the
length, shows a live character count, and can be disabled. Typing updates the model and a model
change updates the field.

## When to use

- A free-text answer longer than one line, such as a bio, a note, or a description.
- A field with a length limit, where the user should see how much room is left.

Use [`rich_prompt`](rich-prompt.md) for a chat-style input that submits on Enter.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{textarea, TextareaProps};
use penoos_ui_view::Model;

let bio = Signal::new(String::new());
let props = TextareaProps::new("bio", "Bio", Model::new(bio))
    .rows(5)
    .maxlength(280);
textarea(&renderer, props);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (constructor) | required | The textarea's id. The counter's id derives from it. |
| `label` | `&str` (constructor) | required | The visible `<label for>`. |
| `value` | `Model<String>` (constructor) | required | The text. Two-way bound. |
| `rows` | `u32` | `3` | The initial visible row count. Values below 1 become 1. |
| `maxlength` | `usize` | none | The longest allowed text, in characters. Sets `maxlength` and shows a live count. |
| `disabled` | `Signal<bool>` | `false` | Reactive. Removes the textarea from the tab order. |

## Variants

None. The textarea has one look. The stylesheet's `penoos-textarea` class sets its border, font,
and vertical resizing.

## Behavior

**Keyboard.** A plain multi-line field: Enter inserts a line break, and the arrow keys move the
caret.

**Length limit.** With `maxlength`, the browser stops input at the limit. The counter reads
"12 of 280 characters" and updates as the text changes, and it also updates when the parent
changes the model.

**Pointer and touch.** Tapping focuses the field and opens the on-screen keyboard. The textarea can
be resized vertically.

**Accessibility.** The label is bound with `for`. With a limit, the counter is a polite live region,
and it is also the textarea's `aria-describedby`. A screen reader reads the count when the field
gets focus and announces changes without interrupting speech.
- `count_in(CountUnit)` measures the limit and its count in characters (default), words, bytes, or UTF-16 code units (what the browser uses for `maxlength`). Only characters and UTF-16 units also set the native `maxlength` attribute, so words and bytes are checked by the caller.
- `auto_grow(true)` grows the textarea with its content (`field-sizing: content`), instead of a height the user drags.

## Tests

Unit tests in `src/textarea.rs`:

- `defaults_to_three_rows_and_has_no_counter_without_a_limit`
- `rows_below_one_become_one`
- `maxlength_sets_the_limit_and_a_polite_live_count`
- `typing_updates_the_model_and_the_count`
- `model_changes_update_the_textarea_and_the_count`
- `disabled_follows_the_signal`

The two-way binding is also covered in `tests/extended.rs` (`textarea_is_labelled_and_two_way_bound`).

## Not yet

None for this component.
