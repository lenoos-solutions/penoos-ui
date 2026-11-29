//! Ownership scopes: a tree that owns signals, memos, effects, and child scopes.

use std::marker::PhantomData;

use crate::runtime::{
    create_scope, current_owner, dispose_scope, scope_is_disposed, with_owner, ScopeId,
};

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

/// A copyable handle to a scope. Unlike [`Scope`] it cannot dispose the scope.
///
/// Capture the current owner with [`Owner::current`] to build reactive content later, from
/// code that runs under a different scope, and still have that content belong to the first one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    id: ScopeId,
    marker: PhantomData<*const ()>,
}

impl Owner {
    /// Returns the scope that currently receives new nodes, or `None` outside a scope.
    pub fn current() -> Option<Self> {
        current_owner().map(|id| Self {
            id,
            marker: PhantomData,
        })
    }

    /// Runs `f` so that nodes it creates belong to this scope.
    ///
    /// Returns `None` without running `f` when the scope has been disposed.
    pub fn run<R>(&self, f: impl FnOnce() -> R) -> Option<R> {
        if scope_is_disposed(self.id) {
            return None;
        }
        Some(with_owner(self.id, f))
    }
}

impl Default for Scope {
    fn default() -> Self {
        Self::new()
    }
}
