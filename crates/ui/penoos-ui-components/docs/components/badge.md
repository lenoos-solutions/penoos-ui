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
| `icon` | `&Slot<R>` (argument to `badge_with_icon`) | none | A decorative icon before the text. It is hidden from assistive technology. |
| `text` (live) | `Prop<String>` (argument to `badge_live`) | required | The text, which can change while the page is open. A change is announced. |

## Variants

- `BadgeVariant::Default`: neutral text, for a plain category or count.
- `BadgeVariant::Accent`: a highlighted badge with the accent border and surface, for a new or featured item.
- `BadgeVariant::Danger`: danger-coloured text, for an overdue or failed state.

Every variant has the same border, so the shape of the badge does not depend on colour.

## Behavior

- **Keyboard:** not focusable, and it has no keyboard behavior.
- **Pointer and touch:** no response to clicks or taps.
- **Text:** the text is rendered as plain content. A badge takes no markup, so the caller passes the words that should be read.
- **Accessibility:** a badge is read as ordinary text in document order. It has no role, except a live badge from `badge_live`. If the status matters to the user, put the same information in the text of the surrounding item too.
- **Icon:** `badge_with_icon` puts the icon before the text. The icon is `aria-hidden`, so the text carries the meaning.
- **Live status:** `badge_live` is a `role="status"` region. When its text changes, the new text is announced politely.

## Related

- [Alert](alert.md) is for a message the user must read, not a status on an item.
- [Card](card.md) can hold a badge beside its title.

## Tests

Integration (`tests/components.rs`):

- `badges_carry_their_variant_class`

Unit (`src/badge.rs`):

- `each_variant_marks_the_badge_in_the_markup`
- `leading_icon_is_hidden_from_assistive_technology_and_precedes_the_text`
- `live_badge_is_a_status_region_that_follows_its_text`

## Counts

`badge_count(r, count, max)` shows a number and caps it: a count above `max` shows `max+`, so
`badge_count(r, 100, 99)` reads "99+". Zero is shown, not hidden.

Unit (`src/badge.rs`), added with the counter:

- `count_shows_the_number_up_to_the_cap`
- `count_above_the_cap_shows_the_cap_with_a_plus`
- `zero_count_is_shown_not_hidden`

## Removable badge

`badge_removable(r, text, variant, on_remove)` adds a close button named "Remove {text}".
`on_remove` runs on each click. The badge does not remove itself, so the caller takes it out of
the page in the handler.

Unit (`src/badge.rs`):

- `removable_badge_names_its_close_button_and_runs_the_handler`

## Not yet

None for this component.
