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
| `overflowing` | `Signal<bool>` | none | Reactive. The area is a tab stop (`tabindex="0"`) while this is `true`. The host measures the layout and sets it. When unset, the area is always a tab stop. |
| body | `&Slot<R>` (argument) | none | The content, rendered inside the scrolling box. |

## Variants

The scroll area has one look. Its scrollbar follows the operating system or the browser.

## Behavior

- **Keyboard:** a focused scroll area scrolls with the arrow keys, Page Up and Page Down, Home, and End. The browser does this, so the component adds no key handler. The area must be focused first, which is why it is a tab stop while it overflows.
- **Focus:** the area is in the tab order only while `overflowing` is `true`. When the content fits, the area is not a tab stop, so keyboard users do not stop on nothing. Without an `overflowing` signal, the area is always a tab stop, because the framework cannot measure the layout.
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

## Not yet

- Measuring the layout in the framework. The host must set the `overflowing` signal.
- Custom scrollbars that match the design tokens.
- Horizontal-only or vertical-only scrolling with a size limit.
- Scroll position events, such as "reached the end", for infinite lists.
- A "scroll to bottom" control.
