//! Carousel: slides shown one at a time, with previous and next controls.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `items` | required | One text per slide. |
//! | `label` | `Carousel` | The region's accessible name. |
//! | `index` | `0` | A `Model<usize>`: the shown slide. The carousel writes it when the user moves, so the parent can read or set it. |
//! | `wrap` | `false` | When `true`, moving past the last slide returns to the first, and the reverse. When `false`, the control at an end is disabled. |
//!
//! Behavior: Previous and Next buttons. Keyboard: ArrowLeft and ArrowRight move one slide, Home
//! and End go to the first and last. The keys work when focus is anywhere in the region, and
//! keys with Control, Alt, or Meta are left to the browser. There is no automatic rotation,
//! because the framework has no timers yet, so the user is never moved without asking.
//!
//! Accessibility: the region has `role="region"` and `aria-roledescription="carousel"`. Each
//! slide is a group with `aria-roledescription="slide"` named "n of m". Slides other than the
//! current one are `hidden`. The track is a polite live region, so a new slide is announced.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use penoos_platform::{TimerId, Timers};
use penoos_reactive::{effect, on_cleanup, Signal};
use penoos_view::{
    add_key_listener, add_listener, append_child, focus, KeyEvent, Model, Renderer, Shared,
};

use crate::button::{ButtonSize, ButtonVariant};
use crate::util::{bind_attr, classes, el, html_bool, text_in};

/// The props of [`carousel`].
pub struct CarouselProps {
    items: Vec<String>,
    label: String,
    index: Option<Model<usize>>,
    wrap: bool,
    autoplay: Option<(Rc<dyn Timers>, Duration)>,
}

impl CarouselProps {
    /// Props for a carousel with one slide per entry of `items`.
    pub fn new(items: &[&str]) -> Self {
        Self {
            items: items.iter().map(|item| (*item).to_owned()).collect(),
            label: "Carousel".to_owned(),
            index: None,
            wrap: false,
            autoplay: None,
        }
    }

    /// Moves to the next slide every `every`, through the `timers` port, and wraps at the end. A
    /// "Pause slides" button stops and restarts the rotation.
    #[must_use]
    pub fn autoplay(mut self, timers: Rc<dyn Timers>, every: Duration) -> Self {
        self.autoplay = Some((timers, every));
        self
    }

    /// Sets the region's accessible name.
    #[must_use]
    pub fn label(mut self, label: &str) -> Self {
        self.label = label.to_owned();
        self
    }

    /// Binds the shown slide to the parent's index.
    #[must_use]
    pub fn index(mut self, index: Model<usize>) -> Self {
        self.index = Some(index);
        self
    }

    /// Lets the controls wrap from the last slide to the first, and back.
    #[must_use]
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
}

