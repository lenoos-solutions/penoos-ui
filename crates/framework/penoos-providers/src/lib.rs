//! App-wide providers for Penoos UI (doc 22 §2, §3, §5).
//!
//! - [`Provider`], [`install`], and [`nearest`] are the contract: install once at the root, a
//!   subtree can override, the nearest provider wins, and readers see reactive handles.
//! - [`ThemeProvider`] holds light, dark, or system, and resolves it.
//! - [`LayoutProvider`] holds the shell, the form factor, and the sidebar, and follows the
//!   router's `meta.layout`.
//!
//! The access provider is in `penoos-acl` (`provide_acl`, `use_acl`) and the stores in
//! `penoos-state` (`provide_stores`, `use_stores`). They follow the same contract.

mod layout;
mod provider;
mod theme;

pub use layout::{use_layout, FormFactor, LayoutProvider, SidebarMode, DEFAULT_SHELL};
pub use provider::{install, nearest, Provider};
pub use theme::{use_theme, Resolved, ThemeMode, ThemeProvider};
