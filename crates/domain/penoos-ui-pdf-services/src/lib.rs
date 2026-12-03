//! Cancelable PDF jobs on background workers.
//!
//! A host opens a [`Services`] over the file bytes and submits [`Job`]s. Each submit returns a
//! [`JobHandle`] at once. Results arrive as [`Event`]s, which the host drains with
//! [`Services::poll`] or waits for with [`Services::wait`]. The UI thread never parses or
//! rasterizes.
//!
//! Workers are a `std::thread` pool, two by default. The file bytes are one `Arc<[u8]>` that every
//! worker shares. A parsed document borrows those bytes, so each worker opens the document inside
//! its own thread. Each worker also keeps a `PdfViewer`, opened on first use over the same bytes,
//! for the jobs that need the whole file: thumbnails, link targets and form writes.
//! Jobs wait in two queues. High priority holds Find, Render, Navigate and FormSet. Low priority
//! holds Thumbnail and Prefetch. A worker always takes a high job first.
//!
//! Every job checks its [`CancelToken`] between pages and before it emits a result. A cancelled
//! queued job is removed when the host polls and never runs. Each job ends with one terminal
//! event: `Finished`, `Cancelled`, or `Failed`. Its events keep their order. A find or prefetch
//! reports one page that fails as `PageFailed` and goes on with the other pages.
//!
//! Pixels and form output count against an event budget, 256 MiB by default. A render reserves
//! its pixel bytes from the page's size before it rasterizes, so an over-budget render fails
//! without drawing. A job whose result would exceed the budget fails with a message, and it does
//! not buffer.
//!
//! On wasm32 there are no threads. [`Services::inline`] runs each job inside `submit`, and
//! [`Services::open`] does the same there. In the browser, `WorkerServices` (wasm32 only) runs the
//! jobs in a module Web Worker instead, and the file bytes move to it once. See `web/README`.
//!
//! Dropping a [`Services`] cancels every job and joins its workers.

#[cfg(not(target_arch = "wasm32"))]
mod pool;
#[cfg(not(target_arch = "wasm32"))]
mod queue;
mod services;

mod cancel;
mod event;
mod job;
mod ops;
mod rotate;
mod store;
mod worker;

#[cfg(target_arch = "wasm32")]
mod web_codec;
#[cfg(target_arch = "wasm32")]
mod web_worker;

pub use cancel::CancelToken;
pub use event::Event;
pub use job::{Job, JobHandle, JobId};
pub use penoos_ui_pdf_core::{Limits, LinkDest, Match, PdfError};
pub use penoos_ui_pdf_render::RasterImage;
pub use services::{DEFAULT_EVENT_BUDGET, DEFAULT_WORKERS, Services};
#[cfg(target_arch = "wasm32")]
pub use web_worker::{WorkerServices, pdf_worker_main};
