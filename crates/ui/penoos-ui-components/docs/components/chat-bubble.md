# Chat Bubble

A chat bubble shows one message in a conversation: the author, the text, and optionally a timestamp. Each bubble is an `<article>` labelled with its author, so assistive technology can move from message to message.

## When to use

- A thread of messages between people, or between a person and an assistant.
- A message list where the current user's messages sit on a different side from the others.

Use a `card` or a list item for content that is not a conversation.

## Example

```rust
use penoos_ui_components::{chat_bubble, BubbleSide, ChatBubbleProps};

let incoming = chat_bubble(
    &renderer,
    ChatBubbleProps::new("Ada", "Can you review the draft?")
        .timestamp("2026-11-30T10:15:00Z", "10:15"),
);

let outgoing = chat_bubble(
    &renderer,
    ChatBubbleProps::new("You", "Yes, reading it now.")
        .side(BubbleSide::Own),
);
```

## Props

| Name | Type | Default | Description |
|------|------|---------|-------------|
| `author` | `&str` (in `new`) | required | The sender's name. It is the article's accessible name. |
| `text` | `&str` (in `new`) | required | The message text. |
| `side` | `BubbleSide` | `Other` | Which side of the conversation the bubble sits on. |
| `timestamp` | `(&str, &str)` | none | A machine-readable `datetime` and the visible label, rendered in a `<time>` element. |

## Variants

| `BubbleSide` | Class | Use |
|--------------|-------|-----|
| `Other` (default) | `penoos-chat-bubble--other` | Messages from everyone except the current user. |
| `Own` | `penoos-chat-bubble--own` | Messages from the current user. |

The side is a visual cue. Style the two classes to align the bubble and set its colors.

## Behavior

- **Keyboard:** the bubble has no focusable element. Users move through messages with the screen reader's article navigation or with the reading tools of the page.
- **Pointer and touch:** the component does not respond to input. Put actions, such as reply, in a separate element.
- **Accessibility:** the `<article>` has `aria-label` set to the author. The timestamp is a `<time>` with a `datetime` attribute, so the time is machine-readable as well as visible.
- **Classes:** `penoos-chat-bubble` on the root, `penoos-chat-author` on the name, `penoos-chat-text` on the message, `penoos-chat-time` on the timestamp.

## Tests

- `article_is_labelled_with_the_author_and_shows_the_text`
- `side_selects_the_own_or_other_variant`
- `timestamp_is_a_time_element_with_its_datetime`
- `without_a_timestamp_there_is_no_time_element`

## Not yet

- Message status, such as sent, read, or failed.
- Grouping consecutive messages from the same author under one name.
- Rich content, such as attachments, reactions, or code blocks. The text is plain.
