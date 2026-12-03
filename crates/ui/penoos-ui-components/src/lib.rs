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
//! components emit `penoos-ui-*` classes only.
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
    AccordionMode, accordion, accordion_group, accordion_group_with_disabled,
    accordion_with_disabled,
};
pub use alert::{AlertVariant, alert, alert_auto_dismiss, alert_dismissible};
pub use auto_form::{AutoField, AutoFormProps, RADIO_LIMIT, auto_form};
pub use avatar::{AvatarProps, AvatarSize, AvatarStatus, avatar, avatar_group};
pub use badge::{BadgeVariant, badge, badge_count, badge_live, badge_removable, badge_with_icon};
pub use bottom_navigation::{BottomNavigationProps, bottom_navigation, bottom_navigation_with};
pub use breadcrumb::{
    BreadcrumbItem, BreadcrumbProps, breadcrumb, breadcrumb_with, breadcrumb_with_current,
};
pub use button::{
    ButtonKind, ButtonProps, ButtonSize, ButtonVariant, button, icon_button, split_button,
};
pub use card::{CardProps, card, card_with_slots};
pub use carousel::{CarouselProps, carousel};
pub use chat_bubble::{
    BubbleSide, ChatBubbleProps, MessageStatus, chat_bubble, group_chat_bubbles,
};
pub use chips::{ChipsProps, chips};
pub use collapsible::{CollapsibleProps, collapsible, collapsible_with};
pub use combobox::{ComboboxProps, combobox};
pub use command_palette::{CommandItem, CommandPaletteProps, command_palette};
pub use context_menu::{ContextMenuProps, context_menu};
pub use data_grid::{DataGridProps, RowFeed, data_grid};
pub use data_table::{DataColumn, DataTableProps, Sort, SortDirection, data_table};
pub use date_picker::{DatePickerProps, date_picker};
pub use dialog::{DialogProps, DialogStack, dialog};
pub use dropdown_menu::{DropdownMenuProps, MenuEntry, MenuItem, dropdown_menu};
pub use dropzone::{DroppedFile, DropzoneProps, FileCandidate, Rejection, dropzone};
pub use empty_state::{EmptyStateProps, HeadingLevel, empty_state};
pub use field::{InputKind, TextFieldProps, text_field};
pub use form::{FormProps, form, form_with};
pub use image::{ImageProps, image_blur};
pub use kbd::{kbd, kbd_keys, platform_keys};
pub use label::{control_id, label, label_required};
pub use marquee::{MarqueeDirection, MarqueeProps, marquee};
pub use menubar::{MenubarMenu, MenubarProps, menubar};
pub use multi_select::{MultiSelectProps, multi_select};
pub use navigation_menu::{NavLink, NavigationEntry, NavigationMenuProps, navigation_menu};
pub use otp_input::{OtpInputProps, otp_input};
pub use pagination::{PaginationProps, pagination, pagination_with};
pub use phone_input::{PhoneInputProps, phone_input, validate_phone};
pub use popover::{popover, popover_closing_outside, popover_modal};
pub use progress::{ProgressProps, progress, progress_with};
pub use radio_group::{RadioOption, RadioProps, radio_group};
pub use rich_prompt::{RichPromptProps, rich_prompt};
pub use scroll_area::{ScrollAreaProps, ScrollAxis, scroll_area};
pub use select::{SelectOption, SelectProps, select};
pub use separator::{Orientation, separator, separator_with_label};
pub use sheet::{SheetProps, SheetSide, sheet};
pub use shimmer::{ShimmerShape, shimmer, shimmer_group, shimmer_shaped, shimmer_text_lines};
pub use skeleton::{
    skeleton, skeleton_circle, skeleton_image, skeleton_sweep, skeleton_text_lines,
};
pub use slider::{SliderProps, range_slider, slider};
pub use spinner::{SpinnerProps, SpinnerSize, spinner, spinner_with, spinner_with_timeout};
pub use stepper::{StepperProps, stepper, stepper_reactive, stepper_with};
pub use table::{TableCell, TableProps, table};
pub use tabs::{TabsProps, tabs, tabs_with, tabs_with_disabled, tabs_with_id};
pub use textarea::{TextareaProps, textarea};
pub use toast::{ToastProps, ToastRegionProps, ToastTone, toast, toast_region};
pub use toggle::{ToggleProps, checkbox, checkbox_group, switch};
pub use toggle_group::{ToggleGroupProps, toggle_group};
pub use toolbar::{ToolbarItem, ToolbarProps, toolbar, toolbar_with};
pub use tooltip::{tooltip, tooltip_with_delays};

/// The component stylesheet.
pub const CSS: &str = include_str!("../css/components.css");
