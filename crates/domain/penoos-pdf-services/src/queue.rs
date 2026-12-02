use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use crate::cancel::CancelToken;
use crate::job::{Job, JobId};

/// The queue a job waits in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Priority {
    High,
    Low,
}

impl Job {
    /// The queue this job waits in.
    pub(crate) fn priority(&self) -> Priority {
        match self {
            Job::Thumbnail { .. } | Job::Prefetch { .. } => Priority::Low,
            Job::Find { .. } | Job::Render { .. } | Job::Navigate { .. } | Job::FormSet { .. } => {
                Priority::High
            }
        }
    }
}

/// A job waiting for a worker.
pub(crate) struct Queued {
    pub(crate) id: JobId,
    pub(crate) cancel: CancelToken,
    pub(crate) job: Job,
}

#[derive(Default)]
struct Lanes {
    high: VecDeque<Queued>,
    low: VecDeque<Queued>,
    closed: bool,
}

/// Two FIFO lanes. A worker takes the oldest high job, and a low job only when no high job waits.
#[derive(Default)]
pub(crate) struct Queue {
    lanes: Mutex<Lanes>,
    ready: Condvar,
}

impl Queue {
    pub(crate) fn push(&self, item: Queued, priority: Priority) {
        let mut lanes = self.lock();
        match priority {
            Priority::High => lanes.high.push_back(item),
            Priority::Low => lanes.low.push_back(item),
        }
        self.ready.notify_one();
    }

    /// Waits for the next job, or returns `None` once the queue is closed.
    pub(crate) fn pop(&self) -> Option<Queued> {
        let mut lanes = self.lock();
        loop {
            if lanes.closed {
                return None;
            }
            if let Some(item) = lanes.high.pop_front().or_else(|| lanes.low.pop_front()) {
                return Some(item);
            }
            lanes = self
                .ready
                .wait(lanes)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Removes the queued jobs that were cancelled, and returns their ids.
    pub(crate) fn remove_cancelled(&self) -> Vec<JobId> {
        let mut lanes = self.lock();
        let Lanes { high, low, .. } = &mut *lanes;
        let mut ids = Vec::new();
        for lane in [high, low] {
            lane.retain(|item| {
                let cancelled = item.cancel.is_cancelled();
                if cancelled {
                    ids.push(item.id);
                }
                !cancelled
            });
        }
        ids
    }

    /// Drops every queued job and wakes the workers so they exit.
    pub(crate) fn close(&self) {
        let mut lanes = self.lock();
        lanes.closed = true;
        lanes.high.clear();
        lanes.low.clear();
        self.ready.notify_all();
    }

    fn lock(&self) -> MutexGuard<'_, Lanes> {
        self.lanes.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: u64, job: Job) -> Queued {
        Queued {
            id: JobId(id),
            cancel: CancelToken::new(),
            job,
        }
    }

    fn thumbnail() -> Job {
        Job::Thumbnail {
            page: 0,
            max_side: 10,
        }
    }

    fn navigate() -> Job {
        Job::Navigate {
            target: "#0".to_owned(),
        }
    }

    #[test]
    fn a_high_job_is_taken_before_older_low_jobs() {
        let queue = Queue::default();
        queue.push(item(1, thumbnail()), Priority::Low);
        queue.push(item(2, thumbnail()), Priority::Low);
        queue.push(item(3, navigate()), Priority::High);
        assert_eq!(queue.pop().map(|q| q.id), Some(JobId(3)));
        assert_eq!(queue.pop().map(|q| q.id), Some(JobId(1)));
    }

    #[test]
    fn only_cancelled_jobs_are_removed_from_the_queue() {
        let queue = Queue::default();
        let cancelled = item(1, thumbnail());
        cancelled.cancel.cancel();
        queue.push(cancelled, Priority::Low);
        queue.push(item(2, navigate()), Priority::High);
        assert_eq!(queue.remove_cancelled(), vec![JobId(1)]);
        assert_eq!(queue.pop().map(|q| q.id), Some(JobId(2)));
    }
}
