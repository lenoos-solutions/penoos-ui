//! Marquee: content that scrolls across the width (or up the height), for short notices.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `content` | required | A [`Slot`]: text, links, or other nodes. It is shown twice in the scrolling track so the loop has no gap. |
//! | `speed` | 12 | Seconds for one pass, set as the track's `animation-duration`. Ignored unless positive and finite. |
//! | `direction` | `Forward` | [`MarqueeDirection`], set as the track's `animation-direction`. |
//! | `repeats` | infinite | How many passes to run, set as the track's `animation-iteration-count`. |
//! | `vertical` | `false` | Scrolls up the height instead of across the width. |
//!
//! Behavior: the track scrolls with a CSS animation. It pauses while the pointer is over the
//! marquee or while focus is inside it, by setting the `is-paused` class. A pause button toggles
//! the `is-user-paused` class, so the motion stays paused until the button is pressed again. The
//! stylesheet turns the animation off under `prefers-reduced-motion`.
//!
//! Accessibility: the scrolling track is `aria-hidden` and `inert`, so its copies are neither read
//! nor focusable, including any links in the content. A visually hidden copy of the content holds
//! the text alternative and is focusable, so keyboard users can focus it to pause the motion. The
//! pause button is labelled "Pause" and reports `aria-pressed`.

use penoos_ui_reactive::Signal;
use penoos_ui_view::{Renderer, Shared, Slot, add_listener, append_child, set_class, set_style};

/// Seconds for one pass when `speed` is not set.
const DEFAULT_SECONDS: f64 = 12.0;

use crate::util::{bind, bind_attr, el, text_in};

/// The direction in which the content moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarqueeDirection {
    /// The default: content moves toward the end of the line, or up when vertical.
    #[default]
    Forward,
    /// The opposite of [`MarqueeDirection::Forward`].
    Reverse,
}

impl MarqueeDirection {
    fn css(self) -> &'static str {
        match self {
            Self::Forward => "normal",
            Self::Reverse => "reverse",
        }
    }
}

/// The props of [`marquee`].
pub struct MarqueeProps<R: Renderer> {
    content: Slot<R>,
    speed: Option<f64>,
    direction: MarqueeDirection,
    repeats: Option<u32>,
    vertical: bool,
}

impl<R: Renderer> MarqueeProps<R> {
    /// Props for a marquee that scrolls `content`.
    pub fn new(content: Slot<R>) -> Self {
        Self {
            content,
            speed: None,
            direction: MarqueeDirection::default(),
            repeats: None,
            vertical: false,
        }
    }

    /// Sets the seconds for one pass of the content. A value that is not positive and finite is
    /// ignored.
    #[must_use]
    pub fn speed(mut self, seconds: f64) -> Self {
        if seconds.is_finite() && seconds > 0.0 {
            self.speed = Some(seconds);
        }
        self
    }

