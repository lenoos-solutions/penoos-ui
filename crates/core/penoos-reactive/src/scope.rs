//! Ownership scopes: a tree that owns signals, memos, effects, and child scopes.

use std::marker::PhantomData;

use crate::runtime::{create_scope, dispose_scope, scope_is_disposed, with_owner, ScopeId};

/// Owns the reactive nodes created while it runs. Dropping a `Scope` does not dispose it;
/// call [`Scope::dispose`] explicitly.
pub struct Scope {
    id: ScopeId,
    // The runtime is thread-local, so scopes must not cross threads.
    marker: PhantomData<*const ()>,
}

impl Scope {
    /// Creates a scope under the current owner, or a root scope when there is none.
    pub fn new() -> Self {
        Self {
            id: create_scope(),
            marker: PhantomData,
        }
    }

    /// Runs `f` so that nodes it creates belong to this scope.
    pub fn run<R>(&self, f: impl FnOnce() -> R) -> R {
        with_owner(self.id, f)
    }

    /// Returns true once the scope has been disposed.
    pub fn is_disposed(&self) -> bool {
        scope_is_disposed(self.id)
    }

    /// Disposes this scope, its child scopes, and every node it owns.
    pub fn dispose(self) {
        dispose_scope(self.id);
    }
}

impl Default for Scope {
    fn default() -> Self {
        Self::new()
    }
}
