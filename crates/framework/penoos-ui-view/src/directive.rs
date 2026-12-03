//! Element directives: [`NodeRef`] for `ref={...}` and the [`Directive`] trait for `use:name={...}`.
//!
//! A directive attaches behavior to one element. It sees the platform-neutral node handle, so a
//! directive written against [`Renderer`] runs on every backend.

use std::cell::RefCell;
use std::rc::Rc;

use crate::{Capability, Renderer, Shared};

/// A slot that receives the node of the element carrying `ref={handle}`.
///
/// It is empty until the element has been built. Clones share the same slot.
pub struct NodeRef<R: Renderer> {
    node: Rc<RefCell<Option<R::Node>>>,
}

impl<R: Renderer> NodeRef<R> {
    /// Creates an empty reference.
    pub fn new() -> Self {
        Self {
            node: Rc::new(RefCell::new(None)),
        }
    }

    /// Returns the node, or `None` before the element is built.
    pub fn get(&self) -> Option<R::Node> {
        self.node.borrow().clone()
    }

    /// Stores the node. The `view!` macro calls this for `ref={handle}`.
    pub fn set(&self, node: &R::Node) {
        *self.node.borrow_mut() = Some(node.clone());
    }
}

impl<R: Renderer> Clone for NodeRef<R> {
    fn clone(&self) -> Self {
        Self {
            node: Rc::clone(&self.node),
        }
    }
}

impl<R: Renderer> Default for NodeRef<R> {
    fn default() -> Self {
        Self::new()
    }
}

/// Behavior attached to an element with `use:name={value}`.
///
/// `mounted` runs once with the first value. `updated` runs each time the value expression
/// changes. `unmounted` runs when the owning scope is disposed, in the cleanup order of
/// [`on_cleanup`](penoos_ui_reactive::on_cleanup).
pub trait Directive<R: Renderer>: 'static {
    /// The value the template passes to the directive.
    type Value: 'static;

    /// The capabilities the directive needs. When the backend lacks one, the directive is not
    /// applied at all and [`use_directive`] reports which one. The default needs none.
    fn requires(&self) -> &'static [Capability] {
        &[]
    }

    /// Called once, after the element has been built, with the first value.
    fn mounted(&self, r: &Shared<R>, node: &R::Node, value: &Self::Value);

    /// Called when the value changes. The default does nothing.
    fn updated(&self, _r: &Shared<R>, _node: &R::Node, _value: &Self::Value) {}

    /// Called when the element's scope is disposed. The default does nothing.
    fn unmounted(&self, _r: &Shared<R>, _node: &R::Node) {}
}

/// Applies `directive` to `node`. The `view!` macro calls this for `use:name={value}`.
///
/// `value` is tracked: the directive gets `mounted` on the first run and `updated` on each
/// change after it.
///
/// # Errors
///
/// Returns [`UnsupportedCapability`] and applies nothing when the backend lacks a capability the
/// directive requires. The `view!` macro drops that error on purpose: a server render skips
/// browser-only directives, and a client that lacks one shows the element without the behavior.
pub fn use_directive<R, D, V>(
    r: &Shared<R>,
    node: &R::Node,
    directive: D,
    value: V,
) -> Result<(), UnsupportedCapability>
where
    R: Renderer,
    D: Directive<R>,
    V: Fn() -> D::Value + 'static,
{
    for capability in directive.requires() {
        if !r.borrow().supports(*capability) {
            return Err(UnsupportedCapability(*capability));
        }
    }
    let directive = Rc::new(directive);
    {
        let (directive, r, node) = (Rc::clone(&directive), Rc::clone(r), node.clone());
        // Outside a scope nothing disposes the directive, so there is no cleanup to register.
        let _ = penoos_ui_reactive::on_cleanup(move || directive.unmounted(&r, &node));
    }
    let (r, node) = (Rc::clone(r), node.clone());
    let mut first = true;
    penoos_ui_reactive::effect(move || {
        let value = value();
        // Only the value expression is tracked, not what the directive reads.
        penoos_ui_reactive::untrack(|| {
            if first {
                first = false;
                directive.mounted(&r, &node, &value);
            } else {
                directive.updated(&r, &node, &value);
            }
        });
    });
    Ok(())
}

/// A directive was not applied because the backend lacks a capability it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedCapability(pub Capability);

impl std::fmt::Display for UnsupportedCapability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the backend does not support {:?}", self.0)
    }
}

impl std::error::Error for UnsupportedCapability {}
