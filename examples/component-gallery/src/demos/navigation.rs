//! Demos for navigation components: bottom navigation, breadcrumb, menubar, navigation menu,
//! pagination, stepper, tabs.

use penoos_ui_components::{
    BottomNavigationProps, MenuEntry, MenuItem, MenubarMenu, MenubarProps, NavLink,
    NavigationEntry, NavigationMenuProps, PaginationProps, StepperProps, bottom_navigation_with,
    breadcrumb, breadcrumb_with_current, menubar, navigation_menu, pagination_with, stepper_with,
    tabs, tabs_with_disabled,
};
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Renderer, Shared};

use super::{group, text_slot, variant};

pub(super) fn render<R: Renderer>(id: &str, r: &Shared<R>) -> Option<R::Node> {
    let node = match id {
        "bottom-navigation" => {
            let active = Signal::new(0_usize);
            group(
                r,
                vec![variant(
                    r,
                    "Three destinations, one with a badge",
                    bottom_navigation_with(
                        r,
                        BottomNavigationProps::new(
                            Model::new(active),
                            &["Home", "Search", "Inbox"],
                        )
                        .badge(2, 4),
                    ),
                )],
            )
        }
        "breadcrumb" => group(
            r,
            vec![
                variant(
                    r,
                    "Current page last",
                    breadcrumb(r, &["Home", "Docs", "Button"]),
                ),
                variant(
                    r,
                    "With an explicit current level",
                    breadcrumb_with_current(r, &["Home", "Docs", "Button"], 1),
                ),
            ],
        ),
        "menubar" => group(
            r,
            vec![variant(
                r,
                "Application menu",
                menubar(
                    r,
                    MenubarProps::new(
                        "app-menu",
                        vec![
                            MenubarMenu::new(
                                "File",
                                vec![
                                    MenuEntry::Item(MenuItem::new("New")),
                                    MenuEntry::Separator,
                                    MenuEntry::Item(MenuItem::new("Exit")),
                                ],
                            ),
                            MenubarMenu::new("Edit", vec![MenuEntry::Item(MenuItem::new("Undo"))]),
                        ],
                    ),
                ),
            )],
        ),
        "navigation-menu" => group(
            r,
            vec![variant(
                r,
                "Links and a panel of links",
                navigation_menu(
                    r,
                    NavigationMenuProps::new(
                        "site-nav",
                        vec![
                            NavigationEntry::link("Home", "/"),
                            NavigationEntry::panel(
                                "Products",
                                vec![
                                    NavLink::new("Phones", "/phones"),
                                    NavLink::new("Laptops", "/laptops"),
                                ],
                            ),
                        ],
                    ),
                ),
            )],
        ),
        "pagination" => {
            let page = Signal::new(1_usize);
            group(
                r,
                vec![variant(
                    r,
                    "Jump to a page",
                    pagination_with(r, PaginationProps::new(Model::new(page), 240).jump_input()),
                )],
            )
        }
        "stepper" => group(
            r,
            vec![
                variant(
                    r,
                    "Horizontal, second step active",
                    stepper_with(
                        r,
                        StepperProps::new(&["Cart", "Address", "Pay"], Signal::new(1)),
                    ),
                ),
                variant(
                    r,
                    "Vertical, with an error on step two",
                    stepper_with(
                        r,
                        StepperProps::new(&["Account", "Profile", "Done"], Signal::new(2))
                            .vertical()
                            .error(1, "Add a name"),
                    ),
                ),
            ],
        ),
        "tabs" => {
            let active = Signal::new(0_usize);
            let settings = Signal::new(0_usize);
            group(
                r,
                vec![
                    variant(
                        r,
                        "Tabs with panels",
                        tabs(
                            r,
                            Model::new(active),
                            &["Overview", "Activity"],
                            &[text_slot("Overview panel."), text_slot("Activity panel.")],
                        ),
                    ),
                    variant(
                        r,
                        "Disabled tab",
                        tabs_with_disabled(
                            r,
                            "settings",
                            Model::new(settings),
                            &["General", "Billing", "Legacy"],
                            &[false, false, true],
                            &[
                                text_slot("General."),
                                text_slot("Billing."),
                                text_slot("Legacy."),
                            ],
                        ),
                    ),
                ],
            )
        }
        _ => return None,
    };
    Some(node)
}