/// Builds a carousel.
pub fn carousel<R: Renderer>(r: &Shared<R>, props: CarouselProps) -> R::Node {
    let CarouselProps {
        items,
        label,
        index,
        wrap,
        autoplay,
    } = props;
    let index = index.unwrap_or_else(|| Model::new(Signal::new(0)));
    let len = items.len();

    let region = el(
        r,
        "div",
        &[
            ("class", "penoos-carousel"),
            ("role", "region"),
            ("aria-roledescription", "carousel"),
            ("aria-label", &label),
        ],
    );
    let track = el(
        r,
        "div",
        &[("class", "penoos-carousel-track"), ("aria-live", "polite")],
    );
    for (i, item) in items.iter().enumerate() {
        let slide = el(
            r,
            "div",
            &[
                ("class", "penoos-carousel-item"),
                ("role", "group"),
                ("aria-roledescription", "slide"),
                ("aria-label", &format!("{} of {len}", i + 1)),
            ],
        );
        bind_attr(r, &slide, "hidden", move || {
            html_bool(active(index.get(), len) != i)
        });
        text_in(r, &slide, item);
        append_child(r, &track, &slide);
    }
    append_child(r, &region, &track);

    let controls = el(r, "div", &[("class", "penoos-carousel-controls")]);
    let button_class = classes([
        "penoos-button",
        ButtonVariant::Outline.class(),
        ButtonSize::Sm.class(),
        "penoos-carousel-control",
    ]);
    let previous = control(r, &button_class, "Previous slide");
    let next = control(r, &button_class, "Next slide");
    append_child(r, &controls, &previous);
    append_child(r, &controls, &next);
    if let Some((timers, every)) = autoplay {
        let paused = Signal::new(false);
        let pause = control(r, &button_class, "Pause slides");
        bind_attr(r, &pause, "aria-pressed", move || {
            Some(if paused.get() { "true" } else { "false" }.to_owned())
        });
        add_listener(
            r,
            &pause,
            "click",
            Box::new(move || paused.set(!paused.get())),
        );
        append_child(r, &controls, &pause);
        rotate_every(timers, every, index, paused, len);
    }
    append_child(r, &region, &controls);

    for (button, forward) in [(&previous, false), (&next, true)] {
        bind_attr(r, button, "disabled", move || {
            let current = active(index.get(), len);
            html_bool(step(current, len, forward, wrap) == current)
        });
        let (r_click, previous_click, next_click) =
            (Shared::clone(r), previous.clone(), next.clone());
        add_listener(
            r,
            button,
            "click",
            Box::new(move || {
                index.set(step(index.get(), len, forward, wrap));
                settle_focus(&r_click, &previous_click, &next_click, index, len, wrap);
            }),
        );
    }

    let (r_key, previous_key, next_key) = (Shared::clone(r), previous.clone(), next.clone());
    add_key_listener(r, &region, move |event: &KeyEvent| {
        if event.ctrl || event.alt || event.meta {
            return;
        }
        let current = active(index.get(), len);
        let target = match event.key.as_str() {
            "ArrowLeft" => step(current, len, false, wrap),
            "ArrowRight" => step(current, len, true, wrap),
            "Home" => 0,
            "End" => len.saturating_sub(1),
            _ => return,
        };
        event.prevent_default();
        index.set(target);
        settle_focus(&r_key, &previous_key, &next_key, index, len, wrap);
    });
    region
}

/// Builds one of the Previous and Next buttons.
/// Advances `index` one slide, with wrapping, after each `every` while `paused` is false. A change
/// of `index` or `paused` re-arms the timer, so a manual move restarts the wait.
fn rotate_every(
    timers: Rc<dyn Timers>,
    every: Duration,
    index: Model<usize>,
    paused: Signal<bool>,
    len: usize,
) {
    let pending: Rc<Cell<Option<TimerId>>> = Rc::default();
    let (cleanup_timers, cleanup_pending) = (Rc::clone(&timers), Rc::clone(&pending));
    let _ = on_cleanup(move || {
        if let Some(id) = cleanup_pending.take() {
            cleanup_timers.clear_timeout(id);
        }
    });
    effect(move || {
        let _ = index.get();
        if let Some(id) = pending.take() {
            timers.clear_timeout(id);
        }
        if !paused.get() && len > 1 {
            let next = index;
            let id = timers.set_timeout(
                every,
                Box::new(move || next.set(step(active(next.get(), len), len, true, true))),
            );
            pending.set(Some(id));
        }
    });
}

fn control<R: Renderer>(r: &Shared<R>, class: &str, text: &str) -> R::Node {
    let button = el(r, "button", &[("type", "button"), ("class", class)]);
    text_in(r, &button, text);
    button
}

