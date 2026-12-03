//! Slots: content that a parent hands to a child component.
//!
//! A [`Slot`] wraps a builder closure. The child decides where the content goes by calling
//! [`Slot::render`]. A [`ScopedSlot`] also receives a value from the child, such as the row of a
//! list. Named slots are plain fields of the props struct, one `Slot` per name.
//!
//! The content belongs to the scope that was current when the slot was created, which is the
//! parent's. Its effects read the parent's context and stop when the parent is disposed. They
//! also stop when the scope that rendered the slot is disposed, so a child that removes the
//! content does not leave effects behind.
//!
//! A slot builds a single node. Wrap several nodes in one element to pass them together.

use std::rc::Rc;

use penoos_ui_reactive::{Owner, Scope};

use crate::{Renderer, Shared};

/// Runs `build` under `owner`, in a scope that the current scope also disposes.
fn build_owned<N>(owner: Option<Owner>, build: impl FnOnce() -> N) -> Option<N> {
    let Some(owner) = owner else {
        return Some(build());
    };
    let scope = owner.run(Scope::new)?;
    let node = scope.run(build);
    // `NoOwner` means nothing renders the slot inside a scope, so only the parent owns it.
    let _ = penoos_ui_reactive::on_cleanup(move || scope.dispose());
    Some(node)
}

type Build<R> = Rc<dyn Fn(&Shared<R>) -> <R as Renderer>::Node>;
type BuildWith<R, T> = Rc<dyn Fn(&Shared<R>, T) -> <R as Renderer>::Node>;

/// Optional content for a component, rendered by the child.
pub struct Slot<R: Renderer> {
    build: Option<Build<R>>,
    owner: Option<Owner>,
}

impl<R: Renderer> Slot<R> {
    /// Creates a slot from a builder. Call it inside the parent's scope.
    pub fn new(build: impl Fn(&Shared<R>) -> R::Node + 'static) -> Self {
        Self {
            build: Some(Rc::new(build)),
            owner: Owner::current(),
        }
    }

    /// A slot the parent left empty.
    pub fn empty() -> Self {
        Self {
            build: None,
            owner: None,
        }
    }

    /// Returns true when the parent provided content.
    pub fn is_provided(&self) -> bool {
        self.build.is_some()
    }

    /// Builds the content, or returns `None` when the slot is empty or its owner is disposed.
    pub fn render(&self, r: &Shared<R>) -> Option<R::Node> {
        let build = self.build.as_ref()?;
        build_owned(self.owner, || build(r))
    }

    /// Builds the content, or `fallback` when there is nothing to render.
    pub fn render_or(
        &self,
        r: &Shared<R>,
        fallback: impl FnOnce(&Shared<R>) -> R::Node,
    ) -> R::Node {
        self.render(r).unwrap_or_else(|| fallback(r))
    }
}

impl<R: Renderer> Clone for Slot<R> {
    fn clone(&self) -> Self {
        Self {
            build: self.build.clone(),
            owner: self.owner,
        }
    }
}

impl<R: Renderer> Default for Slot<R> {
    fn default() -> Self {
        Self::empty()
    }
}

/// Content that receives a value from the child, such as one row of a list.
pub struct ScopedSlot<R: Renderer, T> {
    build: Option<BuildWith<R, T>>,
    owner: Option<Owner>,
}

impl<R: Renderer, T> ScopedSlot<R, T> {
    /// Creates a scoped slot from a builder. Call it inside the parent's scope.
    pub fn new(build: impl Fn(&Shared<R>, T) -> R::Node + 'static) -> Self {
        Self {
            build: Some(Rc::new(build)),
            owner: Owner::current(),
        }
    }

    /// A scoped slot the parent left empty.
    pub fn empty() -> Self {
        Self {
            build: None,
            owner: None,
        }
    }

    /// Returns true when the parent provided content.
    pub fn is_provided(&self) -> bool {
        self.build.is_some()
    }

    /// Builds the content for `value`, or returns `None` when the slot is empty or its owner is
    /// disposed.
    pub fn render(&self, r: &Shared<R>, value: T) -> Option<R::Node> {
        let build = self.build.as_ref()?;
        build_owned(self.owner, || build(r, value))
    }
}

impl<R: Renderer, T> Clone for ScopedSlot<R, T> {
    fn clone(&self) -> Self {
        Self {
            build: self.build.clone(),
            owner: self.owner,
        }
    }
}

impl<R: Renderer, T> Default for ScopedSlot<R, T> {
    fn default() -> Self {
        Self::empty()
    }
}
