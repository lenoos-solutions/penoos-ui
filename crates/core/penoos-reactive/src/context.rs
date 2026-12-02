//! Typed context: values provided by a scope are visible to its descendants.

use std::any::{TypeId, type_name};
use std::rc::Rc;

use crate::error::ReactiveError;
use crate::runtime::{find_context, provide_context};

/// Provides `value` to the current scope and its descendants. A nearer provider of the same
/// type shadows this one.
///
/// # Errors
///
/// Returns [`ReactiveError::NoOwner`] outside a scope and [`ReactiveError::Disposed`] when the
/// owning scope has been disposed.
pub fn provide<T: 'static>(value: T) -> Result<(), ReactiveError> {
    provide_context(TypeId::of::<T>(), Rc::new(value))
}

/// Returns the nearest value of type `T` provided by the current scope or an ancestor.
///
/// # Errors
///
/// Returns [`ReactiveError::NoOwner`] outside a scope, [`ReactiveError::Disposed`] when the
/// current scope has been disposed, and [`ReactiveError::ContextNotFound`] when no ancestor
/// provides `T`.
pub fn use_context<T: 'static>() -> Result<Rc<T>, ReactiveError> {
    let value = find_context(TypeId::of::<T>(), type_name::<T>())?;
    value
        .downcast::<T>()
        .map_err(|_| ReactiveError::ContextNotFound(type_name::<T>()))
}
