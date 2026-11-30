# Collapsible

A collapsible is one section with a summary and a body that can be shown or hidden. Its open state is a `Model<bool>`, so the owner can read it, set it, or react to it.

## When to use

- To hide a block of detail that the user can reveal, such as advanced options.
- To hide a block that other parts of the page open or close, such as a filter panel opened by a button elsewhere.
- Do not use a collapsible for a list of sections where one must be open at a time. Use an [accordion](accordion.md) group.
- Do not use a collapsible for content that must be read before continuing. Show it.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::collapsible;
use penoos_view::{create_text, Model, Slot};

let advanced = Model::new(Signal::new(false));
let body = Slot::new(|r| create_text(r, "Timeout, retries and proxy settings."));
let section = collapsible(r, advanced, "Advanced options", &body);

// Opening the section from another control:
advanced.set(true);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `open` | `Model<bool>` (argument) | required | The open state. A click writes it, and a write opens or closes the section. |
| `title` | `&str` (argument) | required | The summary text. It is the control that toggles the section. |
| `body` | `&Slot<R>` (argument) | empty | The content shown while the section is open. |

## Variants

There are no variants. The section is one `details` element with the class `penoos-collapsible`.

## Behavior

- **Keyboard:** Enter or Space on the focused summary toggles the section. The summary is in the tab order.
- **Pointer and touch:** a click on the summary toggles the section.
- **State:** the click cancels the browser's own toggle, so the model is the only source of the open state. A `true` model opens the section on first render.
- **Accessibility:** a native `details` and `summary`. The summary exposes its expanded state, and the browser hides the body while the section is closed.

## Related

- [Accordion](accordion.md) groups several sections, with one or many open at a time.
- [Tabs](tabs.md) show one of several panels, chosen by a row of tabs.

## Tests

Unit (`src/collapsible.rs`):

- `section_opens_when_the_model_is_true`
- `body_is_rendered_after_the_summary`
- `click_on_summary_toggles_the_model`
- `summary_click_cancels_the_native_toggle`
- `model_write_opens_and_closes_the_section`

## Not yet

- A disabled collapsible.
- Animated open and close.
- A "show more" preview of the first lines of the body.
- A read-only `Prop<bool>` for the open state. The section writes its model, which is what a two-way control needs.
