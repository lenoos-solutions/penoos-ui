//! The `Timers` port on `setTimeout`. A timer cleared before it fires never runs.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use penoos_ui_platform::{TimerId, Timers};

use crate::timers::Timeout;

/// A `Timers` implementation over `setTimeout`.
///
/// A timer the browser refuses to schedule never runs its callback. Dropping `WebTimers` cancels
/// every timer still pending.
#[derive(Default)]
pub struct WebTimers {
    next_id: Cell<u64>,
    running: Rc<Cell<Option<u64>>>,
    pending: RefCell<HashMap<u64, Pending>>,
}

struct Pending {
    _timeout: Timeout,
    done: Rc<Cell<bool>>,
}

impl WebTimers {
    /// Creates a timer set with nothing scheduled.
    pub fn new() -> Self {
        Self::default()
    }

    /// Drops the timers that have run. This happens only outside a callback, so the closure that
    /// is running is never freed under its own feet.
    fn prune(&self) {
        self.pending
            .borrow_mut()
            .retain(|_, pending| !pending.done.get());
    }
}

impl Timers for WebTimers {
    fn set_timeout(&self, delay: Duration, callback: Box<dyn FnOnce()>) -> TimerId {
        self.prune();
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        let done = Rc::new(Cell::new(false));
        let (flag, running) = (Rc::clone(&done), Rc::clone(&self.running));
        let millis = u32::try_from(delay.as_millis()).unwrap_or(u32::MAX);
        let fire = move || {
            running.set(Some(id));
            callback();
            running.set(None);
            flag.set(true);
        };
        if let Ok(timeout) = Timeout::after(millis, fire) {
            self.pending.borrow_mut().insert(
                id,
                Pending {
                    _timeout: timeout,
                    done,
                },
            );
        }
        TimerId(id)
    }

    fn clear_timeout(&self, id: TimerId) {
        // A callback that clears its own timer is still running. It is pruned after it returns.
        if self.running.get() == Some(id.0) {
            return;
        }
        self.pending.borrow_mut().remove(&id.0);
    }
}
