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
use penoos_reactive::Signal;
use penoos_ui_components::{rich_prompt, RichPromptProps};
use penoos_view::Model;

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

## Variants

None. The prompt has one look; it uses the `penoos-textarea` and `penoos-rich-prompt` classes.

## Behavior

**Keyboard.**

- Enter is default-prevented, so it never adds a line break, even when it submits nothing.
- Shift+Enter is not handled by the component, so the browser inserts a line break.
- Other keys are not handled.

The component does not clear the model after submitting. The parent decides: set the model to
an empty string in `on_submit`, or keep the text, for example to edit a failed message.

**Pointer and touch.** Tapping focuses the prompt and opens the on-screen keyboard, where the
return key sends a newline. Use a send button next to the prompt for touch users, since a
touch keyboard cannot send with Shift+Enter.

**Accessibility.** The prompt has an accessible name from `label`. While `submitting` is true it is
disabled and `aria-busy` is set, so assistive technology reports that the prompt is busy.

## Tests

Unit tests in `src/rich-prompt.rs`:

- `renders_a_named_textarea_bound_to_the_model`
- `enter_submits_the_trimmed_text`
- `enter_on_blank_text_does_not_submit`
- `shift_enter_and_other_keys_do_not_submit`
- `enter_prevents_the_line_break_but_shift_enter_and_other_keys_do_not`
- `submitting_disables_the_prompt_and_blocks_enter`
- `model_changes_update_the_prompt`

## Not yet

- Ignoring Enter during IME composition (for Japanese or Chinese input). The key event does not carry
  the composition state yet.
- Attachments, mentions, and slash-command menus.
- A character limit (use [`textarea`](textarea.md) with `maxlength` as a starting point).
