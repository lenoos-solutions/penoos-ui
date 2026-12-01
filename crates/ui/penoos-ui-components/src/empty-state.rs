//! Empty State: a message for a view with no content, with an optional action.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `title` | required | The heading that names the empty view. |
//! | `description` | required | Says why the view is empty and what to do next. |
//! | `heading_level` | `H2` | `H1` to `H6`, so the heading fits the page outline. |
//! | `icon` | none | A slot for a decorative icon, shown above the title. It is hidden from assistive technology. |
//! | `action` | none | A slot for a button or link, shown after the description. |
//! | `live` | none | A `Signal<bool>`. Each change of the signal re-announces the title and the description. |
//!
//! Accessibility: the wrapper has `role="status"`, so assistive technology announces the message
//! when it appears. The heading is a real heading at the configured level.

use penoos_reactive::{effect, Signal};
use penoos_view::{append_child, create_text, set_text, Renderer, Shared, Slot};

use crate::util::{el, text_in};

/// The level of the title heading.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeadingLevel {
    /// `<h1>`.
    H1,
    /// `<h2>`.
    #[default]
    H2,
    /// `<h3>`.
    H3,
    /// `<h4>`.
    H4,
    /// `<h5>`.
    H5,
    /// `<h6>`.
    H6,
}

impl HeadingLevel {
    fn tag(self) -> &'static str {
        match self {
            Self::H1 => "h1",
            Self::H2 => "h2",
            Self::H3 => "h3",
            Self::H4 => "h4",
            Self::H5 => "h5",
            Self::H6 => "h6",
        }
    }
}

/// The props of [`empty_state`].
pub struct EmptyStateProps<R: Renderer> {
    title: String,
    description: String,
    heading: HeadingLevel,
    icon: Option<Slot<R>>,
    action: Option<Slot<R>>,
    live: Option<Signal<bool>>,
}

impl<R: Renderer> EmptyStateProps<R> {
    /// Props for an empty state with a `title` and a `description`.
    pub fn new(title: &str, description: &str) -> Self {
        Self {
            title: title.to_owned(),
            description: description.to_owned(),
            heading: HeadingLevel::default(),
            icon: None,
            action: None,
            live: None,
        }
    }

    /// Sets the heading level.
    #[must_use]
    pub fn heading_level(mut self, heading: HeadingLevel) -> Self {
        self.heading = heading;
        self
    }

