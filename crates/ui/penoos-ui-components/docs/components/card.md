# Card

A card is a surface that groups related content under an optional title and description. When it has a title, it is a `<section>` labelled by that title, so screen reader users can jump between sections by name. The body is any content the parent passes in as a slot.

## When to use

- To group one item or one topic: a plan, an account summary, a settings group.
- To give a set of related items the same visual frame.
- Without a title, a card is only a visual container. Prefer a title whenever the card is a section of the page.

## Example

```rust
use penoos_ui_components::{card, CardProps};
use penoos_view::{create_text, Slot};

let body = Slot::new(|r| create_text(r, "Up to five seats."));
let plan = card(
    r,
    CardProps::new("plan")
        .title("Pro plan")
        .description("For small teams")
        .heading_level(2),
    &body,
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `id` | `&str` (in `CardProps::new`) | required | Names the title element through `id`, so it must be unique on the page. |
| `title` | `&str` | none | When set, the card is a `<section>` labelled by the title. |
| `description` | `&str` | none | Text under the title. |
| `heading_level` | `u8` | `3` | The heading level of the title, from 1 to 6. Values outside that range are clamped. Pick the level that keeps the page's heading order. |
| content slot | `&Slot<R>` (argument to `card`) | none | Rendered in the body when the slot has content. An empty slot adds no wrapper. |

## Variants

None. The card has one surface style. Use the title and description to vary the content, not the frame.

## Behavior

- **Keyboard:** the card is not focusable. Focusable content inside the body keeps its own keyboard behavior.
- **Pointer and touch:** the card does not respond to clicks. Put any action in a [button](button.md) in the body.
- **Heading:** the title is an `<h3>` by default, and `heading_level` changes it. The clamp keeps the level between 1 and 6.
- **Accessibility:** a titled card is a `<section>` with `aria-labelledby` set to the title's id. A card without a title has no label and no section name.

## Tests

Integration (`tests/components.rs`):

- `a_card_is_labelled_by_its_title_and_renders_its_slot`
- `a_card_without_a_title_or_content_has_no_empty_wrapper_or_label`

Unit (`src/card.rs`):

- `heading_level_is_clamped_to_one_through_six`
- `the_title_is_a_level_three_heading_unless_told_otherwise`

## Not yet

- A footer slot for actions.
- A media slot above the title.
- A clickable card that acts as a link.
