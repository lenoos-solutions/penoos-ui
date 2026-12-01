# Shimmer

A shimmer is a loading placeholder: a grey block with a moving highlight that marks where content will appear. Use it while a part of the page loads, so the layout does not jump when the content arrives.

## When to use

- While a card, a list row, or a paragraph loads, with the same width and height as the content that will replace it.
- Do not use a shimmer for an action in progress. Use a [spinner](spinner.md) or a [button](button.md) with `loading` set.
- Do not use a shimmer as a substitute for a message. If the load fails, show an [alert](alert.md).

## Example

```rust
use penoos_ui_components::shimmer;

let title = shimmer(r, "60%", "1.5rem");
let line = shimmer(r, "100%", "1rem");
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `width` | `&str` (argument to `shimmer`) | required | Any CSS length, such as `"12rem"` or `"100%"`. |
| `height` | `&str` (argument to `shimmer`) | required | Any CSS length, such as `"1rem"`. |

## Usage pattern

Build the placeholder with the same size as the content it replaces, and remove it when the content arrives. Keep the container's layout the same in both states, so nothing moves.

```rust
// While `loading` is true, show the placeholders. When the data arrives, show the rows instead.
let rows = [shimmer(r, "100%", "1rem"), shimmer(r, "80%", "1rem")];
```

## Variants

The shimmer has one look: a block with the surface token and a highlight. It has no rounded or circular shape yet.

## Behavior

- **Keyboard:** not focusable, and it has no keyboard behavior.
- **Pointer and touch:** no response to clicks or taps.
- **Motion:** the highlight moves across the block with a CSS animation. Under `prefers-reduced-motion` the stylesheet stops the animation and leaves a still block.
- **Accessibility:** the shimmer is `aria-hidden="true"`, so screen readers skip it. A screen reader user gets no information from a shimmer. Put `aria-busy="true"` on the container that is loading, so assistive technology knows the content is not ready yet.
- **Shapes:** `shimmer_shaped(r, width, height, shape)` takes `ShimmerShape::Rounded` or `ShimmerShape::Circle`. A circle needs equal width and height. `shimmer` is the square-cornered rectangle.
- **Lists:** `shimmer_group(r, &[(width, height), ...])` lays the placeholders out as a `ul`, with one `li` per row. The list is `aria-hidden`.
- **Text lines:** `shimmer_text_lines(r, lines, last_width)` makes text-height lines. Each line is full width except the last, which is `last_width`.

## Related

- [Skeleton](skeleton.md) is the static placeholder with no motion.
- [Spinner](spinner.md) shows that an action is in progress, with no layout.

## Tests

Unit (`src/shimmer.rs`):

- `shimmer_is_hidden_from_assistive_technology`
- `shimmer_takes_the_given_width_and_height`
- `rounded_and_circle_shapes_add_their_class`
- `group_lays_out_one_shimmer_per_row_in_order`
- `text_lines_shorten_only_the_last_line`

## Not yet

None for this component.
