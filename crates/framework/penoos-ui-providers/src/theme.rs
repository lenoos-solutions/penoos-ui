//! The theme provider: light, dark, or the system's choice, as reactive state.
//!
//! The provider holds the chosen mode and the system preference. The resolved mode follows the
//! choice, and the system preference when the choice is `System`. The web backend feeds
//! [`ThemeProvider::set_system_dark`] from `prefers-color-scheme`. [`ThemeProvider::bind`] writes
//! the result to a node as `data-theme` and `color-scheme`, which the token CSS reads (doc 19).

use penoos_ui_reactive::Signal;
use penoos_ui_view::{Renderer, Shared, set_attribute, set_style};

use crate::provider::{Provider, install, nearest};

/// What the user or the app chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    /// Always light.
    Light,
    /// Always dark.
    Dark,
    /// Follow the system.
    #[default]
    System,
}

/// The theme that is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolved {
    /// The light theme.
    Light,
    /// The dark theme.
    Dark,
}

impl Resolved {
    /// The value written to `data-theme` and `color-scheme`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// Reactive theme state. Clones share the same signals.
#[derive(Clone, Copy)]
pub struct ThemeProvider {
    mode: Signal<ThemeMode>,
    system_dark: Signal<bool>,
}

impl Provider for ThemeProvider {}

impl ThemeProvider {
    /// A provider with the given mode and a light system preference.
    pub fn new(mode: ThemeMode) -> Self {
        Self {
            mode: Signal::new(mode),
            system_dark: Signal::new(false),
        }
    }

    /// A provider for tests: light, with a system preference you can set.
    pub fn fake() -> Self {
        Self::new(ThemeMode::Light)
    }

    /// Installs this provider in the current scope.
    ///
    /// # Errors
    ///
    /// Returns the context error when there is no owner scope.
    pub fn install(&self) -> Result<(), penoos_ui_reactive::ReactiveError> {
        install(self)
    }

    /// The chosen mode. Reading it in an effect subscribes to changes.
    pub fn mode(&self) -> ThemeMode {
        self.mode.get()
    }

    /// Sets the chosen mode.
    pub fn set_mode(&self, mode: ThemeMode) {
        self.mode.set(mode);
    }

    /// Records whether the system prefers dark. The web backend calls it on `prefers-color-scheme`.
    pub fn set_system_dark(&self, dark: bool) {
        self.system_dark.set(dark);
    }

    /// The theme to show now.
    pub fn resolved(&self) -> Resolved {
        match self.mode.get() {
            ThemeMode::Light => Resolved::Light,
            ThemeMode::Dark => Resolved::Dark,
            ThemeMode::System if self.system_dark.get() => Resolved::Dark,
            ThemeMode::System => Resolved::Light,
        }
    }

    /// Keeps `node` in step with the theme: `data-theme` and `color-scheme` follow
    /// [`ThemeProvider::resolved`].
    pub fn bind<R: Renderer>(&self, r: &Shared<R>, node: &R::Node) {
        let (theme, r, node) = (*self, Shared::clone(r), node.clone());
        penoos_ui_reactive::effect(move || {
            let resolved = theme.resolved().as_str();
            set_attribute(&r, &node, "data-theme", resolved);
            set_style(&r, &node, "color-scheme", resolved);
        });
    }
}

/// The nearest theme provider, or `None` when none is installed.
pub fn use_theme() -> Option<ThemeProvider> {
    nearest::<ThemeProvider>()
}
