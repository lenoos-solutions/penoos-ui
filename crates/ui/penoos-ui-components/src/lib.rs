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

mod button;
mod display;
mod field;
mod toggle;
mod util;

pub use button::{button, ButtonKind, ButtonProps, ButtonSize, ButtonVariant};
pub use display::{
    alert, badge, card, progress, separator, skeleton, spinner, AlertVariant, BadgeVariant,
    CardProps, Orientation,
};
pub use field::{text_field, InputKind, TextFieldProps};
pub use toggle::{checkbox, switch, ToggleProps};
pub use util::classes;

/// The component stylesheet.
pub const CSS: &str = include_str!("../css/components.css");

mod extended;
pub use extended::{
    avatar, dialog, popover, radio_group, select, sheet, table, tabs, textarea, toast, tooltip,
    AvatarProps, DialogProps, RadioOption, RadioProps, SelectProps, TableProps, TextareaProps,
    ToastTone,
};

mod catalog2;
pub use catalog2::{
    accordion, bottom_navigation, breadcrumb, carousel, chat_bubble, chips, collapsible, combobox,
    command_palette, context_menu, data_table, date_picker, dropdown_menu, dropzone, empty_state,
    image_blur, kbd, marquee, menubar, multi_select, navigation_menu, otp_input, pagination,
    phone_input, rich_prompt, scroll_area, shimmer, slider, stepper, toggle_group, toolbar,
};
