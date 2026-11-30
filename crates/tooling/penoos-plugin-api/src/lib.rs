//! Permissioned plugin API for Penoos UI.
//!
//! Plugins are host-owned objects. They declare capabilities up front, are registered under a
//! name, can start once, and have `unmount` called before their resources are dropped. A plugin
//! cannot request a capability after registration, and every host call checks it again.
//!
//! The API is dependency-free. It is an allow-list by default, not a sandbox that trusts plugin
//! code: an out-of-process plugin speaks the same capability list over a versioned protocol.

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

/// One capability a plugin may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability {
    /// Read and write browser or native storage.
    Storage,
    /// Make network requests.
    Network,
    /// Read or write the clipboard.
    Clipboard,
    /// Open files or receive file drops.
    Files,
    /// Ask for location or geolocation permission.
    Location,
    /// Use camera or microphone devices.
    MediaDevices,
    /// Register commands or UI in the host shell.
    Shell,
}

impl Capability {
    /// The stable capability name used in manifests and logs.
    pub fn name(self) -> &'static str {
        match self {
            Self::Storage => "storage",
            Self::Network => "network",
            Self::Clipboard => "clipboard",
            Self::Files => "files",
            Self::Location => "location",
            Self::MediaDevices => "media_devices",
            Self::Shell => "shell",
        }
    }
}

/// A set of capabilities.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Permissions {
    allowed: Vec<Capability>,
}

impl Permissions {
    /// No capabilities. The plugin cannot touch storage, the network, or the shell.
    pub fn none() -> Self {
        Self::default()
    }

    /// A set from a list. Repeated capabilities are removed.
    pub fn of(mut capabilities: Vec<Capability>) -> Self {
        capabilities.sort();
        capabilities.dedup();
        Self {
            allowed: capabilities,
        }
    }

    /// Adds a capability.
    pub fn allow(mut self, capability: Capability) -> Self {
        if !self.allowed.contains(&capability) {
            self.allowed.push(capability);
            self.allowed.sort();
        }
        self
    }

    /// Returns whether `capability` is allowed.
    pub fn allows(&self, capability: Capability) -> bool {
        self.allowed.contains(&capability)
    }

    /// Every allowed capability, in name order.
    pub fn list(&self) -> Vec<Capability> {
        self.allowed.clone()
    }
}

/// Why a plugin operation was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginError {
    /// The name is empty or not a lower-case plugin name.
    BadName(String),
    /// A plugin with this name is already registered.
    Duplicate(String),
    /// No plugin has this name.
    Unknown(String),
    /// The plugin did not declare this capability.
    Permission {
        /// The plugin.
        plugin: String,
        /// The capability it tried to use.
        capability: Capability,
    },
    /// The plugin is already started or already stopped.
    Lifecycle(String),
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName(n) => write!(f, "`{n}` is not a valid plugin name"),
            Self::Duplicate(n) => write!(f, "plugin `{n}` is already registered"),
            Self::Unknown(n) => write!(f, "plugin `{n}` is not registered"),
            Self::Permission { plugin, capability } => {
                write!(
                    f,
                    "plugin `{plugin}` has no `{}` capability",
                    capability.name()
                )
            }
            Self::Lifecycle(s) => write!(f, "plugin lifecycle error: {s}"),
        }
    }
}

impl std::error::Error for PluginError {}

/// A plugin lifecycle.
pub trait Plugin: 'static {
    /// A stable name, lower-case with digits, `_`, and `-`.
    fn name(&self) -> &str;
    /// The capabilities this plugin needs. It cannot change them after registration.
    fn permissions(&self) -> Permissions;
    /// Runs once after registration. A plugin that fails leaves its name unregistered.
    fn mount(&mut self) -> Result<(), String> {
        let _ = self;
        Ok(())
    }
    /// Runs once before resources are dropped. It must not panic.
    fn unmount(&mut self) {}
}

struct Entry {
    plugin: Box<dyn Plugin>,
    permissions: Permissions,
    started: bool,
}

/// An explicit host registry of plugins. Clones share the registry.
#[derive(Clone, Default)]
pub struct Registry {
    entries: Rc<std::cell::RefCell<BTreeMap<String, Entry>>>,
}

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_'))
}

impl Registry {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `plugin` and mounts it. Registration is not partial: on mount failure no entry
    /// remains.
    ///
    /// # Errors
    ///
    /// Returns a [`PluginError`] for a bad or duplicate name or a mount failure.
    pub fn register(&self, mut plugin: Box<dyn Plugin>) -> Result<(), PluginError> {
        let name = plugin.name().to_owned();
        if !valid_name(&name) {
            return Err(PluginError::BadName(name));
        }
        if self.entries.borrow().contains_key(&name) {
            return Err(PluginError::Duplicate(name));
        }
        let permissions = plugin.permissions();
        plugin
            .mount()
            .map_err(|reason| PluginError::Lifecycle(format!("`{name}`: {reason}")))?;
        self.entries.borrow_mut().insert(
            name,
            Entry {
                plugin,
                permissions,
                started: true,
            },
        );
        Ok(())
    }

    /// Returns whether `name` is registered.
    pub fn contains(&self, name: &str) -> bool {
        self.entries.borrow().contains_key(name)
    }

    /// The permissions granted to `name`.
    pub fn permissions(&self, name: &str) -> Option<Permissions> {
        self.entries
            .borrow()
            .get(name)
            .map(|e| e.permissions.clone())
    }

    /// Checks `capability` for `name`, returning a permission error on failure.
    pub fn require(&self, name: &str, capability: Capability) -> Result<(), PluginError> {
        let entries = self.entries.borrow();
        let entry = entries
            .get(name)
            .ok_or_else(|| PluginError::Unknown(name.to_owned()))?;
        if entry.permissions.allows(capability) {
            Ok(())
        } else {
            Err(PluginError::Permission {
                plugin: name.to_owned(),
                capability,
            })
        }
    }

    /// Unmounts and removes `name`. It returns false for an unknown or already stopped plugin.
    pub fn unregister(&self, name: &str) -> bool {
        let mut entries = self.entries.borrow_mut();
        let Some(mut entry) = entries.remove(name) else {
            return false;
        };
        if entry.started {
            entry.started = false;
            entry.plugin.unmount();
        }
        true
    }

    /// The registered plugin names, in order.
    pub fn names(&self) -> Vec<String> {
        self.entries.borrow().keys().cloned().collect()
    }
}
