# Carousel

A carousel shows one slide at a time from a set of slides, and lets the user move between them with Previous and Next controls. It is a `role="region"` with `aria-roledescription="carousel"`. Each slide is a named group, so a screen reader user can hear "2 of 3".

## When to use

- To show related items that are better viewed one at a time: a set of product photos, a set of onboarding steps, a set of cards from one list.
- When the user should choose when to move. The carousel does not rotate by itself.
- Do not use a carousel to hide important content that users must see. Every slide must be reachable by the controls.
- Do not use a carousel for a set of links that fit on the page. Use a list.

## Example

```rust
use penoos_ui_reactive::Signal;
use penoos_ui_components::{carousel, CarouselProps};
use penoos_ui_view::Model;

let index = Signal::new(0);
let slides = carousel(
    r,
    CarouselProps::new(&["Welcome", "Create a project", "Invite your team"])
        .label("Getting started")
        .index(Model::new(index))
        .wrap(true),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `items` | `&[&str]` (argument to `CarouselProps::new`) | required | One text per slide. |
| `label` | `&str` | `Carousel` | The region's accessible name. Name it when a page has more than one carousel. |
| `index` | `Model<usize>` | `0` | The shown slide. The carousel writes it when the user moves, so the parent can read it or set it. A stale index shows the last slide. |
| `wrap` | `bool` | `false` | When `true`, moving past the last slide returns to the first, and the reverse. When `false`, the control at an end is disabled. |
| `vertical` | builder `.vertical()` | horizontal | Stacks the slides top to bottom. Up and Down move between them, and Left and Right are left to the browser. The region gets `aria-orientation="vertical"`. |
| `dots` | builder `.dots()` | none | One dot button per slide, named "Go to slide n". A dot jumps to its slide, and the shown slide's dot has `aria-current="true"`. |
| `swipe` | `Rc<dyn Pointer>` (`.swipe(..)`) | none | Uses the pointer port. A drag of more than 50 px across the carousel moves one slide. |

## Variants

The carousel has one look. Its controls use the outline small button style from the button component. A vertical carousel stacks its controls in a column.

## Behavior

- **Keyboard:** ArrowLeft and ArrowRight move one slide, or ArrowUp and ArrowDown when `vertical`. Home and End go to the first and last slide. The keys work when focus is anywhere inside the region. Keys with Control, Alt, or Meta are left alone, so browser shortcuts keep working.
- **Focus:** the Previous and Next buttons are in the tab order. A disabled button leaves the tab order, as the native `disabled` attribute does. When a move disables the button that has focus, focus moves to the other one.
- **Pointer and touch:** a click on Previous or Next, or on a dot, moves to that slide. With `swipe`, a press inside the carousel followed by a release more than 50 px away moves one slide: to the left goes forward, and up goes forward when `vertical`. A shorter drag does nothing. The region sets `touch-action` so the page still scrolls across the carousel.
- **Autoplay:** opt-in. `CarouselProps::autoplay(timers, every)` moves to the next slide each interval, through the `timers` port, and wraps at the end. A "Pause slides" button (`aria-pressed`) stops and restarts the rotation.
- **Accessibility:** the region has `role="region"`, `aria-roledescription="carousel"`, and a label. Each slide is a `role="group"` with `aria-roledescription="slide"` and a name such as "2 of 3". Slides other than the current one have the `hidden` attribute, so they are removed from the accessibility tree. The track is `aria-live="polite"`, so the new slide is announced after a move.

## Related

- [Card](card.md) can hold each slide's content.
- [Scroll area](scroll-area.md) is for one long piece of content, not a set of slides.

## Tests

Integration (`tests/catalog2.rs`):

- `carousel_chat_empty_and_drop_components_render_text`

Unit (`src/carousel.rs`):

- `region_is_a_labelled_carousel`
- `each_slide_is_named_by_its_position`
- `only_the_first_slide_is_visible_at_the_start`
- `next_and_previous_move_one_slide_and_write_the_index`
- `controls_are_disabled_at_the_ends_unless_wrapping`
- `wrapping_loops_from_the_last_slide_to_the_first_and_back`
- `arrow_keys_on_the_region_move_one_slide`
- `home_and_end_jump_to_the_first_and_last_slide`
- `modified_arrow_keys_are_left_to_the_browser`
- `parent_signal_changes_the_visible_slide`
- `a_stale_index_shows_the_last_slide`
- `empty_carousel_disables_both_controls`
- `track_is_a_polite_live_region`
- `autoplay_advances_each_interval_and_wraps_at_the_end`
- `the_pause_button_stops_the_rotation_until_it_is_pressed_again`
- `vertical_carousel_moves_with_up_and_down_and_leaves_left_and_right_alone`
- `dot_buttons_jump_to_their_slide_and_mark_the_current_one`
- `a_drag_of_more_than_50_pixels_moves_one_slide_and_a_short_one_does_not`
- `a_vertical_swipe_up_moves_forward`

## Not yet

- A slide count such as "2 / 3" on screen. The slides already carry this for screen readers.