    /// Sets the direction of motion.
    #[must_use]
    pub fn direction(mut self, direction: MarqueeDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets how many passes to run. A count of zero is raised to one.
    #[must_use]
    pub fn repeats(mut self, count: u32) -> Self {
        self.repeats = Some(count.max(1));
        self
    }

    /// Scrolls the content up the height of the marquee instead of across its width.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
}

/// Builds a marquee that scrolls its content.
pub fn marquee<R: Renderer>(r: &Shared<R>, props: MarqueeProps<R>) -> R::Node {
    let MarqueeProps {
        content,
        speed,
        direction,
        repeats,
        vertical,
    } = props;
    let class = if vertical {
        "penoos-marquee penoos-marquee--vertical"
    } else {
        "penoos-marquee"
    };
    let root = el(r, "div", &[("class", class)]);

    let alternative = el(
        r,
        "span",
        &[
            ("class", "penoos-marquee__text penoos-visually-hidden"),
            ("tabindex", "0"),
        ],
    );
    append_content(r, &alternative, &content);
    append_child(r, &root, &alternative);

    let track = el(
        r,
        "span",
        &[
            ("class", "penoos-marquee__track"),
            ("aria-hidden", "true"),
            ("inert", ""),
        ],
    );
    let seconds = speed.unwrap_or(DEFAULT_SECONDS);
    set_style(r, &track, "animation-duration", &format!("{seconds}s"));
    set_style(r, &track, "animation-direction", direction.css());
    let count = repeats.map_or_else(|| "infinite".to_owned(), |count| count.to_string());
    set_style(r, &track, "animation-iteration-count", &count);
    for _ in 0..2 {
        let item = el(r, "span", &[("class", "penoos-marquee__item")]);
        append_content(r, &item, &content);
        append_child(r, &track, &item);
    }
    append_child(r, &root, &track);

    let user_paused = Signal::new(false);
    let pause = el(
        r,
        "button",
        &[("type", "button"), ("class", "penoos-marquee__pause")],
    );
    text_in(r, &pause, "Pause");
    bind_attr(r, &pause, "aria-pressed", move || {
        Some(if user_paused.get() { "true" } else { "false" }.to_owned())
    });
    bind(r, &root, move |r, node| {
        set_class(r, node, "is-user-paused", user_paused.get());
    });
    add_listener(
        r,
        &pause,
        "click",
        Box::new(move || user_paused.set(!user_paused.get())),
    );
    append_child(r, &root, &pause);

    set_paused_on(r, &root, "mouseenter", true);
    set_paused_on(r, &root, "mouseleave", false);
    set_paused_on(r, &root, "focusin", true);
    set_paused_on(r, &root, "focusout", false);
    root
}

/// Adds one fresh copy of `content` to `parent`. An empty slot adds nothing.
fn append_content<R: Renderer>(r: &Shared<R>, parent: &R::Node, content: &Slot<R>) {
    if let Some(node) = content.render(r) {
        append_child(r, parent, &node);
    }
}

fn set_paused_on<R: Renderer>(r: &Shared<R>, node: &R::Node, event: &str, paused: bool) {
    let (target_r, target) = (Shared::clone(r), node.clone());
    add_listener(
        r,
        node,
        event,
        Box::new(move || set_class(&target_r, &target, "is-paused", paused)),
    );
}

#[cfg(test)]
mod tests {
    use penoos_ui_view::create_text;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_ui_view::{Mounted, mount};

    use super::*;
    use crate::util::has_class_attr;

    fn build() -> Mounted<RecordingRenderer> {
        mount(
            |r| {
                let text = Slot::new(|r| create_text(r, "Breaking news"));
                marquee(r, MarqueeProps::new(text))
            },
            RecordingRenderer::new(),
        )
    }

    fn build_with(
        props: impl FnOnce(MarqueeProps<RecordingRenderer>) -> MarqueeProps<RecordingRenderer> + 'static,
    ) -> Mounted<RecordingRenderer> {
        mount(
            move |r| {
                let text = Slot::new(|r| create_text(r, "Breaking news"));
                marquee(r, props(MarqueeProps::new(text)))
            },
            RecordingRenderer::new(),
        )
    }

    fn parts(m: &Mounted<RecordingRenderer>) -> (RecordedNode, RecordedNode) {
        let r = m.renderer.borrow();
        let children = r.children(m.root);
        (children[0], children[1])
    }

    #[test]
    fn text_alternative_is_focusable_and_not_hidden() {
        let m = build();
        let (alternative, _) = parts(&m);
        let r = m.renderer.borrow();
        assert_eq!(r.text(r.children(alternative)[0]), Some("Breaking news"));
        assert_eq!(r.attr(alternative, "tabindex"), Some("0"));
        assert_eq!(r.attr(alternative, "aria-hidden"), None);
    }

    #[test]
    fn scrolling_track_is_hidden_inert_and_repeats_the_text_for_a_seamless_loop() {
        let m = build();
        let (_, track) = parts(&m);
        let r = m.renderer.borrow();
        assert_eq!(r.attr(track, "aria-hidden"), Some("true"));
        assert_eq!(r.attr(track, "inert"), Some(""));
        let copies = r.children(track);
        assert_eq!(copies.len(), 2);
        for copy in copies {
            assert_eq!(r.text(r.children(*copy)[0]), Some("Breaking news"));
        }
    }

