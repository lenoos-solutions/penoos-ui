# Badge

A badge is a short label that shows a status, a category, or a count. It is a `<span>` with no interactive behavior. Its meaning must come from its text, not from its colour alone.

## When to use

- To show a status next to an item: "New", "Paid", "Overdue".
- To show a small count or category that supports a heading or a row.
- Do not use a badge for an action or a navigation target. Use a [button](button.md) or a link.
- Do not use a badge for a message that needs the user's attention. Use an [alert](alert.md).

## Example

```rust
use penoos_ui_components::{badge, BadgeVariant};

let overdue = badge(r, "Overdue", BadgeVariant::Danger);
let new_item = badge(r, "New", BadgeVariant::Accent);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `text` | `&str` (argument to `badge`) | required | The visible text. Its meaning must not depend on colour. |
| `variant` | `BadgeVariant` (argument to `badge`) | `Default` | The look of the badge. |

## Variants

- `BadgeVariant::Default`: neutral text, for a plain category or count.
- `BadgeVariant::Accent`: a highlighted badge with the accent border and surface, for a new or featured item.
- `BadgeVariant::Danger`: danger-coloured text, for an overdue or failed state.

Every variant has the same border, so the shape of the badge does not depend on colour.

## Behavior

- **Keyboard:** not focusable, and it has no keyboard behavior.
- **Pointer and touch:** no response to clicks or taps.
- **Text:** the text is rendered as plain content. A badge takes no markup, so the caller passes the words that should be read.
- **Accessibility:** a badge is read as ordinary text in document order. It has no role. If the status matters to the user, put the same information in the text of the surrounding item too.

## Related

- [Alert](alert.md) is for a message the user must read, not a status on an item.
- [Card](card.md) can hold a badge beside its title.

## Tests

Integration (`tests/components.rs`):

- `badges_carry_their_variant_class`

Unit (`src/badge.rs`):

- `each_variant_marks_the_badge_in_the_markup`

## Not yet

- A removable badge with a close button.
- A badge with a leading icon.
- A numeric counter that caps values, such as "99+".
- A live region for badges whose status changes while the page is open.
