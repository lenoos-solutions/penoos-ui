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
| `body` | `Slot<R>` (`ChatBubbleProps::body`) | the text | The message content as a slot. It replaces the plain text, so the host can place its own nodes. |
| `status` | `MessageStatus` (`ChatBubbleProps::status`) | none | `Sent`, `Read`, or `Failed`. A short visible label with the full text as its accessible name. |

`group_chat_bubbles(r, messages)` takes a `Vec<ChatBubbleProps>` and returns the conversation in a `penoos-chat-group` wrapper. It shows the author's name only on the first of consecutive messages from the same author.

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
- **Classes:** `penoos-chat-bubble` on the root, `penoos-chat-author` on the name, `penoos-chat-text` on the message, `penoos-chat-time` on the timestamp, `penoos-chat-status` on the status.
- **Status:** the status is a short visible word, such as "Read". Its `aria-label` is the full phrase, such as "Message read", so screen readers do not depend on the short form.
- **Grouping:** `group_chat_bubbles` hides the name on every message after the first in a run from the same author. The article keeps its `aria-label`, so the author is still announced for each message.

## Tests

- `article_is_labelled_with_the_author_and_shows_the_text`
- `side_selects_the_own_or_other_variant`
- `timestamp_is_a_time_element_with_its_datetime`
- `without_a_timestamp_there_is_no_time_element`
- `status_shows_a_short_label_with_the_full_name_for_screen_readers`
- `consecutive_messages_from_one_author_show_the_name_only_once`
- `a_slot_body_replaces_the_plain_text`

## Not yet

None for this component.

## Out of scope

- Rich content, such as attachments, reactions, or code blocks. The text is plain by default. The host provides rich content through the `body` slot, so the bubble does not build those controls itself.