    #[test]
    fn content_can_hold_links_and_other_elements() {
        let m = mount(
            |r| {
                let link = Slot::new(|r| {
                    let a = el(r, "a", &[("href", "/status")]);
                    text_in(r, &a, "Status page");
                    a
                });
                marquee(r, MarqueeProps::new(link))
            },
            RecordingRenderer::new(),
        );
        let (alternative, _) = parts(&m);
        let r = m.renderer.borrow();
        let link = r.children(alternative)[0];
        assert_eq!(r.tag(link), Some("a"));
        assert_eq!(r.attr(link, "href"), Some("/status"));
    }

    fn track_of(m: &Mounted<RecordingRenderer>) -> RecordedNode {
        let r = m.renderer.borrow();
        *r.children(m.root)
            .iter()
            .find(|node| r.attr(**node, "class") == Some("penoos-marquee__track"))
            .expect("the track is a child of the root")
    }

    #[test]
    fn speed_direction_and_repeats_are_set_on_the_track_animation() {
        let m = build_with(|p| p.speed(8.5).direction(MarqueeDirection::Reverse).repeats(3));
        let r = m.renderer.borrow();
        let track = track_of(&m);
        assert_eq!(r.style(track, "animation-duration"), Some("8.5s"));
        assert_eq!(r.style(track, "animation-direction"), Some("reverse"));
        assert_eq!(r.style(track, "animation-iteration-count"), Some("3"));
    }

    #[test]
    fn an_invalid_speed_falls_back_to_the_default_pass_and_repeats_forever() {
        let m = build_with(|p| p.speed(0.0));
        let r = m.renderer.borrow();
        let track = track_of(&m);
        assert_eq!(r.style(track, "animation-duration"), Some("12s"));
        assert_eq!(r.style(track, "animation-direction"), Some("normal"));
        assert_eq!(
            r.style(track, "animation-iteration-count"),
            Some("infinite")
        );
    }

    #[test]
    fn vertical_adds_the_vertical_class() {
        let m = build_with(|p| p.vertical());
        assert!(has_class_attr(
            &m.renderer.borrow(),
            m.root,
            "penoos-marquee--vertical"
        ));
    }

    #[test]
    fn the_pause_button_is_labelled_and_toggles_the_paused_state() {
        let m = build();
        let pause = m.renderer.borrow().children(m.root)[2];
        {
            let r = m.renderer.borrow();
            assert_eq!(r.tag(pause), Some("button"));
            assert_eq!(r.text(r.children(pause)[0]), Some("Pause"));
            assert_eq!(r.attr(pause, "aria-pressed"), Some("false"));
        }
        RecordingRenderer::fire(&m.renderer, pause, "click");
        assert!(m.renderer.borrow().has_class(m.root, "is-user-paused"));
        assert_eq!(
            m.renderer.borrow().attr(pause, "aria-pressed"),
            Some("true")
        );
        RecordingRenderer::fire(&m.renderer, pause, "click");
        assert!(!m.renderer.borrow().has_class(m.root, "is-user-paused"));
    }

    #[test]
    fn pointer_over_the_marquee_pauses_it_and_leaving_resumes() {
        let m = build();
        RecordingRenderer::fire(&m.renderer, m.root, "mouseenter");
        assert!(m.renderer.borrow().has_class(m.root, "is-paused"));
        RecordingRenderer::fire(&m.renderer, m.root, "mouseleave");
        assert!(!m.renderer.borrow().has_class(m.root, "is-paused"));
    }

    #[test]
    fn focus_inside_the_marquee_pauses_it_and_leaving_resumes() {
        let m = build();
        RecordingRenderer::fire(&m.renderer, m.root, "focusin");
        assert!(m.renderer.borrow().has_class(m.root, "is-paused"));
        RecordingRenderer::fire(&m.renderer, m.root, "focusout");
        assert!(!m.renderer.borrow().has_class(m.root, "is-paused"));
    }
}