    /// Sets a decorative icon rendered above the title. It is hidden from assistive technology.
    #[must_use]
    pub fn icon(mut self, icon: Slot<R>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the action rendered after the description, such as a button.
    #[must_use]
    pub fn action(mut self, action: Slot<R>) -> Self {
        self.action = Some(action);
        self
    }

    /// Re-announces the title and description each time `live` changes. A message is announced
    /// when it is inserted, so a view whose content changes while it stays on screen needs this.
    #[must_use]
    pub fn live(mut self, live: Signal<bool>) -> Self {
        self.live = Some(live);
        self
    }
}

/// Builds an empty state.
pub fn empty_state<R: Renderer>(r: &Shared<R>, props: EmptyStateProps<R>) -> R::Node {
    let EmptyStateProps {
        title,
        description,
        heading,
        icon,
        action,
        live,
    } = props;
    let announcement = format!("{title}. {description}");
    let root = el(
        r,
        "div",
        &[("role", "status"), ("class", "penoos-empty-state")],
    );
    if let Some(icon) = icon {
        if let Some(node) = icon.render(r) {
            let wrapper = el(
                r,
                "span",
                &[("class", "penoos-empty-icon"), ("aria-hidden", "true")],
            );
            append_child(r, &wrapper, &node);
            append_child(r, &root, &wrapper);
        }
    }
    let title_node = el(r, heading.tag(), &[("class", "penoos-empty-title")]);
    text_in(r, &title_node, &title);
    append_child(r, &root, &title_node);

    let text = el(r, "p", &[("class", "penoos-empty-description")]);
    text_in(r, &text, &description);
    append_child(r, &root, &text);

    if let Some(action) = action {
        if let Some(node) = action.render(r) {
            append_child(r, &root, &node);
        }
    }
    if let Some(live) = live {
        let region = el(
            r,
            "div",
            &[("class", "penoos-visually-hidden"), ("aria-live", "polite")],
        );
        let text = create_text(r, "");
        append_child(r, &region, &text);
        append_child(r, &root, &region);
        let (handle, node) = (Shared::clone(r), text);
        // The first run is the insertion, which the wrapper already announces.
        let mut first = true;
        // Alternating a zero-width space makes a repeated message a change, so it is read again.
        let mut flip = false;
        effect(move || {
            live.get();
            if std::mem::replace(&mut first, false) {
                return;
            }
            flip = !flip;
            let suffix = if flip { "\u{200B}" } else { "" };
            set_text(&handle, &node, &format!("{announcement}{suffix}"));
        });
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::has_class_attr;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};
    use penoos_view::{create_text, mount, Mounted};

    fn text(r: &RecordingRenderer, node: RecordedNode) -> String {
        let mut out = String::new();
        if let Some(t) = r.text(node) {
            out.push_str(t);
        }
        for child in r.children(node) {
            out.push_str(&text(r, *child));
        }
        out
    }

    #[test]
    fn title_and_description_are_announced_in_a_status_region() {
        let m = mount(
            |r| empty_state(r, EmptyStateProps::new("Nothing", "Try again")),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.attr(m.root, "role"), Some("status"));
        assert_eq!(text(&r, m.root), "NothingTry again");
    }

    #[test]
    fn heading_level_is_configurable() {
        let m = mount(
            |r| {
                let props =
                    EmptyStateProps::new("Nothing", "Try again").heading_level(HeadingLevel::H4);
                empty_state(r, props)
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.tag(r.children(m.root)[0]), Some("h4"));
    }

    #[test]
    fn action_slot_renders_after_the_description() {
        let m = mount(
            |r| {
                let props = EmptyStateProps::new("Nothing", "Try again")
                    .action(Slot::new(|r| create_text(r, "Add item")));
                empty_state(r, props)
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let children = r.children(m.root);
        assert_eq!(children.len(), 3);
        assert_eq!(text(&r, children[2]), "Add item");
    }

    #[test]
    fn icon_slot_renders_first_and_is_hidden_from_assistive_technology() {
        let m = mount(
            |r| {
                let props = EmptyStateProps::new("Nothing", "Try again")
                    .icon(Slot::new(|r| create_text(r, "∅")));
                empty_state(r, props)
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let icon = r.children(m.root)[0];
        assert!(has_class_attr(&r, icon, "penoos-empty-icon"));
        assert_eq!(r.attr(icon, "aria-hidden"), Some("true"));
        assert_eq!(r.tag(r.children(m.root)[1]), Some("h2"));
    }

    #[test]
    fn each_change_of_the_live_signal_repeats_the_announcement_but_insertion_does_not() {
        use penoos_reactive::Signal;

        let live = Signal::new(false);
        let m = mount(
            move |r| empty_state(r, EmptyStateProps::new("Nothing", "Try again").live(live)),
            RecordingRenderer::new(),
        );
        let region = *m.renderer.borrow().children(m.root).last().unwrap();
        let said = |m: &Mounted<RecordingRenderer>| {
            let r = m.renderer.borrow();
            r.text(r.children(region)[0]).unwrap_or_default().to_owned()
        };
        assert_eq!(
            m.renderer.borrow().attr(region, "aria-live"),
            Some("polite")
        );
        assert_eq!(said(&m), "");
        live.set(true);
        let first = said(&m);
        assert!(first.starts_with("Nothing. Try again"), "{first:?}");
        live.set(false);
        let second = said(&m);
        assert_ne!(
            first, second,
            "the same message is changed so it is read again"
        );
        assert!(second.starts_with("Nothing. Try again"));
    }
}
