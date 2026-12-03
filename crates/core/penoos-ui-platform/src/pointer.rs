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

/// A pointer movement while a drag is in progress, or the release that ends it. Positions are in
/// viewport pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drag {
    /// The pointer moved to `(x, y)`.
    Move {
        /// Horizontal position.
        x: f64,
        /// Vertical position.
        y: f64,
    },
    /// The pointer was released at `(x, y)`. No further drag events follow for this listener.
    End {
        /// Horizontal position.
        x: f64,
        /// Vertical position.
        y: f64,
    },
}

/// The callback that receives each drag event.
pub type DragHandler = Box<dyn FnMut(&Drag)>;

/// The callback that receives the node that has just gained focus anywhere in the document.
pub type FocusHandler<T> = Box<dyn FnMut(&T)>;

/// Identifies a document pointer listener, so that it can be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PointerListenerId(pub u64);

/// Delivers document-level pointer presses and answers containment questions about nodes.
pub trait Pointer {
    /// The backend's node handle.
    type Target: Clone;

    /// Adds `handler`, which runs on every press until it is removed.
    fn listen(&self, handler: PressHandler<Self::Target>) -> PointerListenerId;

    /// Adds `handler`, which runs on every pointer movement and on the release, until it is
    /// removed. Moves are reported whether or not a button is held, so a handler that cares only
    /// about drags must track the press itself.
    fn listen_drag(&self, handler: DragHandler) -> PointerListenerId;

    /// Adds `handler`, which runs with the node that gains focus anywhere in the document, until
    /// it is removed. Components use it to close themselves when focus moves outside them.
    fn listen_focus(&self, handler: FocusHandler<Self::Target>) -> PointerListenerId;

    /// Removes a listener, press, drag, or focus. Removing an unknown id does nothing.
    fn unlisten(&self, id: PointerListenerId);

    /// Returns whether `node` is `container` or sits anywhere inside it.
    fn contains(&self, container: &Self::Target, node: &Self::Target) -> bool;
}
