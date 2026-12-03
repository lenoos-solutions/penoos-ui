//! Demos for overlay components: command palette, context menu, dialog, dropdown menu, popover,
//! sheet, tooltip. Each one opens from a button, so the reader sees how it is reached.

use penoos_ui_components::{
    ButtonProps, CommandItem, CommandPaletteProps, ContextMenuProps, DialogProps,
    DropdownMenuProps, MenuEntry, MenuItem, SheetProps, SheetSide, button, command_palette,
    context_menu, dialog, dropdown_menu, popover, sheet, tooltip,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Renderer, Shared, Slot};

use super::{group, text_slot, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "command-palette" => {
            let open = Signal::new(false);
            group(
                r,
                vec![variant(
                    r,
                    "Opened from a button",
                    open_button(r, "Open commands", open, |r| {
                        command_palette(
                            r,
                            CommandPaletteProps::new(
                                "commands",
                                vec![
                                    CommandItem::new("Open file").group("File"),
                                    CommandItem::new("Save all").group("File"),
                                    CommandItem::new("Toggle theme").group("View"),
                                ],
                            )
                            .label("Commands")
                            .placeholder("Type a command")
                            .open(Model::new(open)),
                        )
                    }),
                )],
            )
        }
        "context-menu" => group(
            r,
            vec![variant(
                r,
                "Right-click the area",
                context_menu(
                    r,
                    ContextMenuProps::new(
                        "ctx",
                        "Right-click here",
                        vec![
                            MenuEntry::Item(MenuItem::new("Copy")),
                            MenuEntry::Item(MenuItem::new("Paste")),
                        ],
                    ),
                    &text_slot("Right-click here"),
                ),
            )],
        ),
        "dialog" => {
            let open = Signal::new(false);
            group(
                r,
                vec![variant(
                    r,
                    "Opened from a button",
                    open_button(r, "Delete file", open, |r| {
                        dialog(
                            r,
                            DialogProps::new("confirm-delete", "Delete this file?", open),
                            &text_slot("This cannot be undone."),
                        )
                    }),
                )],
            )
        }
        "dropdown-menu" => {
            let hidden = Signal::new(false);
            group(
                r,
                vec![variant(
                    r,
                    "Items, a checkbox, and a separator",
                    dropdown_menu(
                        r,
                        DropdownMenuProps::new(
                            "file-actions",
                            "Actions",
                            vec![
                                MenuEntry::Item(MenuItem::new("Rename")),
                                MenuEntry::Item(
                                    MenuItem::new("Show hidden files").checkbox(Model::new(hidden)),
                                ),
                                MenuEntry::Separator,
                                MenuEntry::Item(MenuItem::new("Delete")),
                            ],
                        ),
                    ),
                )],
            )
        }
        "popover" => {
            let open = Signal::new(false);
            group(
                r,
                vec![variant(
                    r,
                    "Rich panel from a trigger",
                    popover(
                        r,
                        open,
                        &text_slot("Filters"),
                        &text_slot("Filter options go here."),
                    ),
                )],
            )
        }
        "sheet" => {
            let open = Signal::new(false);
            group(
                r,
                vec![variant(
                    r,
                    "Slides in from the right",
                    open_button(r, "Open filters", open, |r| {
                        sheet(
                            r,
                            SheetProps::new("filters", "Filters", open).side(SheetSide::Right),
                            &text_slot("Choose what to show."),
                        )
                    }),
                )],
            )
        }
        "tooltip" => group(
            r,
            vec![variant(
                r,
                "On an icon-only button",
                tooltip(
                    r,
                    "Save the file",
                    &Slot::new(|r| button(r, ButtonProps::new("Save").aria_label("Save"))),
                ),
            )],
        ),
        _ => return None,
    };
    Some(node)
}

/// A button that sets `open`, followed by the overlay built by `overlay`.
fn open_button<R: Renderer>(
    r: &Shared<R>,
    label: &str,
    open: Signal<bool>,
    overlay: impl FnOnce(&Shared<R>) -> R::Node,
) -> R::Node {
    let trigger = button(r, ButtonProps::new(label).on_click(move || open.set(true)));
    let shown = overlay(r);
    group(r, vec![trigger, shown])
}
