//! Cleanup callbacks that run when the owning scope is disposed.

use crate::error::ReactiveError;
use crate::runtime::add_cleanup;

/// Registers `f` to run when the current scope is disposed.
///
/// Cleanups run last registered first, after the scope's child scopes and before its nodes
/// are released. Use them to release resources that live outside the reactive graph, such as
/// event listeners or timers.
///
/// # Errors
///
/// Returns [`ReactiveError::NoOwner`] outside a scope and [`ReactiveError::Disposed`] when the
/// owning scope has already been disposed. In the second case `f` is dropped without running.
pub fn on_cleanup(f: impl FnOnce() + 'static) -> Result<(), ReactiveError> {
    add_cleanup(Box::new(f))
}
