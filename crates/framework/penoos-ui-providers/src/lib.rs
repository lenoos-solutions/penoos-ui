//! App-wide providers for Penoos UI (doc 22 §2, §3, §5).
//!
//! - [`Provider`], [`install`], and [`nearest`] are the contract: install once at the root, a
//!   subtree can override, the nearest provider wins, and readers see reactive handles.
//! - [`ThemeProvider`] holds light, dark, or system, and resolves it.
//! - [`LayoutProvider`] holds the shell, the form factor, and the sidebar, and follows the
//!   router's `meta.layout`.
//!
//! [`use_media_query`] turns a media query into a signal, and [`Responsive`] and [`layout_switch`]
//! pick a value or a view per form factor.
//!
//! The access provider is in `penoos-ui-acl` (`provide_acl`, `use_acl`) and the stores in
//! `penoos-ui-state` (`provide_stores`, `use_stores`). They follow the same contract.

mod layout;
mod media;
mod provider;
mod theme;

pub use layout::{DEFAULT_SHELL, FormFactor, LayoutProvider, SidebarMode, use_layout};
pub use media::{
    FakeMedia, MIN_EXPANDED, MIN_MEDIUM, MediaSource, PREFERS_DARK, Responsive, Unsubscribe,
    layout_switch, use_media_query,
};
pub use provider::{Provider, install, nearest};
pub use theme::{Resolved, ThemeMode, ThemeProvider, use_theme};
