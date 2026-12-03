# Rich Prompt

A multi-line prompt for chat and command input. Enter submits the text, and the handler receives
the trimmed text. Shift+Enter is meant for a new line. While a submission is running, the prompt is
disabled and announces that it is busy.

## When to use

- A chat composer or an AI prompt, where Enter sends and longer messages need several lines.
- A command box that accepts multi-line input and submits with one key.

Use [`textarea`](textarea.md) for a form field that is saved with the rest of the form.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{rich_prompt, RichPromptProps};
use penoos_ui_view::Model;

let draft = Signal::new(String::new());
let busy = Signal::new(false);
let props = RichPromptProps::new("Message", Model::new(draft))
    .submitting(busy)
    .on_submit(move |text| {
        busy.set(true);
        send_to_server(text); // Your code. Call `busy.set(false)` when the reply arrives.
        draft.set(String::new());
    });
rich_prompt(&renderer, props);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `label` | `&str` (constructor) | required | The accessible name, set as `aria-label`. |
| `value` | `Model<String>` (constructor) | required | The text. Two-way bound. |
| `submitting` | `Signal<bool>` | none | Reactive. While true, the prompt is disabled, has `aria-busy="true"`, and Enter does nothing. |
| `on_submit` | `FnMut(&str)` | none | Receives the trimmed text when Enter is pressed. Blank text is not submitted. |
| `max_length` | `usize` (`RichPromptProps::max_length`) | none | Limits the length in characters. Sets the native `maxlength`, and shows "n of max characters" under the prompt, polite for screen readers. |

## Variants

None. The prompt has one look; it uses the `penoos-textarea` and `penoos-rich-prompt` classes.

## Behavior

**Keyboard.**

- Enter is default-prevented, so it never adds a line break, even when it submits nothing.
- Enter during an IME composition (Japanese or Chinese input) is left alone: the component neither submits nor prevents it, so the input method can confirm its text. The check reads the key event's `composing` flag.
- Shift+Enter is not handled by the component, so the browser inserts a line break.
- Other keys are not handled.

The component does not clear the model after submitting. The parent decides: set the model to
an empty string in `on_submit`, or keep the text, for example to edit a failed message.

**Pointer and touch.** Tapping focuses the prompt and opens the on-screen keyboard, where the
return key sends a newline. Use a send button next to the prompt for touch users, since a
touch keyboard cannot send with Shift+Enter.

**Accessibility.** The prompt has an accessible name from `label`. While `submitting` is true it is
disabled and `aria-busy` is set, so assistive technology reports that the prompt is busy.

- **Character limit:** with `max_length`, the textarea gets the native `maxlength`, so the browser stops typing at the limit. The count is the same characters the textarea counts, and the prompt is wrapped in a `div` that holds the count.

## Tests

Unit tests in `src/rich-prompt.rs`:

- `renders_a_named_textarea_bound_to_the_model`
- `enter_submits_the_trimmed_text`
- `enter_on_blank_text_does_not_submit`
- `shift_enter_and_other_keys_do_not_submit`
- `enter_prevents_the_line_break_but_shift_enter_and_other_keys_do_not`
- `submitting_disables_the_prompt_and_blocks_enter`
- `model_changes_update_the_prompt`
- `max_length_sets_the_native_limit_and_a_live_count`
- `enter_during_ime_composition_is_left_to_the_input_method`

## Not yet

None.

## Out of scope

- Attachments, mentions, and slash-command menus. The reason: they need a file picker, a popup list, and a command registry, which the host application provides around the prompt.
