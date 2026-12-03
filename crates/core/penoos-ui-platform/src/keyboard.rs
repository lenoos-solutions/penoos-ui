//! Keyboard port: key presses on the whole document, outside any one control.
//!
//! Backends deliver every key press to the registered listeners. Listeners see the key name and
//! the modifiers, but they cannot stop the browser's default action.

/// A key press seen by a document-level listener. `key` uses the W3C UI Events names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyPress {
    /// The key name, such as `"k"`, `"Escape"`, or `"ArrowDown"`.
    pub key: String,
    /// Shift was held.
    pub shift: bool,
    /// Control was held.
    pub ctrl: bool,
    /// Alt was held.
    pub alt: bool,
    /// Meta, or Command on macOS, was held.
    pub meta: bool,
    /// An input method is composing text (for example Japanese or Chinese). Such a key press is
    /// part of the composition, not a command, so listeners should leave it alone.
    pub composing: bool,
}

impl KeyPress {
    /// A key press with no modifiers.
    pub fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
            composing: false,
        }
    }
}

/// Identifies a document key listener, so that it can be removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyListenerId(pub u64);

/// Delivers document-level key presses.
pub trait Keyboard {
    /// Adds `handler`, which runs on every key press until it is removed.
    fn listen(&self, handler: Box<dyn FnMut(&KeyPress)>) -> KeyListenerId;

    /// Removes a listener. Removing an unknown id does nothing.
    fn unlisten(&self, id: KeyListenerId);
}
