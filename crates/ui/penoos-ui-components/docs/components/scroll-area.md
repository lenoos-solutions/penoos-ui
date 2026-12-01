# Scroll area

A scroll area is a box with a fixed size that scrolls its content when the content is larger than the box. It keeps the page layout stable while a long list, a log, or a chat history scrolls inside its own frame.

## When to use

- A long list or log inside a panel, where scrolling the whole page would move the panel's other controls.
- A chat history, a side panel, or a code or table preview with a fixed height.
- Do not use a scroll area for a page's main content. Let the page scroll.
- Do not use a scroll area to hide content from users who cannot scroll. Keep its content reachable by keyboard.

## Example

```rust
use penoos_reactive::Signal;
use penoos_ui_components::{scroll_area, ScrollAreaProps};
use penoos_view::Slot;

let overflowing = Signal::new(true);
let history = scroll_area(
    r,
    ScrollAreaProps::new()
        .label("Chat history")
        .overflowing(overflowing),
    &Slot::new(|r| build_messages(r)),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `label` | `&str` | none | When set, the area is a `role="region"` landmark with this accessible name. Set it only when the area is worth a landmark. |
| `overflowing` | `Signal<bool>` | none | The area is a tab stop (`tabindex="0"`) while this is `true`. The component measures the layout on build and on each scroll, and writes the signal. The measurement covers the vertical axis, so a `Horizontal` area keeps the value the host sets. When unset, the area is always a tab stop. |
| `axis` | `ScrollAxis` | `Both` | `Horizontal` or `Vertical` scrolls in one direction only. The other overflow is hidden. |
| `max_size` | `u32` (pixels) | none | The largest height, or the largest width for a `Horizontal` area. Content beyond it scrolls. |
| `on_reach_end` | `FnMut()` | none | Runs on each scroll that reaches the end of the content, for infinite lists. |
| `scroll_to_bottom` | `&str` | none | The label of a button, placed after the content, that scrolls to the end. It is hidden while `overflowing` is `false`. |
| body | `&Slot<R>` (argument) | none | The content, rendered inside the scrolling box. |

## Variants

The scroll area has one look. Its scrollbar is thin and takes the design tokens' border color, so it matches the rest of the page. Use `axis` to limit the direction.

## Behavior

- **Keyboard:** a focused scroll area scrolls with the arrow keys, Page Up and Page Down, Home, and End. The browser does this, so the component adds no key handler. The area must be focused first, which is why it is a tab stop while it overflows.
- **Focus:** the area is in the tab order only while `overflowing` is `true`. When the content fits, the area is not a tab stop, so keyboard users do not stop on nothing. Without an `overflowing` signal, the area is always a tab stop.
- **Measuring:** on build, and on each scroll event, the component reads the scroll position and sizes through the renderer and sets `overflowing` to whether the content is taller than the box.
- **Scroll events:** a scroll that reaches the end of the content (within 1 px) runs `on_reach_end`. Use it to load the next page of an infinite list.
- **Scroll to bottom:** the button scrolls the content to its end. It is hidden while the content fits.
- **Pointer and touch:** the mouse wheel, a trackpad, and a touch drag scroll the content. The component does not handle these.
- **Accessibility:** a labelled area is a landmark that screen readers list by name. An unlabelled area has no role and is not announced as a region.

## Related

- [Carousel](carousel.md) moves between slides, one at a time, instead of scrolling.
- [Card](card.md) can hold a scroll area for long content.

## Tests

Unit (`src/scroll-area.rs`):

- `labelled_area_is_a_named_region`
- `unlabelled_area_is_not_a_landmark`
- `without_an_overflow_signal_the_area_is_always_a_tab_stop`
- `overflow_signal_adds_and_removes_the_tab_stop`
- `body_slot_renders_inside_the_scrolling_box`
- `axis_and_max_size_set_the_class_and_the_limit`
- `the_scroll_event_reports_reaching_the_end_only_at_the_bottom`
- `overflow_is_measured_on_build_and_on_each_scroll`
- `horizontal_area_keeps_the_overflow_value_the_host_sets`
- `scroll_to_bottom_button_moves_to_the_end_of_the_content`

Unit (`crates/framework/penoos-view/src/testing.rs`, the recording renderer):

- `scroll_position_is_clamped_to_the_scrollable_range`
- `content_that_fits_cannot_scroll`

## Not yet

- Measuring overflow on the horizontal axis. The renderer reports the vertical metrics only, so a `Horizontal` area needs the host to set `overflowing`.
