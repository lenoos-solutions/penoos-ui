//! Pointer port: presses on the whole document, with the node that was pressed.
//!
//! `Target` is the backend's node handle. The port can ask whether a pressed node sits inside a
//! container, so a component can react to presses outside itself without knowing the backend.

/// A pointer press seen by a document-level listener. `x` and `y` are in viewport pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct PointerPress<T> {
    /// Horizontal position in viewport pixels.
    pub x: f64,
    /// Vertical position in viewport pixels.
    pub y: f64,
    /// The node that received the press.
    pub target: T,
}

/// The callback that receives each press.
pub type PressHandler<T> = Box<dyn FnMut(&PointerPress<T>)>;

/// Identifies a document pointer listener, so that it can be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PointerListenerId(pub u64);

/// Delivers document-level pointer presses and answers containment questions about nodes.
pub trait Pointer {
    /// The backend's node handle.
    type Target: Clone;

    /// Adds `handler`, which runs on every press until it is removed.
    fn listen(&self, handler: PressHandler<Self::Target>) -> PointerListenerId;

    /// Removes a listener. Removing an unknown id does nothing.
    fn unlisten(&self, id: PointerListenerId);

    /// Returns whether `node` is `container` or sits anywhere inside it.
    fn contains(&self, container: &Self::Target, node: &Self::Target) -> bool;
}
