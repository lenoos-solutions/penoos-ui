//! Design tokens for Penoos UI (doc 19 §3 and §4).
//!
//! - Themes are read with `penoos-ui-toml`, a small TOML subset reader.
//! - [`Theme`] holds the layers. [`Theme::builtin`] is `penoos-default`, and
//!   [`Theme::from_toml`] reads a theme that extends it. Unknown tokens, unsafe values, and
//!   non-hex colors are errors.
//! - [`Theme::check_contrast`] checks the text, accent, focus, and border pairs against WCAG in
//!   light, dark, and both high-contrast overlays.
//! - [`to_css`], [`to_rust_constants`], and [`to_tailwind_preset`] write the three outputs from
//!   the same resolved tokens.
//!
//! The crate has no dependencies (ADR-003), so a build script or the CLI can use it freely.
//!
//! ```
//! use penoos_ui_tokens::{to_css, Theme};
//!
//! let theme = Theme::from_toml("[theme.light.color]\naccent = \"#0b6e4f\"\n").unwrap();
//! theme.check_contrast().unwrap();
//! assert!(to_css(&theme).contains("--penoos-color-accent: #0b6e4f;"));
//! ```

pub mod contrast;
mod emit;
mod theme;

pub use emit::{const_name, css_var, to_css, to_rust_constants, to_tailwind_preset};
pub use theme::{CONTRAST_PAIRS, ContrastIssue, Layer, Mode, Theme, ThemeError, is_safe_css_value};
