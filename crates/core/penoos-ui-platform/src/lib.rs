//! Platform port traits for Penoos UI.
//!
//! Framework code depends only on these traits. Each backend (web, SSR, native)
//! implements them with its own SDK, and tests use the fakes in [`fake`].
//! The crate depends on `std` only (ADR-003).
//!
//! ```
//! use penoos_ui_platform::fake::{FakeClock, MemoryStore};
//! use penoos_ui_platform::{Clock, KeyValueStore};
//!
//! let clock = FakeClock::new(1_000.0);
//! clock.advance(250.0);
//! assert_eq!(clock.now_ms(), 1_250.0);
//!
//! let store = MemoryStore::new();
//! store.set("theme", "dark").unwrap();
//! assert_eq!(store.get("theme").as_deref(), Some("dark"));
//! ```

pub mod fake;
mod keyboard;
mod network;
mod pointer;
mod storage;
mod timers;

use std::time::Duration;

pub use keyboard::{KeyListenerId, KeyPress, Keyboard};
pub use network::{Method, NetError, Network, Request, Response};
pub use pointer::{
    Drag, DragHandler, FocusHandler, Pointer, PointerListenerId, PointerPress, PressHandler,
};
pub use storage::{KeyValueStore, StorageError};
pub use timers::{TimerId, Timers};

/// A monotonic clock. Values are milliseconds from an arbitrary origin.
pub trait Clock {
    /// Returns the current time in milliseconds.
    fn now_ms(&self) -> f64;

    /// Returns the time elapsed since `since_ms`, saturating at zero.
    fn elapsed_since(&self, since_ms: f64) -> Duration {
        let ms = (self.now_ms() - since_ms).max(0.0);
        Duration::from_secs_f64(ms / 1_000.0)
    }
}
