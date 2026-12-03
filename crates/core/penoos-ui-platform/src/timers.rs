//! Timer port: one-shot timeouts that run a callback after a delay.
//!
//! Backends map it to `setTimeout`, a thread timer, or a test clock. A timer cleared before it
//! fires never runs its callback.

use std::time::Duration;

/// Identifies a scheduled timeout, so that it can be cleared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TimerId(pub u64);

/// Schedules one-shot callbacks.
pub trait Timers {
    /// Runs `callback` once after `delay`, and returns the id that clears it.
    fn set_timeout(&self, delay: Duration, callback: Box<dyn FnOnce()>) -> TimerId;

    /// Stops a timer. Clearing a timer that already ran or was cleared does nothing.
    fn clear_timeout(&self, id: TimerId);
}
