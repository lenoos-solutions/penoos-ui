# Marquee

A marquee is a line of text that scrolls across its width. Use it for a short notice that repeats, such as a news headline or an announcement. It keeps the text readable: the motion pauses when the pointer or the keyboard focus is on it.

## When to use

- A short, non-critical notice in a header or banner, such as "Maintenance tonight at 22:00".
- A ticker of short, related items, one line only.
- Do not use a marquee for content the user must read. Put the important part in static text too.
- Do not use a marquee for long text. Use a paragraph.

## Example

```rust
use penoos_ui_components::{marquee, MarqueeDirection, MarqueeProps};
use penoos_ui_view::{create_text, Slot};

let text = Slot::new(|r| create_text(r, "Maintenance tonight from 22:00 to 23:00"));
let notice = marquee(
    r,
    MarqueeProps::new(text)
        .speed(12.0)
        .direction(MarqueeDirection::Forward)
        .repeats(3),
);
```

The content is a `Slot`, so it can hold text, links, or other nodes. Give it a short sentence that still makes sense if it is read once, from start to end, by a screen reader.

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `content` | `Slot<R>` (argument to `MarqueeProps::new`) | required | The message. It is shown twice in the scrolling track, so the loop has no gap. Links in it render as links. |
| `speed` | `f64` (`MarqueeProps::speed`) | stylesheet | Seconds for one pass. Set as the `--penoos-marquee-duration` custom property. A value that is not positive is ignored. |
| `direction` | `MarqueeDirection` (`MarqueeProps::direction`) | `Forward` | `Forward` or `Reverse`. Set as `--penoos-marquee-direction`. |
| `repeats` | `u32` (`MarqueeProps::repeats`) | infinite | How many passes to run. Set as `--penoos-marquee-repeats`. A count of zero is raised to one. |
| `vertical` | none (`MarqueeProps::vertical`) | horizontal | Scrolls up the height of the marquee instead of across its width. |

## Variants

The marquee has one look. Its colors and font come from the text tokens of the page. `vertical()` gives the vertical variant, with the `penoos-marquee--vertical` class.

## Behavior

- **Motion:** the track scrolls with a CSS animation. Under `prefers-reduced-motion` the stylesheet turns the animation off, and the text stays still and readable.
- **Pointer:** the motion pauses while the pointer is over the marquee and resumes when it leaves. The component sets the `is-paused` class to do this.
- **Keyboard and focus:** the visually hidden text alternative is focusable. Focusing it pauses the motion, and leaving it resumes the motion. This is the way a keyboard user pauses the marquee.
- **Pause button:** a button labelled "Pause" toggles the `is-user-paused` class, which keeps the motion paused until it is pressed again. It reports `aria-pressed`. WCAG asks for a control like this on moving content that lasts longer than five seconds.
- **Touch:** a tap on the marquee focuses the text alternative, so the motion pauses while focus stays there.
- **Accessibility:** the scrolling track is `aria-hidden` and `inert`, so screen readers do not read the repeated copies, and links in the copies are not focusable. The text alternative holds the message once, so it is read one time.

## Related

- [Alert](alert.md) is for a message the user must read and act on.
- [Toast](toast.md) is for a message that appears after an action and then goes away.

## Tests

Unit (`src/marquee.rs`):

- `text_alternative_is_focusable_and_not_hidden`
- `scrolling_track_is_hidden_inert_and_repeats_the_text_for_a_seamless_loop`
- `content_can_hold_links_and_other_elements`
- `speed_direction_and_repeats_are_css_custom_properties`
- `an_invalid_speed_is_ignored_and_no_properties_are_set_by_default`
- `vertical_adds_the_vertical_class`
- `the_pause_button_is_labelled_and_toggles_the_paused_state`
- `pointer_over_the_marquee_pauses_it_and_leaving_resumes`
- `focus_inside_the_marquee_pauses_it_and_leaving_resumes`

## Not yet

None for this component.
