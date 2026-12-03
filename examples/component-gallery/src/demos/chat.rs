//! Demos for chat components: chat bubble, rich prompt.

use penoos_ui_components::{
    BubbleSide, ChatBubbleProps, MessageStatus, RichPromptProps, chat_bubble, group_chat_bubbles,
    rich_prompt,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Renderer, Shared};

use super::{group, text_slot, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "chat-bubble" => group(
            r,
            vec![
                variant(
                    r,
                    "Incoming and outgoing, with status",
                    group_chat_bubbles(
                        r,
                        vec![
                            ChatBubbleProps::new("Ada", "Are the release notes ready?")
                                .side(BubbleSide::Other)
                                .timestamp("2026-12-04T10:00", "10:00"),
                            ChatBubbleProps::new("You", "Yes, the draft is in review.")
                                .side(BubbleSide::Own)
                                .status(MessageStatus::Read)
                                .timestamp("2026-12-04T10:02", "10:02"),
                            ChatBubbleProps::new("You", "Sending the final version now.")
                                .side(BubbleSide::Own)
                                .status(MessageStatus::Failed),
                        ],
                    ),
                ),
                variant(
                    r,
                    "With a custom body",
                    chat_bubble(
                        r,
                        ChatBubbleProps::new("Bot", "")
                            .side(BubbleSide::Other)
                            .body(text_slot("Here is a list:")),
                    ),
                ),
            ],
        ),
        "rich-prompt" => {
            let message = Signal::new(String::new());
            group(
                r,
                vec![variant(
                    r,
                    "Enter submits, with a length limit",
                    rich_prompt(
                        r,
                        RichPromptProps::new("Message", Model::new(message))
                            .max_length(280)
                            .on_submit(|_| {}),
                    ),
                )],
            )
        }
        _ => return None,
    };
    Some(node)
}
