//! Writable signals and lazily evaluated, equality-checked memos.

use std::any::Any;
use std::marker::PhantomData;

use crate::runtime::{
    Compute, Kind, NodeId, State, create_node, notify, read_memo, track, with_value,
};

/// Marker that keeps a handle `!Send` (the runtime is thread-local) and invariant in `T`.
type Handle<T> = PhantomData<(fn() -> T, *const ())>;

/// A writable reactive value. Reads inside an effect or memo are tracked.
pub struct Signal<T> {
    id: NodeId,
    marker: Handle<T>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Signal<T> {}

impl<T: 'static> Signal<T> {
    /// Creates a signal holding `value` in the current scope.
    pub fn new(value: T) -> Self {
        let kind = Kind::Signal(Some(Box::new(value) as Box<dyn Any>));
        Self {
            id: create_node(kind, State::Clean),
            marker: PhantomData,
        }
    }

    /// Runs `f` on the current value and tracks the read.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        track(self.id);
        with_value(self.id, |value: &mut T| f(value))
    }

    /// Returns a clone of the current value and tracks the read.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.with(T::clone)
    }

    /// Replaces the value and notifies subscribers.
    pub fn set(&self, value: T) {
        with_value(self.id, |slot: &mut T| *slot = value);
        notify(self.id);
    }

    /// Mutates the value in place and notifies subscribers.
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        with_value(self.id, |value: &mut T| f(value));
        notify(self.id);
    }
}

/// A derived value. It recomputes only when read after a source changes, and it notifies its
/// subscribers only when the new value differs from the old one.
pub struct Memo<T> {
    id: NodeId,
    marker: Handle<T>,
}

impl<T> Clone for Memo<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Memo<T> {}

fn same<T: PartialEq + 'static>(a: &dyn Any, b: &dyn Any) -> bool {
    match (a.downcast_ref::<T>(), b.downcast_ref::<T>()) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

impl<T: PartialEq + 'static> Memo<T> {
    /// Creates a memo. `f` runs on the first read and again after its sources change.
    pub fn new(mut f: impl FnMut() -> T + 'static) -> Self {
        let compute: Compute = Box::new(move || Box::new(f()) as Box<dyn Any>);
        let kind = Kind::Memo {
            value: None,
            compute: Some(compute),
            eq: same::<T>,
        };
        Self {
            id: create_node(kind, State::Dirty),
            marker: PhantomData,
        }
    }

    /// Runs `f` on the up-to-date value and tracks the read.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        read_memo(self.id, |value: &mut T| f(value))
    }

    /// Returns a clone of the up-to-date value and tracks the read.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.with(T::clone)
    }
}
