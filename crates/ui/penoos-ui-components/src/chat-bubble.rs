//! Chat bubble: one message in a conversation, labelled with its author.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `author` | required | The sender's name. It is the article's accessible name. |
//! | `text` | required | The message text. |
//! | `side` | `Other` | `Own` for the current user's messages, `Other` for everyone else. |
//! | `timestamp` | none | `(datetime, label)`: a machine-readable `datetime` and the visible text, in a `<time>`. |
//!
//! Accessibility: an `<article>` labelled with its author, so each message is a unit that
//! assistive technology can step through. The side is a visual cue only, so the author name
//! carries the meaning.

use penoos_view::{append_child, Renderer, Shared};

use crate::util::{classes, el, text_in};

/// Which side of the conversation a bubble sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BubbleSide {
    /// A message from the current user.
    Own,
    /// A message from someone else.
    #[default]
    Other,
}

impl BubbleSide {
    fn class(self) -> &'static str {
        match self {
            Self::Own => "penoos-chat-bubble--own",
            Self::Other => "penoos-chat-bubble--other",
        }
    }
}

/// The props of [`chat_bubble`].
pub struct ChatBubbleProps {
    author: String,
    text: String,
    side: BubbleSide,
    timestamp: Option<(String, String)>,
}

impl ChatBubbleProps {
    /// Props for a message from `author` with `text`.
    pub fn new(author: &str, text: &str) -> Self {
        Self {
            author: author.to_owned(),
            text: text.to_owned(),
            side: BubbleSide::default(),
            timestamp: None,
        }
    }

    /// Sets the side of the conversation.
    #[must_use]
    pub fn side(mut self, side: BubbleSide) -> Self {
        self.side = side;
        self
    }

    /// Adds a timestamp: a machine-readable `datetime` and the visible `label`.
    #[must_use]
    pub fn timestamp(mut self, datetime: &str, label: &str) -> Self {
        self.timestamp = Some((datetime.to_owned(), label.to_owned()));
        self
    }
}

/// Builds a chat bubble.
pub fn chat_bubble<R: Renderer>(r: &Shared<R>, props: ChatBubbleProps) -> R::Node {
    let ChatBubbleProps {
        author,
        text,
        side,
        timestamp,
    } = props;
    let class = classes(["penoos-chat-bubble", side.class()]);
    let root = el(r, "article", &[("class", &class), ("aria-label", &author)]);

    let name = el(r, "strong", &[("class", "penoos-chat-author")]);
    text_in(r, &name, &author);
    append_child(r, &root, &name);

    let body = el(r, "p", &[("class", "penoos-chat-text")]);
    text_in(r, &body, &text);
    append_child(r, &root, &body);

    if let Some((datetime, label)) = &timestamp {
        let time = el(
            r,
            "time",
            &[("class", "penoos-chat-time"), ("datetime", datetime)],
        );
        text_in(r, &time, label);
        append_child(r, &root, &time);
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_view::mount;
    use penoos_view::testing::{RecordedNode, RecordingRenderer};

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

    fn has_class(r: &RecordingRenderer, node: RecordedNode, class: &str) -> bool {
        r.attr(node, "class")
            .is_some_and(|list| list.split_whitespace().any(|name| name == class))
    }

    #[test]
    fn article_is_labelled_with_the_author_and_shows_the_text() {
        let m = mount(
            |r| chat_bubble(r, ChatBubbleProps::new("Ada", "Hello")),
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        assert_eq!(r.tag(m.root), Some("article"));
        assert_eq!(r.attr(m.root, "aria-label"), Some("Ada"));
        assert_eq!(text(&r, m.root), "AdaHello");
    }

    #[test]
    fn side_selects_the_own_or_other_variant() {
        let own = mount(
            |r| chat_bubble(r, ChatBubbleProps::new("Me", "Hi").side(BubbleSide::Own)),
            RecordingRenderer::new(),
        );
        assert!(has_class(
            &own.renderer.borrow(),
            own.root,
            "penoos-chat-bubble--own"
        ));
        let other = mount(
            |r| chat_bubble(r, ChatBubbleProps::new("Ada", "Hi")),
            RecordingRenderer::new(),
        );
        assert!(has_class(
            &other.renderer.borrow(),
            other.root,
            "penoos-chat-bubble--other"
        ));
    }

    #[test]
    fn timestamp_is_a_time_element_with_its_datetime() {
        let m = mount(
            |r| {
                let props =
                    ChatBubbleProps::new("Ada", "Hi").timestamp("2026-11-30T10:00:00Z", "10:00");
                chat_bubble(r, props)
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let time = r.children(m.root)[2];
        assert_eq!(r.tag(time), Some("time"));
        assert_eq!(r.attr(time, "datetime"), Some("2026-11-30T10:00:00Z"));
        assert_eq!(text(&r, time), "10:00");
    }

    #[test]
    fn without_a_timestamp_there_is_no_time_element() {
        let m = mount(
            |r| chat_bubble(r, ChatBubbleProps::new("Ada", "Hi")),
            RecordingRenderer::new(),
        );
        assert_eq!(m.renderer.borrow().children(m.root).len(), 2);
    }
}
