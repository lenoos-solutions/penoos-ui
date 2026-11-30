# Marquee

A marquee is a line of text that scrolls across its width. Use it for a short notice that repeats, such as a news headline or an announcement. It keeps the text readable: the motion pauses when the pointer or the keyboard focus is on it.

## When to use

- A short, non-critical notice in a header or banner, such as "Maintenance tonight at 22:00".
- A ticker of short, related items, one line only.
- Do not use a marquee for content the user must read. Put the important part in static text too.
- Do not use a marquee for long text. Use a paragraph.

## Example

```rust
use penoos_ui_components::marquee;

let notice = marquee(r, "Maintenance tonight from 22:00 to 23:00");
```

The marquee takes no other props. Give it a short sentence that still makes sense if it is read once, from start to end, by a screen reader.

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `text` | `&str` (argument to `marquee`) | required | The message. It is shown twice in the scrolling track, so the loop has no gap. |

## Variants

The marquee has one look. Its colors and font come from the text tokens of the page.

## Behavior

- **Motion:** the track scrolls with a CSS animation. Under `prefers-reduced-motion` the stylesheet turns the animation off, and the text stays still and readable.
- **Pointer:** the motion pauses while the pointer is over the marquee and resumes when it leaves. The component sets the `is-paused` class to do this.
- **Keyboard and focus:** the visually hidden text alternative is focusable. Focusing it pauses the motion, and leaving it resumes the motion. This is the way a keyboard user pauses the marquee.
- **Touch:** a tap on the marquee focuses the text alternative, so the motion pauses while focus stays there.
- **Accessibility:** the scrolling track is `aria-hidden`, so screen readers do not read the repeated copies. The text alternative holds the message once, so it is read one time. It is the same text as the visible copies, so the two never disagree.

## Related

- [Alert](alert.md) is for a message the user must read and act on.
- [Toast](toast.md) is for a message that appears after an action and then goes away.

## Tests

Unit (`src/marquee.rs`):

- `text_alternative_is_focusable_and_not_hidden`
- `scrolling_track_is_hidden_and_repeats_the_text_for_a_seamless_loop`
- `pointer_over_the_marquee_pauses_it_and_leaving_resumes`
- `focus_inside_the_marquee_pauses_it_and_leaving_resumes`

## Not yet

- Speed, direction, and the number of repeats. The motion uses the default from the stylesheet.
- A pause button with an accessible name, which WCAG asks for on moving content that lasts longer than five seconds.
- Vertical scrolling.
- Rich text or links inside the marquee.