/// Moves focus to the enabled control when the focused one has just been disabled at an end.
/// A disabled button leaves focus, so without this the keyboard user would lose their place.
fn settle_focus<R: Renderer>(
    r: &Shared<R>,
    previous: &R::Node,
    next: &R::Node,
    index: Model<usize>,
    len: usize,
    wrap: bool,
) {
    let current = active(index.get(), len);
    let at_start = step(current, len, false, wrap) == current;
    let at_end = step(current, len, true, wrap) == current;
    match (at_start, at_end) {
        (true, false) => focus(r, next),
        (false, true) => focus(r, previous),
        _ => {}
    }
}

/// The slide to show for `index`, clamped so a stale index never hides every slide.
fn active(index: usize, len: usize) -> usize {
    index.min(len.saturating_sub(1))
}

/// The slide one step forward or back from `current`. At an end it stays put, or wraps when
/// `wrap` is set.
fn step(current: usize, len: usize, forward: bool, wrap: bool) -> usize {
    if len == 0 {
        return 0;
    }
    let current = active(current, len);
    match (forward, wrap) {
        (true, _) if current + 1 < len => current + 1,
        (true, true) => 0,
        (true, false) => current,
        (false, _) if current > 0 => current - 1,
        (false, true) => len - 1,
        (false, false) => current,
    }
}

#[cfg(test)]
mod tests {
    use penoos_reactive::Signal;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{mount, KeyEvent, Model, Mounted};

    use super::*;

    type R = RecordingRenderer;

    fn build(props: CarouselProps) -> Mounted<R> {
        mount(|r| carousel(r, props), R::new())
    }

    fn slides(m: &Mounted<R>) -> Vec<RecordedNode> {
        let r = m.renderer.borrow();
        r.children(r.children(m.root)[0]).to_vec()
    }

    fn controls(m: &Mounted<R>) -> (RecordedNode, RecordedNode) {
        let r = m.renderer.borrow();
        let bar = r.children(m.root)[1];
        (r.children(bar)[0], r.children(bar)[1])
    }

    fn visible_slide(m: &Mounted<R>) -> Option<usize> {
        let r = m.renderer.borrow();
        slides(m)
            .iter()
            .position(|slide| r.attr(*slide, "hidden").is_none())
    }

    fn is_disabled(m: &Mounted<R>, control: RecordedNode) -> bool {
        m.renderer.borrow().attr(control, "disabled").is_some()
    }

    fn press(m: &Mounted<R>, control: RecordedNode) {
        RecordingRenderer::fire(&m.renderer, control, "click");
    }

    fn focus_node(m: &Mounted<R>, node: RecordedNode) {
        penoos_view::focus(&m.renderer, &node);
    }

    fn key(m: &Mounted<R>, name: &str) {
        RecordingRenderer::fire_key(&m.renderer, m.root, name);
    }

    #[test]
    fn region_is_a_labelled_carousel() {
        let m = build(CarouselProps::new(&["One"]));
        {
            let r = m.renderer.borrow();
            assert_eq!(r.attr(m.root, "role"), Some("region"));
            assert_eq!(r.attr(m.root, "aria-roledescription"), Some("carousel"));
            assert_eq!(r.attr(m.root, "aria-label"), Some("Carousel"));
        }
        let custom = build(CarouselProps::new(&["One"]).label("Featured"));
        assert_eq!(
            custom.renderer.borrow().attr(custom.root, "aria-label"),
            Some("Featured")
        );
    }

    #[test]
    fn each_slide_is_named_by_its_position() {
        let m = build(CarouselProps::new(&["One", "Two", "Three"]));
        let r = m.renderer.borrow();
        let names: Vec<_> = slides(&m)
            .iter()
            .map(|slide| r.attr(*slide, "aria-label").unwrap().to_owned())
            .collect();
        assert_eq!(names, ["1 of 3", "2 of 3", "3 of 3"]);
        assert_eq!(r.attr(slides(&m)[0], "aria-roledescription"), Some("slide"));
    }

    #[test]
    fn only_the_first_slide_is_visible_at_the_start() {
        let m = build(CarouselProps::new(&["One", "Two"]));
        assert_eq!(visible_slide(&m), Some(0));
        let (previous, next) = controls(&m);
        assert!(is_disabled(&m, previous));
        assert!(!is_disabled(&m, next));
    }

