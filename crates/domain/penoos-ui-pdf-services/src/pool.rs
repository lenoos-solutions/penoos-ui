use std::io;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use penoos_ui_pdf_core::Limits;

use crate::cancel::CancelToken;
use crate::queue::Queue;
use crate::store::Store;
use crate::worker::{Ctx, Worker};

/// Starts `count` workers. Each owns a `Worker` and serves the queue until it closes. If a thread
/// cannot be started, the queue is closed so the workers already started exit.
pub(crate) fn spawn(
    count: usize,
    bytes: Arc<[u8]>,
    limits: Limits,
    queue: &Arc<Queue>,
    store: &Arc<Store>,
    shutdown: &CancelToken,
) -> io::Result<Vec<JoinHandle<()>>> {
    let mut handles = Vec::with_capacity(count);
    for index in 0..count {
        let (bytes, worker_queue) = (Arc::clone(&bytes), Arc::clone(queue));
        let (worker_store, worker_shutdown) = (Arc::clone(store), shutdown.clone());
        let spawned = thread::Builder::new()
            .name(format!("penoos-pdf-worker-{index}"))
            .spawn(move || {
                let mut worker = Worker::new(bytes, limits);
                while let Some(item) = worker_queue.pop() {
                    let ctx = Ctx {
                        id: item.id,
                        cancel: &item.cancel,
                        shutdown: &worker_shutdown,
                        store: &worker_store,
                    };
                    worker.run(&ctx, item.job);
                }
            });
        match spawned {
            Ok(handle) => handles.push(handle),
            Err(error) => {
                queue.close();
                return Err(error);
            }
        }
    }
    Ok(handles)
}
