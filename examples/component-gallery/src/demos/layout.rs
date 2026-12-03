//! Demos for layout components: accordion, card, collapsible, scroll area, separator.

use penoos_ui_components::{
    AccordionMode, CardProps, Orientation, ScrollAreaProps, ScrollAxis, accordion, accordion_group,
    card, card_with_slots, collapsible, scroll_area, separator, separator_with_label,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Renderer, Shared, Slot};

use super::{group, text_slot, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "accordion" => {
            let open = Signal::new(vec![0_usize]);
            group(
                r,
                vec![
                    variant(
                        r,
                        "One section open at a time",
                        accordion_group(
                            r,
                            AccordionMode::Single,
                            Model::new(open),
                            &["Shipping", "Returns"],
                            &[
                                text_slot("Ships in two days."),
                                text_slot("Returns within 30 days."),
                            ],
                        ),
                    ),
                    variant(
                        r,
                        "Single section",
                        accordion(r, "Details", &text_slot("A plain section.")),
                    ),
                ],
            )
        }
        "card" => group(
            r,
            vec![
                variant(
                    r,
                    "Title, description, and link",
                    card(
                        r,
                        CardProps::new("card-docs")
                            .title("Read the docs")
                            .description("Guides, references, and examples.")
                            .href("#card-docs"),
                        &text_slot("Linked card body."),
                    ),
                ),
                variant(
                    r,
                    "With media and footer slots",
                    card_with_slots(
                        r,
                        CardProps::new("card-slots").title("Release notes"),
                        &text_slot("[media]"),
                        &text_slot("Version 0.1.47 is available."),
                        &text_slot("Updated today"),
                    ),
                ),
            ],
        ),
        "collapsible" => {
            let open = Signal::new(false);
            group(
                r,
                vec![variant(
                    r,
                    "Closed by default",
                    collapsible(
                        r,
                        Model::new(open),
                        "Advanced options",
                        &text_slot("Hidden until opened."),
                    ),
                )],
            )
        }
        "scroll-area" => group(
            r,
            vec![variant(
                r,
                "Vertical, fixed height",
                scroll_area(
                    r,
                    ScrollAreaProps::new()
                        .label("Event log")
                        .axis(ScrollAxis::Vertical)
                        .max_size(120),
                    &Slot::new(|r| {
                        group(
                            r,
                            (1..=12)
                                .map(|n| penoos_ui_view::create_text(r, &format!("Event {n}")))
                                .collect(),
                        )
                    }),
                ),
            )],
        ),
        "separator" => group(
            r,
            vec![
                variant(
                    r,
                    "Horizontal",
                    separator(r, Orientation::Horizontal, false),
                ),
                variant(r, "With a label", separator_with_label(r, "or")),
                variant(
                    r,
                    "Vertical, decorative",
                    separator(r, Orientation::Vertical, true),
                ),
            ],
        ),
        _ => return None,
    };
    Some(node)
}
