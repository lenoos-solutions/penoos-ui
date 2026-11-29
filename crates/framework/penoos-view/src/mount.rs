//! Mount hooks: [`on_mount`] callbacks run once the nodes they were created for are in the tree.
//!
//! Hooks queued during a build wait until the outermost build finishes. Blocks and boundaries
//! finish by inserting their nodes, so they drain the queue. [`mount`](crate::mount) does not
//! drain, because the caller still has to attach the root. It calls
//! [`Mounted::run_mount_hooks`](crate::Mounted::run_mount_hooks) after attaching.

use std::cell::RefCell;
use std::collections::VecDeque;

type Hook = Box<dyn FnOnce()>;

#[derive(Default)]
struct Pending {
    depth: usize,
    hooks: VecDeque<Hook>,
}

thread_local! {
    static PENDING: RefCell<Pending> = RefCell::new(Pending::default());
}

/// Runs `f` once the current build has inserted its nodes into the tree.
///
/// Outside a build there is nothing to wait for, so `f` runs immediately.
pub fn on_mount(f: impl FnOnce() + 'static) {
    let hook: Hook = Box::new(f);
    let immediate = PENDING.with(|p| {
        let mut p = p.borrow_mut();
        if p.depth == 0 {
            Some(hook)
        } else {
            p.hooks.push_back(hook);
            None
        }
    });
    if let Some(hook) = immediate {
        hook();
    }
}

/// Marks a build in progress. Dropping the guard ends the build.
///
/// With `drain` set, the end of the outermost build runs the queued hooks. Without it, the
/// hooks stay queued until [`run_pending`] is called.
pub(crate) struct BuildGuard {
    drain: bool,
}

impl BuildGuard {
    pub(crate) fn enter(drain: bool) -> Self {
        PENDING.with(|p| p.borrow_mut().depth += 1);
        Self { drain }
    }
}

impl Drop for BuildGuard {
    fn drop(&mut self) {
        let outermost = PENDING.with(|p| {
            let mut p = p.borrow_mut();
            p.depth -= 1;
            p.depth == 0
        });
        if !outermost {
            return;
        }
        if std::thread::panicking() {
            // A failed build must not run hooks for nodes that were never inserted.
            let dropped = PENDING.with(|p| std::mem::take(&mut p.borrow_mut().hooks));
            drop(dropped);
        } else if self.drain {
            run_pending();
        }
    }
}

/// Drops queued hooks without running them. A server render calls it, because `on_mount` is for
/// the browser and a stale hook must not run during a later request on the same thread.
pub(crate) fn discard_pending() {
    let dropped = PENDING.with(|p| std::mem::take(&mut p.borrow_mut().hooks));
    drop(dropped);
}

/// Runs queued hooks in registration order until none remain. Hooks run with no borrow held,
/// so they may register further hooks or write signals.
pub(crate) fn run_pending() {
    loop {
        let next = PENDING.with(|p| p.borrow_mut().hooks.pop_front());
        match next {
            Some(hook) => hook(),
            None => break,
        }
    }
}
