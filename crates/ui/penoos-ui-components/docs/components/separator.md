# Separator

A separator is a thin rule that divides content. It is either semantic, announced as a separator with its orientation, or decorative, hidden from assistive technology. Choose the decorative form when the rule only adds visual space between items that are already clear.

## When to use

- To divide two groups of content in a list, a menu, or a toolbar.
- Use the vertical form between items on one row, such as a toolbar.
- Use `decorative` when the rule adds no meaning. Use the semantic form when it separates two sections a user would want to skip between.
- Do not use a separator to create space. Use the layout's spacing.

## Example

```rust
use penoos_ui_components::{separator, Orientation};

let between_sections = separator(r, Orientation::Horizontal, false);
let between_actions = separator(r, Orientation::Vertical, true);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `orientation` | `Orientation` (argument to `separator`) | `Horizontal` | `Horizontal` or `Vertical`. |
| `decorative` | `bool` (argument to `separator`) | required | `true` gives `role="none"`, hidden from assistive technology. `false` gives `role="separator"` with `aria-orientation`. |

## Variants

- `Orientation::Horizontal`: a full-width rule. Set `aria-orientation` to `horizontal` in the semantic form.
- `Orientation::Vertical`: a full-height rule that fills the height of its row. Set `aria-orientation` to `vertical` in the semantic form.

## Behavior

- **Keyboard:** not focusable, so it does not take part in keyboard navigation.
- **Pointer and touch:** no response to clicks or taps.
- **Layout:** the rule uses logical properties, so the vertical form works in right-to-left layouts.
- **Accessibility:** a semantic separator has `role="separator"` and an orientation. A decorative one has `role="none"` and no orientation, so it is skipped.

## Choosing the form

- Use the semantic form when a user would want to skip past the rule with a screen reader.
- Use the decorative form for a rule that only adds visual space between items that are already clear.
- A vertical rule needs a row with a height. Inside a column, use a horizontal rule instead.

## Related(card.md) can use a separator to divide the parts of its body.
- [Button](button.md) groups in a toolbar can be divided with a vertical separator.

## Tests

Integration (`tests/components.rs`):

- `a_separator_is_semantic_or_hidden_from_assistive_technology`

Unit: none. The behavior is covered by the integration test above.

## Labelled separator

`separator_with_label(r, "or")` draws a horizontal rule on each side of a visible label. The
container is `role="separator"` with the label as its name. The rules and the visible label text
are hidden from assistive technology, so the label is read once.

Unit (`src/separator.rs`):

- `labelled_separator_is_named_by_its_label_and_shows_it`
- `decorative_separator_has_no_separator_role`

## Not yet

- Separators in a menu that the keyboard can skip, which need the menu component.
