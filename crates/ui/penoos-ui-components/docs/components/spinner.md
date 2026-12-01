# Spinner

A spinner is an indeterminate loading indicator. It is a `<span>` with `role="status"` and an `aria-label`, so the label is announced once when the spinner appears. It shows that work is in progress without saying how long it will take.

## When to use

- While a request or a short task runs and the length of the wait is unknown.
- Inside a [button](button.md) while it is loading. The button shows its own spinner, so you do not add one there.
- Use a [progress](progress.md) bar when the amount of work is known and the user benefits from seeing how far along it is.
- Use a [skeleton](skeleton.md) when the layout of the page is known and only the content is missing.

## Example

```rust
use penoos_ui_components::spinner;

let loading = spinner(r, "Loading results");
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `label` | `&str` (argument to `spinner`) | required | The text announced for the loading state, such as "Loading results". |

## Variants

None. The spinner has one size and one colour, set by the stylesheet. Inside a button, the button's own inline spinner is used instead.

## Behavior

- **Keyboard:** not focusable.
- **Pointer and touch:** no response to clicks or taps.
- **Animation:** the rotation stops when the user prefers reduced motion.
- **Accessibility:** `role="status"` with `aria-label` makes the label the announcement. The spinner has no text content, so the label is the only thing read.
- `spinner_with_timeout(r, label, timers, after, slow)` reveals the `slow` message once the delay has passed, through the `timers` port.

## Writing the label

- Say what the spinner is waiting for, such as "Loading results" or "Saving changes".
- Keep the label in the same language as the page, because it is read aloud.

## Placement

- Put the spinner where the result will appear, so the user's eyes stay in place.
- Show one spinner per region. Several spinners in one region are noisy to a screen reader.

## Related(button.md) shows its own inline spinner while loading, so it does not need a separate one.
- [Progress](progress.md) reports how far along a task with a known amount of work is.
- [Skeleton](skeleton.md) stands in for content whose layout is already known.

## Tests

Integration (`tests/components.rs`):

- `a_spinner_announces_its_label_and_a_skeleton_stays_silent`

Unit: none. The behavior is covered by the integration test above.

## Not yet

- Size variants.
- A spinner with a visible caption.
