//! The layout provider: the current shell, the form factor, and the sidebar (doc 22 §5).
//!
//! A shell is a named frame such as `app`, `auth`, or `blank`. A route picks its shell with
//! `meta.layout`, and [`LayoutProvider::follow_router`] keeps the provider in step with the
//! router. The form factor comes from the width, and the sidebar is a drawer on compact widths
//! and a persistent column on wider ones. The route stays the same, only the presentation changes.

use penoos_ui_reactive::Signal;
use penoos_ui_router::{HookId, Resolution, Router};

use crate::provider::{Provider, install, nearest};

/// The shell used when a route names none.
pub const DEFAULT_SHELL: &str = "blank";

/// How much room there is, by width in CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormFactor {
    /// Under 600 px: phones.
    Compact,
    /// 600 to 839 px: small tablets and narrow windows.
    Medium,
    /// 840 px and wider: tablets, laptops, desktops.
    Expanded,
}

impl FormFactor {
    /// The form factor for a width in CSS pixels.
    pub fn from_width(width: f64) -> Self {
        if width < 600.0 {
            Self::Compact
        } else if width < 840.0 {
            Self::Medium
        } else {
            Self::Expanded
        }
    }
}

/// How the sidebar is presented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMode {
    /// Over the content, opened on demand.
    Drawer,
    /// A column next to the content, always there.
    Persistent,
}

/// Reactive layout state. Clones share the same signals.
#[derive(Clone, Copy)]
pub struct LayoutProvider {
    shell: Signal<&'static str>,
    form_factor: Signal<FormFactor>,
    sidebar_open: Signal<bool>,
}

impl Provider for LayoutProvider {}

impl LayoutProvider {
    /// A provider with the default shell and an expanded form factor.
    pub fn new() -> Self {
        Self {
            shell: Signal::new(DEFAULT_SHELL),
            form_factor: Signal::new(FormFactor::Expanded),
            sidebar_open: Signal::new(false),
        }
    }

    /// A provider for tests. It behaves like the real one, with no outside input.
    pub fn fake() -> Self {
        Self::new()
    }

    /// Installs this provider in the current scope.
    ///
    /// # Errors
    ///
    /// Returns the context error when there is no owner scope.
    pub fn install(&self) -> Result<(), penoos_ui_reactive::ReactiveError> {
        install(self)
    }

    /// The current shell name.
    pub fn shell(&self) -> &'static str {
        self.shell.get()
    }

    /// Sets the shell by name.
    pub fn set_shell(&self, shell: &'static str) {
        self.shell.set(shell);
    }

    /// The current form factor.
    pub fn form_factor(&self) -> FormFactor {
        self.form_factor.get()
    }

    /// Sets the form factor from a width in CSS pixels. Growing past compact closes the drawer.
    pub fn set_width(&self, width: f64) {
        let factor = FormFactor::from_width(width);
        self.form_factor.set(factor);
        if factor != FormFactor::Compact {
            self.sidebar_open.set(false);
        }
    }

    /// How the sidebar is presented at the current width.
    pub fn sidebar_mode(&self) -> SidebarMode {
        match self.form_factor.get() {
            FormFactor::Compact => SidebarMode::Drawer,
            _ => SidebarMode::Persistent,
        }
    }

    /// Whether the sidebar is visible: a drawer when opened, a persistent column always.
    pub fn sidebar_visible(&self) -> bool {
        match self.sidebar_mode() {
            SidebarMode::Persistent => true,
            SidebarMode::Drawer => self.sidebar_open.get(),
        }
    }

    /// Opens or closes the drawer. It has no visible effect for a persistent sidebar.
    pub fn toggle_sidebar(&self) {
        self.sidebar_open.update(|open| *open = !*open);
    }

    /// Sets the shell from the route's meta, now and after every navigation. `layout` reads the
    /// shell name from the meta, and a route without one gets [`DEFAULT_SHELL`]. The drawer closes
    /// on navigation.
    pub fn follow_router<M: Clone + 'static>(
        &self,
        router: &Router<M>,
        layout: impl Fn(&M) -> Option<&'static str> + 'static,
    ) -> HookId {
        let layout_provider = *self;
        let apply = move |router: &Router<M>| {
            let shell = match router.signal().with(|c| c.resolution.clone()) {
                Resolution::Found(m) => layout(&m.meta),
                _ => None,
            };
            layout_provider.shell.set(shell.unwrap_or(DEFAULT_SHELL));
        };
        apply(router);
        let handle = router.clone();
        let drawer = self.sidebar_open;
        router.after_each(move |_, _| {
            apply(&handle);
            drawer.set(false);
        })
    }
}

impl Default for LayoutProvider {
    fn default() -> Self {
        Self::new()
    }
}

/// The nearest layout provider, or `None` when none is installed.
pub fn use_layout() -> Option<LayoutProvider> {
    nearest::<LayoutProvider>()
}
