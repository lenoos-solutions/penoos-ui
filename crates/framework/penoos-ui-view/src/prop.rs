//! Reactive prop handles. A child reads a [`Prop`] and never writes it; a [`Model`] is the
//! two-way form that writes the parent's value.

use penoos_ui_reactive::Signal;

/// A read-only handle to a value owned by the parent.
///
/// Reads inside an effect or memo are tracked, so the child's bindings update when the parent
/// changes the value. The handle has no setter, which enforces one-way data flow at compile time.
pub struct Prop<T: 'static> {
    signal: Signal<T>,
}

impl<T: 'static> Prop<T> {
    /// Wraps the parent's signal. The parent keeps the only writable handle.
    pub fn new(signal: Signal<T>) -> Self {
        Self { signal }
    }

    /// Runs `f` on the current value and tracks the read.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.signal.with(f)
    }

    /// Returns a clone of the current value and tracks the read.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.signal.get()
    }
}

impl<T: 'static> Clone for Prop<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Prop<T> {}

/// A writable handle that a child uses for `model` binding.
///
/// Writes go straight to the parent's signal. The parent's value then flows back down through
/// its [`Prop`] handles, so a write does not loop back into the child.
pub struct Model<T: 'static> {
    signal: Signal<T>,
}

impl<T: 'static> Model<T> {
    /// Wraps the parent's signal for two-way binding.
    pub fn new(signal: Signal<T>) -> Self {
        Self { signal }
    }

    /// Runs `f` on the current value and tracks the read.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.signal.with(f)
    }

    /// Returns a clone of the current value and tracks the read.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.signal.get()
    }

    /// Replaces the parent's value and notifies its subscribers.
    pub fn set(&self, value: T) {
        self.signal.set(value);
    }

    /// The read-only view that a child passes on to its own children.
    pub fn prop(&self) -> Prop<T> {
        Prop::new(self.signal)
    }
}

impl<T: 'static> Clone for Model<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Model<T> {}

#[cfg(test)]
mod tests {
    use super::*;
    use penoos_ui_reactive::effect;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn child_effect_follows_parent_updates() {
        let parent = Signal::new(1);
        let prop = Prop::new(parent);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = seen.clone();
        effect(move || sink.borrow_mut().push(prop.get()));
        parent.set(2);
        assert_eq!(*seen.borrow(), vec![1, 2]);
    }

    #[test]
    fn model_write_reaches_parent_once() {
        let parent = Signal::new(String::from("a"));
        let model = Model::new(parent);
        let runs = Rc::new(RefCell::new(0));
        let count = runs.clone();
        effect(move || {
            let _ = parent.get();
            *count.borrow_mut() += 1;
        });
        model.set(String::from("b"));
        assert_eq!(parent.get(), "b");
        assert_eq!(*runs.borrow(), 2);
    }

    #[test]
    fn prop_from_model_reads_the_same_value() {
        let parent = Signal::new(7);
        let model = Model::new(parent);
        model.set(8);
        assert_eq!(model.prop().get(), 8);
    }
}