    #[test]
    fn next_and_previous_move_one_slide_and_write_the_index() {
        let index = Signal::new(0);
        let m = build(CarouselProps::new(&["One", "Two", "Three"]).index(Model::new(index)));
        let (previous, next) = controls(&m);

        press(&m, next);
        assert_eq!(index.get(), 1);
        assert_eq!(visible_slide(&m), Some(1));

        press(&m, previous);
        assert_eq!(index.get(), 0);
        assert_eq!(visible_slide(&m), Some(0));
    }

    #[test]
    fn controls_are_disabled_at_the_ends_unless_wrapping() {
        let index = Signal::new(2);
        let m = build(CarouselProps::new(&["One", "Two", "Three"]).index(Model::new(index)));
        let (previous, next) = controls(&m);
        assert!(!is_disabled(&m, previous));
        assert!(is_disabled(&m, next));
    }

    #[test]
    fn wrapping_loops_from_the_last_slide_to_the_first_and_back() {
        let index = Signal::new(2);
        let m = build(
            CarouselProps::new(&["One", "Two", "Three"])
                .index(Model::new(index))
                .wrap(true),
        );
        let (previous, next) = controls(&m);
        assert!(!is_disabled(&m, next));
        press(&m, next);
        assert_eq!(index.get(), 0);

        press(&m, previous);
        assert_eq!(index.get(), 2);
    }

    #[test]
    fn arrow_keys_on_the_region_move_one_slide() {
        let index = Signal::new(0);
        let m = build(CarouselProps::new(&["One", "Two", "Three"]).index(Model::new(index)));
        key(&m, "ArrowRight");
        assert_eq!(index.get(), 1);
        key(&m, "ArrowLeft");
        assert_eq!(index.get(), 0);
        key(&m, "ArrowLeft");
        assert_eq!(index.get(), 0, "the first slide stays put without wrap");
    }

    #[test]
    fn home_and_end_jump_to_the_first_and_last_slide() {
        let index = Signal::new(1);
        let m = build(CarouselProps::new(&["One", "Two", "Three"]).index(Model::new(index)));
        key(&m, "End");
        assert_eq!(index.get(), 2);
        key(&m, "Home");
        assert_eq!(index.get(), 0);
    }

