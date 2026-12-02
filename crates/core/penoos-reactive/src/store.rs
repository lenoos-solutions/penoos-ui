//! Pinia-style stores: state, getters, and named actions (doc 05 §3.1).

use std::fmt;
use std::rc::Rc;

use crate::effect::{WatchOptions, batch, watch};
use crate::signal::{Memo, Signal};

/// A store that owns one state value. Writes go through [`Store::patch`], [`Store::reset`], or
/// an [`Action`]; components read through [`Store::state`], [`Store::read`], or a getter.
pub struct Store<S: 'static> {
    id: &'static str,
    state: Signal<S>,
    init: Rc<dyn Fn() -> S>,
}

impl<S: 'static> Clone for Store<S> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            state: self.state,
            init: self.init.clone(),
        }
    }
}

/// Creates a store whose state starts as `init()`. `id` names the store for plugins and
/// persistence. Must be called inside a scope if the store should be disposed with it.
pub fn define_store<S>(id: &'static str, init: impl Fn() -> S + 'static) -> Store<S>
where
    S: Clone + PartialEq + 'static,
{
    let init: Rc<dyn Fn() -> S> = Rc::new(init);
    let state = Signal::new(init());
    Store { id, state, init }
}

impl<S: Clone + PartialEq + 'static> Store<S> {
    /// The identifier passed to [`define_store`].
    pub fn id(&self) -> &'static str {
        self.id
    }

    /// Returns a clone of the state and tracks the read.
    pub fn state(&self) -> S {
        self.state.get()
    }

    /// Runs `f` on the state and tracks the read.
    pub fn read<R>(&self, f: impl FnOnce(&S) -> R) -> R {
        self.state.with(f)
    }

    /// Creates a memo over the state. It recomputes only when a field `f` reads changes.
    pub fn getter<T>(&self, f: impl Fn(&S) -> T + 'static) -> Memo<T>
    where
        T: PartialEq + 'static,
    {
        let state = self.state;
        Memo::new(move || state.with(|s| f(s)))
    }

    /// Defines a named action. Each call runs in one batch, so subscribers see one change.
    pub fn action<A: 'static>(
        &self,
        name: &'static str,
        f: impl Fn(&mut S, A) + 'static,
    ) -> Action<A> {
        let state = self.state;
        Action {
            name,
            run: Rc::new(move |arg| batch(|| state.update(|s| f(s, arg)))),
        }
    }

    /// Applies several field writes as one transaction.
    pub fn patch(&self, f: impl FnOnce(&mut S)) {
        batch(|| self.state.update(f));
    }

    /// Replaces the state with the value returned by the definition's `init`.
    pub fn reset(&self) {
        let value = (self.init)();
        batch(|| self.state.set(value));
    }

    /// Calls `f` with the new state after every change that alters it.
    pub fn subscribe(&self, mut f: impl FnMut(&S) + 'static) {
        let state = self.state;
        watch(
            move || state.get(),
            move |new, _old| f(new),
            WatchOptions::default(),
        );
    }
}

/// A named write to a store. Calling it runs the action in one batch.
pub struct Action<A> {
    name: &'static str,
    run: Rc<dyn Fn(A)>,
}

impl<A> Clone for Action<A> {
    fn clone(&self) -> Self {
        Self {
            name: self.name,
            run: self.run.clone(),
        }
    }
}

impl<A> Action<A> {
    /// The name given to [`Store::action`].
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Runs the action with `arg`.
    pub fn call(&self, arg: A) {
        (self.run)(arg);
    }
}

impl<A> fmt::Debug for Action<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Action").field("name", &self.name).finish()
    }
}
