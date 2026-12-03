//! Demos for actions: button, toggle group, toolbar.

use penoos_ui_components::{
    ButtonKind, ButtonProps, ButtonSize, ButtonVariant, ToggleGroupProps, ToolbarItem,
    ToolbarProps, button, icon_button, toggle_group, toolbar_with,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Renderer, Shared, Slot, create_text};

use super::{group, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "button" => {
            let icon = Slot::new(|r| create_text(r, "+"));
            let loading = Signal::new(true);
            group(
                r,
                vec![
                    variant(
                        r,
                        "Variants",
                        group(
                            r,
                            vec![
                                button(r, ButtonProps::new("Default")),
                                button(
                                    r,
                                    ButtonProps::new("Outline").variant(ButtonVariant::Outline),
                                ),
                                button(r, ButtonProps::new("Ghost").variant(ButtonVariant::Ghost)),
                                button(
                                    r,
                                    ButtonProps::new("Delete").variant(ButtonVariant::Destructive),
                                ),
                            ],
                        ),
                    ),
                    variant(
                        r,
                        "Sizes",
                        group(
                            r,
                            vec![
                                button(r, ButtonProps::new("Small").size(ButtonSize::Sm)),
                                button(r, ButtonProps::new("Medium").size(ButtonSize::Md)),
                                button(r, ButtonProps::new("Large").size(ButtonSize::Lg)),
                            ],
                        ),
                    ),
                    variant(
                        r,
                        "Loading and submit",
                        group(
                            r,
                            vec![
                                button(
                                    r,
                                    ButtonProps::new("Saving")
                                        .kind(ButtonKind::Submit)
                                        .loading(loading)
                                        .loading_label("Saving changes"),
                                ),
                                icon_button(
                                    r,
                                    ButtonProps::new("Add").aria_label("Add item"),
                                    &icon,
                                ),
                            ],
                        ),
                    ),
                ],
            )
        }
        "toggle-group" => {
            let style = Signal::new("bold".to_string());
            let marks = Signal::new(vec!["bold".to_string()]);
            group(
                r,
                vec![
                    variant(
                        r,
                        "Single choice",
                        toggle_group(
                            r,
                            ToggleGroupProps::single(
                                &["Bold", "Italic", "Underline"],
                                Model::new(style),
                            )
                            .label("Text style"),
                        ),
                    ),
                    variant(
                        r,
                        "Multiple choice, wrapping",
                        toggle_group(
                            r,
                            ToggleGroupProps::multiple(
                                &["Bold", "Italic", "Code", "Link"],
                                Model::new(marks),
                            )
                            .wrap()
                            .label("Marks"),
                        ),
                    ),
                ],
            )
        }
        "toolbar" => group(
            r,
            vec![variant(
                r,
                "Grouped, with a separator",
                toolbar_with(
                    r,
                    ToolbarProps::new(vec![ToolbarItem::new("Bold"), ToolbarItem::new("Italic")])
                        .separator()
                        .group(
                            "Align",
                            vec![
                                ToolbarItem::new("Left"),
                                ToolbarItem::new("Centre"),
                                ToolbarItem::new("Right"),
                            ],
                        )
                        .label("Formatting"),
                ),
            )],
        ),
        _ => return None,
    };
    Some(node)
}
