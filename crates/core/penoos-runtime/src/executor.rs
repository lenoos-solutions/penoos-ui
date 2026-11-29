//! A single-threaded executor for futures that are not `Send`.
//!
//! Wake-ups go through a shared queue of task indices. That queue is `Send + Sync`, so the
//! standard [`Waker`] can be built without `unsafe`. The futures themselves stay on the thread
//! that owns the [`Executor`].

use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

type Task = Pin<Box<dyn Future<Output = ()>>>;

/// Indices of tasks that have been woken and are waiting to be polled.
type ReadyQueue = Arc<Mutex<VecDeque<usize>>>;

struct TaskWaker {
    index: usize,
    ready: ReadyQueue,
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        if let Ok(mut queue) = self.ready.lock() {
            if !queue.contains(&self.index) {
                queue.push_back(self.index);
            }
        }
    }
}

/// Runs spawned futures on the current thread.
///
/// Tasks start ready. [`Executor::run_until_idle`] polls every ready task until none is left
/// ready, so a task that waits on something external stays parked until its waker fires.
#[derive(Default)]
pub struct Executor {
    tasks: Vec<Option<Task>>,
    ready: ReadyQueue,
}

impl Executor {
    /// Creates an executor with no tasks.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a future and marks it ready to be polled.
    pub fn spawn<F>(&mut self, future: F)
    where
        F: Future<Output = ()> + 'static,
    {
        let index = self.tasks.len();
        self.tasks.push(Some(Box::pin(future)));
        if let Ok(mut queue) = self.ready.lock() {
            queue.push_back(index);
        }
    }

    /// Polls ready tasks until none is ready. Returns the number of polls performed.
    ///
    /// Finished tasks are dropped. Tasks that return `Pending` are polled again only after
    /// their waker fires.
    pub fn run_until_idle(&mut self) -> usize {
        let mut polls = 0;
        loop {
            let next = match self.ready.lock() {
                Ok(mut queue) => queue.pop_front(),
                Err(_) => None,
            };
            let Some(index) = next else {
                return polls;
            };
            let Some(slot) = self.tasks.get_mut(index) else {
                continue;
            };
            let Some(task) = slot.as_mut() else {
                continue;
            };
            let waker = Waker::from(Arc::new(TaskWaker {
                index,
                ready: Arc::clone(&self.ready),
            }));
            let mut cx = Context::from_waker(&waker);
            polls += 1;
            if task.as_mut().poll(&mut cx).is_ready() {
                *slot = None;
            }
        }
    }

    /// Returns the number of tasks that have not finished.
    pub fn pending_tasks(&self) -> usize {
        self.tasks.iter().filter(|slot| slot.is_some()).count()
    }
}

/// Polls a future to completion on the current thread, parking between polls.
///
/// This blocks until the future is ready. Use it for tests and for entry points that have no
/// outer event loop. It does not drive other spawned tasks.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::park(),
        }
    }
}

struct ThreadWaker(std::thread::Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}
