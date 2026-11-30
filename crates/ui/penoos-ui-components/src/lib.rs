//! Accessible UI components for Penoos UI (doc 07 §4, P0).
//!
//! Each component is a function generic over the renderer, so the same code builds on the
//! server, in the browser, and in tests. Props are typed structs with builders, enums for
//! variants, and reactive props (`Signal`) where a value changes while the page is open.
//!
//! | Component | Function | Role or element |
//! |-----------|----------|-----------------|
//! | Button | [`button`] | `<button>` |
//! | Text field | [`text_field`] | `<label>` + `<input>` + help and error text |
//! | Checkbox, Switch | [`checkbox`], [`switch`] | `role="checkbox"`, `role="switch"` |
//! | Card | [`card`] | `<section>` with a heading |
//! | Badge | [`badge`] | `<span>` |
//! | Alert | [`alert`] | `role="alert"` or `role="status"` |
//! | Separator | [`separator`] | `role="separator"` or `role="none"` |
//! | Spinner | [`spinner`] | `role="status"` |
//! | Progress | [`progress`] | `role="progressbar"` |
//! | Skeleton | [`skeleton`] | `aria-hidden` placeholder |
//!
//! The stylesheet is [`CSS`]. It uses only semantic tokens from `penoos-ui-tokens`, logical
//! properties (so right-to-left works), `:focus-visible` rings, and respects reduced motion and
//! forced colors. Load it after the token stylesheet.
//!
//! Styling paths: the pure CSS path is complete. The Tailwind path is not supported yet: the
//! components emit `penoos-*` classes only.
#![allow(missing_docs)]

mod button;
mod display;
mod field;
mod toggle;
mod util;

pub use button::{button, ButtonKind, ButtonProps, ButtonSize, ButtonVariant};
pub use field::{text_field, InputKind, TextFieldProps};
pub use util::classes;

/// The component stylesheet.
pub const CSS: &str = include_str!("../css/components.css");

mod catalog_impl;
mod p0_impl;

mod accordion;
mod alert;
mod avatar;
mod badge;
#[path = "bottom-navigation.rs"]
mod bottom_navigation;
mod breadcrumb;
mod card;
mod carousel;
#[path = "chat-bubble.rs"]
mod chat_bubble;
mod checkbox;
mod chips;
mod collapsible;
mod combobox;
#[path = "command-palette.rs"]
mod command_palette;
#[path = "context-menu.rs"]
mod context_menu;
#[path = "data-table.rs"]
mod data_table;
#[path = "date-picker.rs"]
mod date_picker;
mod dialog;
#[path = "dropdown-menu.rs"]
mod dropdown_menu;
mod dropzone;
#[path = "empty-state.rs"]
mod empty_state;
mod form;
mod image;
mod kbd;
mod label;
mod marquee;
mod menubar;
#[path = "multi-select.rs"]
mod multi_select;
#[path = "navigation-menu.rs"]
mod navigation_menu;
#[path = "otp-input.rs"]
mod otp_input;
mod pagination;
#[path = "phone-input.rs"]
mod phone_input;
mod popover;
mod progress;
#[path = "radio-group.rs"]
mod radio_group;
#[path = "rich-prompt.rs"]
mod rich_prompt;
#[path = "scroll-area.rs"]
mod scroll_area;
mod select;
mod separator;
mod sheet;
mod shimmer;
mod skeleton;
mod slider;
mod spinner;
mod stepper;
mod switch;
mod table;
mod tabs;
mod textarea;
mod toast;
#[path = "toggle-group.rs"]
mod toggle_group;
mod toolbar;
mod tooltip;

pub use accordion::accordion;
pub use alert::{alert, AlertVariant};
pub use avatar::{avatar, AvatarProps};
pub use badge::{badge, BadgeVariant};
pub use bottom_navigation::bottom_navigation;
pub use breadcrumb::breadcrumb;
pub use card::{card, CardProps};
pub use carousel::carousel;
pub use chat_bubble::chat_bubble;
pub use checkbox::checkbox;
pub use chips::chips;
pub use collapsible::collapsible;
pub use combobox::combobox;
pub use command_palette::command_palette;
pub use context_menu::context_menu;
pub use data_table::data_table;
pub use date_picker::date_picker;
pub use dialog::{dialog, DialogProps};
pub use dropdown_menu::dropdown_menu;
pub use dropzone::dropzone;
pub use empty_state::empty_state;
pub use form::form;
pub use image::image_blur;
pub use kbd::kbd;
pub use label::label;
pub use marquee::marquee;
pub use menubar::menubar;
pub use multi_select::multi_select;
pub use navigation_menu::navigation_menu;
pub use otp_input::otp_input;
pub use pagination::pagination;
pub use phone_input::phone_input;
pub use popover::popover;
pub use progress::progress;
pub use radio_group::{radio_group, RadioOption, RadioProps};
pub use rich_prompt::rich_prompt;
pub use scroll_area::scroll_area;
pub use select::{select, SelectProps};
pub use separator::{separator, Orientation};
pub use sheet::sheet;
pub use shimmer::shimmer;
pub use skeleton::skeleton;
pub use slider::slider;
pub use spinner::spinner;
pub use stepper::stepper;
pub use switch::switch;
pub use table::{table, TableProps};
pub use tabs::tabs;
pub use textarea::{textarea, TextareaProps};
pub use toast::{toast, ToastTone};
pub use toggle::ToggleProps;
pub use toggle_group::toggle_group;
pub use toolbar::toolbar;
pub use tooltip::tooltip;
