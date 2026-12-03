use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::thread::JoinHandle;
use std::time::Duration;

use penoos_ui_pdf_core::Limits;

use crate::cancel::CancelToken;
use crate::event::Event;
use crate::job::{Job, JobHandle, JobId};
#[cfg(not(target_arch = "wasm32"))]
use crate::queue::{Queue, Queued};
use crate::store::Store;
use crate::worker::{Ctx, Worker};

/// Workers used when a host does not choose a count.
pub const DEFAULT_WORKERS: usize = 2;

/// Bytes of pixels and file output that may wait for the host. A job that would exceed it fails.
pub const DEFAULT_EVENT_BUDGET: usize = 256 * 1024 * 1024;

/// Runs PDF jobs for one file. See the crate docs for the model.
pub struct Services {
    store: Arc<Store>,
    shutdown: CancelToken,
    next_id: AtomicU64,
    exec: Executor,
}

enum Executor {
    /// Jobs run inside `submit`, on the calling thread. Each job opens its own worker, so no
    /// viewer outlives the call and `Services` stays `Send`.
    Inline { bytes: Arc<[u8]>, limits: Limits },
    #[cfg(not(target_arch = "wasm32"))]
    Threads {
        queue: Arc<Queue>,
        handles: Vec<JoinHandle<()>>,
    },
}

impl Executor {
    /// Closes the queue and waits for the worker threads to exit.
    fn join(&mut self) {
        match self {
            Executor::Inline { .. } => {}
            #[cfg(not(target_arch = "wasm32"))]
            Executor::Threads { queue, handles } => {
                queue.close();
                for handle in handles.drain(..) {
                    let _ = handle.join();
                }
            }
        }
    }
}

impl Services {
    /// Starts `workers` threads (at least one) over `bytes`. The file is opened inside each worker
    /// when a job first needs it, so a bad file is reported by the jobs as `Failed`, not here.
    ///
    /// On wasm32, where there are no threads, this is the same as [`Services::inline`].
    pub fn open(bytes: Arc<[u8]>, limits: Limits, workers: usize) -> io::Result<Self> {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = workers;
            Ok(Self::inline(bytes, limits))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let store = Arc::new(Store::new(DEFAULT_EVENT_BUDGET));
            let queue = Arc::new(Queue::default());
            let shutdown = CancelToken::new();
            let handles =
                crate::pool::spawn(workers.max(1), bytes, limits, &queue, &store, &shutdown)?;
            Ok(Self::new(
                store,
                shutdown,
                Executor::Threads { queue, handles },
            ))
        }
    }

    /// Runs every job synchronously inside [`Services::submit`], with the same events as the
    /// threaded mode. Nothing runs after `submit` returns, so jobs cannot be cancelled while they
    /// run. Each whole-file job (thumbnail, navigate, form set) opens the file again.
    pub fn inline(bytes: Arc<[u8]>, limits: Limits) -> Self {
        Self::new(
            Arc::new(Store::new(DEFAULT_EVENT_BUDGET)),
            CancelToken::new(),
            Executor::Inline { bytes, limits },
        )
    }

    fn new(store: Arc<Store>, shutdown: CancelToken, exec: Executor) -> Self {
        Self {
            store,
            shutdown,
            next_id: AtomicU64::new(0),
            exec,
        }
    }

    /// Queues `job` and returns its handle at once. In inline mode the job has run when this
    /// returns.
    pub fn submit(&self, job: Job) -> JobHandle {
        let id = JobId(self.next_id.fetch_add(1, Ordering::Relaxed) + 1);
        let cancel = CancelToken::new();
        match &self.exec {
            Executor::Inline { bytes, limits } => {
                let ctx = Ctx {
                    id,
                    cancel: &cancel,
                    shutdown: &self.shutdown,
                    store: &self.store,
                };
                Worker::new(Arc::clone(bytes), *limits).run(&ctx, job);
            }
            #[cfg(not(target_arch = "wasm32"))]
            Executor::Threads { queue, .. } => {
                let priority = job.priority();
                let item = Queued {
                    id,
                    cancel: cancel.clone(),
                    job,
                };
                queue.push(item, priority);
            }
        }
        JobHandle { id, cancel }
    }

    /// Takes every event queued so far, in emission order. Cancelled jobs that were still queued
    /// are removed here, and each gets a `Cancelled` event. Never blocks.
    pub fn poll(&self) -> Vec<Event> {
        self.drop_cancelled_queued();
        self.store.drain()
    }

    /// Takes the oldest queued event of `id`, waiting up to `timeout` for one. Returns `None` when
    /// none arrives in time. Events of other jobs stay queued for [`Services::poll`].
    pub fn wait(&self, id: JobId, timeout: Duration) -> Option<Event> {
        self.drop_cancelled_queued();
        self.store.take(id, timeout)
    }

    /// Sets the bytes that pixel and file-output events may occupy while they wait for the host.
    pub fn set_event_budget(&self, bytes: usize) {
        self.store.set_budget(bytes);
    }

    fn drop_cancelled_queued(&self) {
        match &self.exec {
            Executor::Inline { .. } => {}
            #[cfg(not(target_arch = "wasm32"))]
            Executor::Threads { queue, .. } => {
                for id in queue.remove_cancelled() {
                    self.store.push(Event::Cancelled { id });
                }
            }
        }
    }
}

impl Drop for Services {
    /// Cancels every job, drops the queued ones, and joins the workers.
    fn drop(&mut self) {
        self.shutdown.cancel();
        self.exec.join();
    }
}
