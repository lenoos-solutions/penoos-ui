//! Chat bubble: one message in a conversation, labelled with its author.
//!
//! | Prop | Default | Notes |
//! |------|---------|-------|
//! | `author` | required | The sender's name. It is the article's accessible name. |
//! | `text` | required | The message text. |
//! | `side` | `Other` | `Own` for the current user's messages, `Other` for everyone else. |
//! | `timestamp` | none | `(datetime, label)`: a machine-readable `datetime` and the visible text, in a `<time>`. |
//! | `status` | none | A [`MessageStatus`]: a short visible status, such as "Read", labelled in full for screen readers. |
//! | `body` | the `text` | A [`Slot`] for the message content. It replaces the plain text, so the host can place its own nodes. |
//!
//! [`group_chat_bubbles`] lays out a conversation and shows the author's name only on the first of
//! consecutive messages from the same author.
//!
//! Attachments, reactions, and code blocks are not built in. The host provides them through the
//! `body` slot.
//!
//! Accessibility: an `<article>` labelled with its author, so each message is a unit that
//! assistive technology can step through. The side is a visual cue only, so the author name
//! carries the meaning.

use penoos_ui_view::{Renderer, Shared, Slot, append_child, create_text, set_attribute};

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

/// The delivery state of a message a user sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageStatus {
    /// Sent to the server, not yet read.
    Sent,
    /// Read by the recipient.
    Read,
    /// Not delivered.
    Failed,
}

impl MessageStatus {
    /// The short text shown on screen.
    fn visible(self) -> &'static str {
        match self {
            Self::Sent => "Sent",
            Self::Read => "Read",
            Self::Failed => "Failed",
        }
    }

    /// The full text read by screen readers.
    fn spoken(self) -> &'static str {
        match self {
            Self::Sent => "Message sent",
            Self::Read => "Message read",
            Self::Failed => "Message failed to send",
        }
    }
}

/// The props of [`chat_bubble`].
pub struct ChatBubbleProps<R: Renderer> {
    author: String,
    body: Slot<R>,
    side: BubbleSide,
    timestamp: Option<(String, String)>,
    status: Option<MessageStatus>,
    show_author: bool,
}

impl<R: Renderer> ChatBubbleProps<R> {
    /// Props for a message from `author` with plain `text`.
    pub fn new(author: &str, text: &str) -> Self {
        let text = text.to_owned();
        Self {
            author: author.to_owned(),
            body: Slot::new(move |r| create_text(r, &text)),
            side: BubbleSide::default(),
            timestamp: None,
            status: None,
            show_author: true,
        }
    }

    /// Replaces the plain text with a slot, for content the host builds.
    #[must_use]
    pub fn body(mut self, body: Slot<R>) -> Self {
        self.body = body;
        self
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

    /// Shows the delivery state of the message.
    #[must_use]
    pub fn status(mut self, status: MessageStatus) -> Self {
        self.status = Some(status);
        self
    }
}

/// Builds a conversation: each message is a bubble, and the author's name is shown only on the
/// first of consecutive messages from the same author.
pub fn group_chat_bubbles<R: Renderer>(
    r: &Shared<R>,
    messages: Vec<ChatBubbleProps<R>>,
) -> R::Node {
    let list = el(r, "div", &[("class", "penoos-chat-group")]);
    let mut previous: Option<String> = None;
    for mut message in messages {
        message.show_author = previous.as_deref() != Some(message.author.as_str());
        previous = Some(message.author.clone());
        append_child(r, &list, &chat_bubble(r, message));
    }
    list
}

/// Builds a chat bubble.
pub fn chat_bubble<R: Renderer>(r: &Shared<R>, props: ChatBubbleProps<R>) -> R::Node {
    let ChatBubbleProps {
        author,
        body,
        side,
        timestamp,
        status,
        show_author,
    } = props;
    let class = classes(["penoos-chat-bubble", side.class()]);
    let root = el(r, "article", &[("class", &class), ("aria-label", &author)]);

    let name = el(r, "strong", &[("class", "penoos-chat-author")]);
    text_in(r, &name, &author);
    if !show_author {
        set_attribute(r, &name, "hidden", "");
    }
    append_child(r, &root, &name);

    let text = el(r, "p", &[("class", "penoos-chat-text")]);
    if let Some(node) = body.render(r) {
        append_child(r, &text, &node);
    }
    append_child(r, &root, &text);

    if let Some((datetime, label)) = &timestamp {
        let time = el(
            r,
            "time",
            &[("class", "penoos-chat-time"), ("datetime", datetime)],
        );
        text_in(r, &time, label);
        append_child(r, &root, &time);
    }
    if let Some(status) = status {
        let mark = el(
            r,
            "span",
            &[
                ("class", "penoos-chat-status"),
                ("aria-label", status.spoken()),
            ],
        );
        text_in(r, &mark, status.visible());
        append_child(r, &root, &mark);
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_view::mount;
    use penoos_ui_view::testing::{RecordedNode, RecordingRenderer};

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

    #[test]
    fn status_shows_a_short_label_with_the_full_name_for_screen_readers() {
        let m = mount(
            |r| {
                chat_bubble(
                    r,
                    ChatBubbleProps::new("Me", "Hi").status(MessageStatus::Read),
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let mark = r.children(m.root)[2];
        assert_eq!(r.text(r.children(mark)[0]), Some("Read"));
        assert_eq!(r.attr(mark, "aria-label"), Some("Message read"));
    }

    #[test]
    fn consecutive_messages_from_one_author_show_the_name_only_once() {
        let m = mount(
            |r| {
                group_chat_bubbles(
                    r,
                    vec![
                        ChatBubbleProps::new("Ada", "One"),
                        ChatBubbleProps::new("Ada", "Two"),
                        ChatBubbleProps::new("Bo", "Three"),
                        ChatBubbleProps::new("Ada", "Four"),
                    ],
                )
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let names: Vec<bool> = r
            .children(m.root)
            .iter()
            .map(|bubble| {
                let name = r.children(*bubble)[0];
                r.attr(name, "hidden").is_none()
            })
            .collect();
        assert_eq!(names, [true, false, true, true]);
        assert_eq!(r.attr(r.children(m.root)[1], "aria-label"), Some("Ada"));
    }

    #[test]
    fn a_slot_body_replaces_the_plain_text() {
        let m = mount(
            |r| {
                let body = Slot::new(|r| {
                    let code = penoos_ui_view::create_element(r, "code");
                    text_in(r, &code, "let x = 1;");
                    code
                });
                chat_bubble(r, ChatBubbleProps::new("Ada", "ignored").body(body))
            },
            RecordingRenderer::new(),
        );
        let r = m.renderer.borrow();
        let text_node = r.children(m.root)[1];
        let code = r.children(text_node)[0];
        assert_eq!(r.tag(code), Some("code"));
    }
}
