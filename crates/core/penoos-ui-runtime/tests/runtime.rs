//! Executor scheduling, waker behaviour, and the error boundary.

use penoos_ui_runtime::{BoundaryError, Executor, block_on, guard};
use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

/// A future that stays pending until [`Gate::open`] is called, then wakes the waiting task.
#[derive(Clone, Default)]
struct Gate {
    state: Arc<Mutex<(bool, Option<Waker>)>>,
}

impl Gate {
    fn open(&self) {
        let mut state = self.state.lock().unwrap();
        state.0 = true;
        if let Some(waker) = state.1.take() {
            waker.wake();
        }
    }
}

impl Future for Gate {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut state = self.state.lock().unwrap();
        if state.0 {
            Poll::Ready(())
        } else {
            state.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

#[test]
fn spawned_tasks_run_in_spawn_order() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut executor = Executor::new();
    for name in ["a", "b", "c"] {
        let log = log.clone();
        executor.spawn(async move { log.borrow_mut().push(name) });
    }
    assert_eq!(executor.run_until_idle(), 3);
    assert_eq!(*log.borrow(), ["a", "b", "c"]);
    assert_eq!(executor.pending_tasks(), 0);
}

#[test]
fn parked_task_stays_parked_until_another_task_wakes_it() {
    let gate = Gate::default();
    let finished = Rc::new(RefCell::new(false));
    let mut executor = Executor::new();

    let waiter = gate.clone();
    let flag = finished.clone();
    executor.spawn(async move {
        waiter.await;
        *flag.borrow_mut() = true;
    });

    // Only the first poll runs: the waiter is parked and nothing else is ready.
    assert_eq!(executor.run_until_idle(), 1);
    assert!(!*finished.borrow());
    assert_eq!(executor.pending_tasks(), 1);

    let opener = gate.clone();
    executor.spawn(async move { opener.open() });
    // The opener runs, then the woken waiter is polled once and completes.
    assert_eq!(executor.run_until_idle(), 2);
    assert!(*finished.borrow());
    assert_eq!(executor.pending_tasks(), 0);
}

#[test]
fn block_on_resumes_when_woken_from_another_thread() {
    let gate = Gate::default();
    let opener = gate.clone();
    let handle = std::thread::spawn(move || opener.open());
    block_on(gate);
    handle.join().unwrap();
}

#[test]
fn guard_passes_through_success_and_reports_failure() {
    assert_eq!(guard(|| Ok::<_, String>(7)), Ok(7));
    assert_eq!(
        guard(|| Err::<i32, _>("bad input".to_string())),
        Err(BoundaryError::Failed("bad input".to_string()))
    );
}

#[test]
fn guard_converts_a_panic_into_an_error_with_its_message() {
    let result = guard(|| -> Result<i32, String> { panic!("boom") });
    assert_eq!(result, Err(BoundaryError::Panicked("boom".to_string())));
}
