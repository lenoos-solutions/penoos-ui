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
mod accordion;
mod alert;
#[path = "auto-form.rs"]
mod auto_form;
mod avatar;
mod badge;
#[path = "bottom-navigation.rs"]
mod bottom_navigation;
mod breadcrumb;
mod button;
mod card;
mod carousel;
#[path = "chat-bubble.rs"]
mod chat_bubble;
mod chips;
mod collapsible;
mod combobox;
#[path = "command-palette.rs"]
mod command_palette;
#[path = "context-menu.rs"]
mod context_menu;
#[path = "data-grid.rs"]
mod data_grid;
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
mod field;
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
mod table;
mod tabs;
mod textarea;
mod toast;
mod toggle;
#[path = "toggle-group.rs"]
mod toggle_group;
mod toolbar;
mod tooltip;
mod util;

pub use accordion::{
    accordion, accordion_group, accordion_group_with_disabled, accordion_with_disabled,
    AccordionMode,
};
pub use alert::{alert, alert_auto_dismiss, alert_dismissible, AlertVariant};
pub use auto_form::{auto_form, AutoField, AutoFormProps, RADIO_LIMIT};
pub use avatar::{avatar, avatar_group, AvatarProps, AvatarSize, AvatarStatus};
pub use badge::{badge, badge_count, badge_live, badge_removable, badge_with_icon, BadgeVariant};
pub use bottom_navigation::{bottom_navigation, bottom_navigation_with, BottomNavigationProps};
pub use breadcrumb::{
    breadcrumb, breadcrumb_with, breadcrumb_with_current, BreadcrumbItem, BreadcrumbProps,
};
pub use button::{
    button, icon_button, split_button, ButtonKind, ButtonProps, ButtonSize, ButtonVariant,
};
pub use card::{card, card_with_slots, CardProps};
pub use carousel::{carousel, CarouselProps};
pub use chat_bubble::{
    chat_bubble, group_chat_bubbles, BubbleSide, ChatBubbleProps, MessageStatus,
};
pub use chips::{chips, ChipsProps};
pub use collapsible::{collapsible, collapsible_with, CollapsibleProps};
pub use combobox::{combobox, ComboboxProps};
pub use command_palette::{command_palette, CommandItem, CommandPaletteProps};
pub use context_menu::{context_menu, ContextMenuProps};
pub use data_grid::{data_grid, DataGridProps, RowFeed};
pub use data_table::{data_table, DataColumn, DataTableProps, Sort, SortDirection};
pub use date_picker::{date_picker, DatePickerProps};
pub use dialog::{dialog, DialogProps, DialogStack};
pub use dropdown_menu::{dropdown_menu, DropdownMenuProps, MenuEntry, MenuItem};
pub use dropzone::{dropzone, DroppedFile, DropzoneProps, FileCandidate, Rejection};
pub use empty_state::{empty_state, EmptyStateProps, HeadingLevel};
pub use field::{text_field, InputKind, TextFieldProps};
pub use form::{form, form_with, FormProps};
pub use image::{image_blur, ImageProps};
pub use kbd::{kbd, kbd_keys, platform_keys};
pub use label::{control_id, label, label_required};
pub use marquee::{marquee, MarqueeDirection, MarqueeProps};
pub use menubar::{menubar, MenubarMenu, MenubarProps};
pub use multi_select::{multi_select, MultiSelectProps};
pub use navigation_menu::{navigation_menu, NavLink, NavigationEntry, NavigationMenuProps};
pub use otp_input::{otp_input, OtpInputProps};
pub use pagination::{pagination, pagination_with, PaginationProps};
pub use phone_input::{phone_input, validate_phone, PhoneInputProps};
pub use popover::{popover, popover_closing_outside, popover_modal};
pub use progress::{progress, progress_with, ProgressProps};
pub use radio_group::{radio_group, RadioOption, RadioProps};
pub use rich_prompt::{rich_prompt, RichPromptProps};
pub use scroll_area::{scroll_area, ScrollAreaProps, ScrollAxis};
pub use select::{select, SelectOption, SelectProps};
pub use separator::{separator, separator_with_label, Orientation};
pub use sheet::{sheet, SheetProps, SheetSide};
pub use shimmer::{shimmer, shimmer_group, shimmer_shaped, shimmer_text_lines, ShimmerShape};
pub use skeleton::{
    skeleton, skeleton_circle, skeleton_image, skeleton_sweep, skeleton_text_lines,
};
pub use slider::{range_slider, slider, SliderProps};
pub use spinner::{spinner, spinner_with, spinner_with_timeout, SpinnerProps, SpinnerSize};
pub use stepper::{stepper, stepper_reactive, stepper_with, StepperProps};
pub use table::{table, TableCell, TableProps};
pub use tabs::{tabs, tabs_with, tabs_with_disabled, tabs_with_id, TabsProps};
pub use textarea::{textarea, TextareaProps};
pub use toast::{toast, toast_region, ToastProps, ToastRegionProps, ToastTone};
pub use toggle::{checkbox, checkbox_group, switch, ToggleProps};
pub use toggle_group::{toggle_group, ToggleGroupProps};
pub use toolbar::{toolbar, toolbar_with, ToolbarItem, ToolbarProps};
pub use tooltip::{tooltip, tooltip_with_delays};

/// The component stylesheet.
pub const CSS: &str = include_str!("../css/components.css");
