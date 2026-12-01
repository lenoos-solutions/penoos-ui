# Skeleton

A skeleton is a grey placeholder shape that stands in for content still loading. It is a `<div>` with a width, a height, and `aria-hidden="true"`, so it adds nothing to the page's text for assistive technology. The shape matches the layout of the content it replaces, so the page does not jump when the content arrives.

## When to use

- While the layout of a page or a card is known and the data is still loading.
- To match the size of text lines, images, or avatars that will appear.
- Do not use a skeleton alone to say that the page is loading. Pair it with a [spinner](spinner.md) or a busy region, because the skeleton is silent.

## Example

```rust
use penoos_ui_components::skeleton;

let title_line = skeleton(r, "12rem", "1rem");
let body_line = skeleton(r, "100%", "0.75rem");
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `width` | `&str` (argument to `skeleton`) | required | A CSS length, such as `12rem` or `100%`. |
| `height` | `&str` (argument to `skeleton`) | required | A CSS length, such as `1rem`. |

## Variants

None. Shape and colour come from the stylesheet. Build a shape from several skeletons, one per line.

## Behavior

- **Keyboard:** not focusable.
- **Pointer and touch:** no response to clicks or taps.
- **Animation:** the pulse stops when the user prefers reduced motion.
- **Accessibility:** `aria-hidden="true"` hides the shape from assistive technology. The loading state should be announced elsewhere, for example by a spinner or a busy region.
- **Presets:** `skeleton_circle(r, diameter)` is a circle for avatars. `skeleton_image(r, width, height)` has rounded corners for thumbnails.
- **Sweep:** `skeleton_sweep(r, width, height)` sweeps a highlight across the shape instead of pulsing. It uses the shimmer class, so reduced motion stops it too.
- **Text lines:** `skeleton_text_lines(r, lines, last_width)` stacks text-height skeletons, and the last one is `last_width`.

## Matching the layout

- Give each skeleton the size of the content it replaces, so the page does not shift when data arrives.
- Use `100%` for a width that fills its container, and a fixed length for a short line.
- Remove the skeletons when the data arrives. Do not leave them behind the content.

## Related

- [Spinner](spinner.md) is for waits with no known shape of the result.
- [Progress](progress.md) is for waits with a known amount of work.

## Tests

Integration (`tests/components.rs`):

- `a_spinner_announces_its_label_and_a_skeleton_stays_silent`

Unit (`src/skeleton.rs`):

- `circle_is_a_square_of_the_diameter_with_the_circle_class`
- `text_lines_end_with_a_shorter_line`
- `sweep_uses_the_shimmer_class_instead_of_the_pulse_alone`

## Not yet

None for this component.
