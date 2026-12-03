//! Modular state for Penoos UI (doc 05 §3.2 and §4.5).
//!
//! [`Stores`] is an explicit registry of store modules, each under its own namespaced id such as
//! `cart/items`. A module is created inside its own reactive scope, so removing it disposes its
//! signals and effects. Modules can be registered lazily, for example when a route is entered,
//! and removed when the route is left ([`scope_to_route`]).
//!
//! The registry is a value, not a global. A test makes its own, and an app provides one through
//! [`provide_stores`] and reads it with [`use_stores`].
//! Modules depend on each other through public handles only: a module that needs another gets
//! it with [`Stores::get`] and calls its getters and actions.

use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

mod persistence;

use penoos_ui_reactive::Scope;
use penoos_ui_router::{HookId, Location, Router};

pub use persistence::{
    Migration, PersistError, PersistStatus, Persisted, Recoverable, RecoveryReport, backup_key,
    clear_persisted, journal_key, snapshot_key,
};

/// Why a module could not be registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StateError {
    /// The id is empty or has characters other than letters, digits, `-`, `_`, and `/`.
    BadId(String),
    /// A module with this id is already registered.
    Duplicate(String),
}

impl fmt::Display for StateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadId(id) => write!(f, "`{id}` is not a valid module id"),
            Self::Duplicate(id) => write!(f, "a module named `{id}` is already registered"),
        }
    }
}

impl std::error::Error for StateError {}

struct Module {
    handle: Box<dyn Any>,
    scope: Scope,
}

/// A registry of store modules. Clones share the same modules.
#[derive(Clone, Default)]
pub struct Stores {
    modules: Rc<RefCell<BTreeMap<String, Module>>>,
}

impl Stores {
    /// An empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers the module `id`. `make` runs inside a new scope that the registry owns, and the
    /// handle it returns is what [`Stores::get`] gives back.
    ///
    /// # Errors
    ///
    /// Returns [`StateError`] for a bad or taken id. `make` does not run then.
    pub fn register<T: Clone + 'static>(
        &self,
        id: &str,
        make: impl FnOnce() -> T,
    ) -> Result<(), StateError> {
        if !valid_id(id) {
            return Err(StateError::BadId(id.to_owned()));
        }
        if self.modules.borrow().contains_key(id) {
            return Err(StateError::Duplicate(id.to_owned()));
        }
        let scope = Scope::new();
        let handle = scope.run(make);
        self.modules.borrow_mut().insert(
            id.to_owned(),
            Module {
                handle: Box::new(handle),
                scope,
            },
        );
        Ok(())
    }

    /// The handle of module `id`, if it is registered and was registered with type `T`.
    pub fn get<T: Clone + 'static>(&self, id: &str) -> Option<T> {
        self.modules
            .borrow()
            .get(id)?
            .handle
            .downcast_ref::<T>()
            .cloned()
    }

    /// Returns true when module `id` is registered.
    pub fn contains(&self, id: &str) -> bool {
        self.modules.borrow().contains_key(id)
    }

    /// Removes module `id` and disposes its scope. Returns false when it was not registered.
    ///
    /// Handles taken earlier stop working: reading a disposed signal panics. Take handles inside
    /// the scope that uses them, so they go away together.
    pub fn remove(&self, id: &str) -> bool {
        let module = self.modules.borrow_mut().remove(id);
        match module {
            Some(module) => {
                module.scope.dispose();
                true
            }
            None => false,
        }
    }

    /// The ids of the registered modules, in order.
    pub fn ids(&self) -> Vec<String> {
        self.modules.borrow().keys().cloned().collect()
    }
}

/// Ids are non-empty, made of letters, digits, `-`, `_`, and single `/` separators.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/'))
        && !id.starts_with('/')
        && !id.ends_with('/')
        && !id.contains("//")
}

/// Makes `stores` available to the current scope and its descendants.
///
/// # Errors
///
/// Returns the context error when there is no owner scope.
pub fn provide_stores(stores: &Stores) -> Result<(), penoos_ui_reactive::ReactiveError> {
    penoos_ui_reactive::provide(stores.clone())
}

/// The nearest [`Stores`] provided by the current scope or an ancestor.
pub fn use_stores() -> Option<Stores> {
    penoos_ui_reactive::use_context::<Stores>()
        .ok()
        .map(|stores| (*stores).clone())
}

/// Returns true when `location` is at `prefix` or under it, by whole path segments.
fn is_under(location: &Location, prefix: &str) -> bool {
    location
        .segments()
        .starts_with(&Location::parse(prefix).segments())
}

/// Ties module `id` to the part of the app under `prefix`.
///
/// The module is registered when the router enters `prefix` (at once, when the router is already
/// there) and removed when it leaves, unless `persist` is true, in which case it stays for the
/// rest of the session. Returns the hook, which `Router::remove_hook` removes.
///
/// # Errors
///
/// Returns [`StateError`] when the id is bad, or taken by a module this call did not create.
pub fn scope_to_route<M, T>(
    router: &Router<M>,
    stores: &Stores,
    prefix: &str,
    id: &str,
    persist: bool,
    make: impl Fn() -> T + 'static,
) -> Result<HookId, StateError>
where
    M: Clone + 'static,
    T: Clone + 'static,
{
    if !valid_id(id) {
        return Err(StateError::BadId(id.to_owned()));
    }
    let (stores, prefix, id) = (stores.clone(), prefix.to_owned(), id.to_owned());
    let sync = move |location: &Location| {
        let inside = is_under(location, &prefix);
        if inside && !stores.contains(&id) {
            // The id was validated above, and a module that is already there is kept.
            let _ = stores.register(&id, &make);
        } else if !inside && !persist {
            stores.remove(&id);
        }
    };
    let current = router.signal().with(|c| c.location.clone());
    sync(&current);
    Ok(router.after_each(move |to, _| sync(to)))
}
