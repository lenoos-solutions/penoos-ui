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
//! The access provider is in `penoos-acl` (`provide_acl`, `use_acl`) and the stores in
//! `penoos-state` (`provide_stores`, `use_stores`). They follow the same contract.

mod layout;
mod media;
mod provider;
mod theme;

pub use layout::{use_layout, FormFactor, LayoutProvider, SidebarMode, DEFAULT_SHELL};
pub use media::{
    layout_switch, use_media_query, FakeMedia, MediaSource, Responsive, Unsubscribe, MIN_EXPANDED,
    MIN_MEDIUM, PREFERS_DARK,
};
pub use provider::{install, nearest, Provider};
pub use theme::{use_theme, Resolved, ThemeMode, ThemeProvider};