    #[test]
    fn modified_arrow_keys_are_left_to_the_browser() {
        let index = Signal::new(0);
        let m = build(CarouselProps::new(&["One", "Two"]).index(Model::new(index)));
        let mut alt_right = KeyEvent::new("ArrowRight");
        alt_right.alt = true;
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &alt_right);
        assert_eq!(index.get(), 0);
        assert!(!alt_right.is_default_prevented());
    }

    #[test]
    fn handled_keys_prevent_the_browser_default_and_other_keys_do_not() {
        let index = Signal::new(1);
        let m = build(CarouselProps::new(&["One", "Two", "Three"]).index(Model::new(index)));
        for name in ["ArrowLeft", "ArrowRight", "Home", "End"] {
            let event = KeyEvent::new(name);
            RecordingRenderer::fire_key_event(&m.renderer, m.root, &event);
            assert!(event.is_default_prevented(), "{name} should be prevented");
        }
        let typed = KeyEvent::new("a");
        RecordingRenderer::fire_key_event(&m.renderer, m.root, &typed);
        assert!(!typed.is_default_prevented());
    }

    #[test]
    fn keyboard_move_to_the_last_slide_moves_focus_off_the_disabled_next() {
        let index = Signal::new(1);
        let m = build(CarouselProps::new(&["One", "Two", "Three"]).index(Model::new(index)));
        let (previous, next) = controls(&m);
        focus_node(&m, next);

        key(&m, "End");
        assert!(is_disabled(&m, next));
        assert_eq!(m.renderer.borrow().focused(), Some(previous));
    }

    #[test]
    fn clicking_next_at_the_last_slide_keeps_focus_on_previous() {
        let index = Signal::new(1);
        let m = build(CarouselProps::new(&["One", "Two", "Three"]).index(Model::new(index)));
        let (previous, next) = controls(&m);
        focus_node(&m, next);

        press(&m, next);
        assert_eq!(index.get(), 2);
        assert_eq!(m.renderer.borrow().focused(), Some(previous));
    }

    #[test]
    fn moves_that_leave_both_controls_enabled_keep_focus_where_it_is() {
        let index = Signal::new(1);
        let m = build(CarouselProps::new(&["A", "B", "C", "D"]).index(Model::new(index)));
        let (_, next) = controls(&m);
        focus_node(&m, next);

        press(&m, next);
        assert_eq!(index.get(), 2);
        assert_eq!(m.renderer.borrow().focused(), Some(next));
    }

    #[test]
    fn parent_signal_changes_the_visible_slide() {
        let index = Signal::new(0);
        let m = build(CarouselProps::new(&["One", "Two", "Three"]).index(Model::new(index)));
        index.set(2);
        assert_eq!(visible_slide(&m), Some(2));
        let (_, next) = controls(&m);
        assert!(is_disabled(&m, next));
    }

    #[test]
    fn a_stale_index_shows_the_last_slide() {
        let index = Signal::new(9);
        let m = build(CarouselProps::new(&["One", "Two"]).index(Model::new(index)));
        assert_eq!(visible_slide(&m), Some(1));
    }

    #[test]
    fn empty_carousel_disables_both_controls() {
        let m = build(CarouselProps::new(&[]));
        let (previous, next) = controls(&m);
        assert!(is_disabled(&m, previous));
        assert!(is_disabled(&m, next));
    }

    #[test]
    fn track_is_a_polite_live_region() {
        let m = build(CarouselProps::new(&["One"]));
        let track = m.renderer.borrow().children(m.root)[0];
        assert_eq!(m.renderer.borrow().attr(track, "aria-live"), Some("polite"));
    }

    #[test]
    fn autoplay_advances_each_interval_and_wraps_at_the_end() {
        use penoos_platform::fake::FakeTimers;
        use std::time::Duration;

        let timers = Rc::new(FakeTimers::new());
        let index = Signal::new(0);
        let (clock, model) = (timers.clone(), Model::new(index));
        let props = CarouselProps::new(&["a", "b", "c"])
            .index(model)
            .autoplay(clock, Duration::from_secs(3));
        let _m = mount(move |r| carousel(r, props), RecordingRenderer::new());

        timers.advance(Duration::from_secs(3));
        assert_eq!(index.get(), 1);
        timers.advance(Duration::from_secs(3));
        assert_eq!(index.get(), 2);
        timers.advance(Duration::from_secs(3));
        assert_eq!(index.get(), 0, "rotation wraps from the last slide");
    }

    #[test]
    fn the_pause_button_stops_the_rotation_until_it_is_pressed_again() {
        use penoos_platform::fake::FakeTimers;
        use std::time::Duration;

        let timers = Rc::new(FakeTimers::new());
        let index = Signal::new(0);
        let (clock, model) = (timers.clone(), Model::new(index));
        let props = CarouselProps::new(&["a", "b", "c"])
            .index(model)
            .autoplay(clock, Duration::from_secs(3));
        let m = mount(move |r| carousel(r, props), RecordingRenderer::new());
        let pause = {
            let r = m.renderer.borrow();
            r.children(r.children(m.root)[1])[2]
        };

        press(&m, pause);
        timers.advance(Duration::from_secs(30));
        assert_eq!(index.get(), 0, "paused slides stay put");
        press(&m, pause);
        timers.advance(Duration::from_secs(3));
        assert_eq!(index.get(), 1);
    }
}
