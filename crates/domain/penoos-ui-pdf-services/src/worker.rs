use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use penoos_ui_pdf_core::{Document, Limits, PdfError};
use penoos_ui_pdf_viewer::PdfViewer;

use crate::cancel::CancelToken;
use crate::event::Event;
use crate::job::{Job, JobId};
use crate::ops;
use crate::rotate::quarter_turns;
use crate::store::{Reservation, Store};

/// Why a job stopped before its `Finished` event.
pub(crate) enum Stop {
    Cancelled,
    Failed(String),
}

impl From<PdfError> for Stop {
    fn from(error: PdfError) -> Self {
        Stop::Failed(error.to_string())
    }
}

/// What a running job reads and writes: its id, its cancel token, the service's shutdown token,
/// and the event store.
pub(crate) struct Ctx<'a> {
    pub(crate) id: JobId,
    pub(crate) cancel: &'a CancelToken,
    pub(crate) shutdown: &'a CancelToken,
    pub(crate) store: &'a Store,
}

impl Ctx<'_> {
    /// Stops the job when it was cancelled or the service is shutting down.
    pub(crate) fn check(&self) -> Result<(), Stop> {
        if self.cancel.is_cancelled() || self.shutdown.is_cancelled() {
            Err(Stop::Cancelled)
        } else {
            Ok(())
        }
    }

    pub(crate) fn emit(&self, event: Event) {
        self.store.push(event);
    }

    /// Emits a result that holds pixels or file bytes. The job is checked for cancellation first,
    /// and the result is refused when the event budget is full.
    pub(crate) fn emit_payload(&self, event: Event) -> Result<(), Stop> {
        self.check()?;
        self.store.push_payload(event).map_err(Stop::Failed)
    }

    /// Holds `bytes` of the event budget for a result about to be made. Nothing is rasterized
    /// unless the bytes fit.
    pub(crate) fn reserve(&self, bytes: usize) -> Result<Reservation<'_>, Stop> {
        self.store.reserve(bytes).map_err(Stop::Failed)
    }

    /// Emits the result made under `reservation`. A cancelled job releases the reservation and
    /// emits nothing.
    pub(crate) fn emit_reserved(
        &self,
        event: Event,
        reservation: Reservation<'_>,
    ) -> Result<(), Stop> {
        self.check()?;
        self.store
            .push_reserved(event, reservation)
            .map_err(Stop::Failed)
    }
}

/// The per-worker state: the file bytes, the limits, and a viewer opened on first use.
pub(crate) struct Worker {
    bytes: Arc<[u8]>,
    limits: Limits,
    viewer: Option<PdfViewer>,
}

impl Worker {
    pub(crate) fn new(bytes: Arc<[u8]>, limits: Limits) -> Self {
        Self {
            bytes,
            limits,
            viewer: None,
        }
    }

    /// Runs `job` and emits exactly one terminal event for it.
    pub(crate) fn run(&mut self, ctx: &Ctx<'_>, job: Job) {
        let terminal = match catch_unwind(AssertUnwindSafe(|| self.execute(ctx, job))) {
            Ok(Ok(())) => Event::Finished { id: ctx.id },
            Ok(Err(Stop::Cancelled)) => Event::Cancelled { id: ctx.id },
            Ok(Err(Stop::Failed(error))) => Event::Failed { id: ctx.id, error },
            Err(_) => {
                self.viewer = None;
                Event::Failed {
                    id: ctx.id,
                    error: "the PDF job panicked".to_owned(),
                }
            }
        };
        ctx.emit(terminal);
    }

    fn execute(&mut self, ctx: &Ctx<'_>, job: Job) -> Result<(), Stop> {
        ctx.check()?;
        match job {
            Job::Find {
                query,
                case_sensitive,
                first_page,
                page_count,
            } => {
                let doc = Document::open(&self.bytes, self.limits)?;
                ops::find(
                    &doc,
                    &self.limits,
                    ctx,
                    &query,
                    case_sensitive,
                    first_page,
                    page_count,
                )
            }
            Job::Render {
                page,
                scale,
                rotation,
            } => {
                let quarters = quarter_turns(rotation).map_err(Stop::Failed)?;
                let doc = Document::open(&self.bytes, self.limits)?;
                ops::render(&doc, &self.limits, ctx, page, scale, quarters)
            }
            Job::Prefetch { pages, scale } => {
                let doc = Document::open(&self.bytes, self.limits)?;
                ops::prefetch(&doc, &self.limits, ctx, &pages, scale)
            }
            Job::Thumbnail { page, max_side } => {
                let image = self.viewer()?.thumbnail(page, max_side)?;
                ctx.emit_payload(Event::Thumbnail {
                    id: ctx.id,
                    page,
                    image,
                })
            }
            Job::Navigate { target } => {
                let dest = self.viewer()?.link_target(&target);
                ctx.emit(Event::Navigated { id: ctx.id, dest });
                Ok(())
            }
            Job::FormSet { field, value } => {
                let bytes = self.viewer()?.set_field_value(&field, &value)?;
                ctx.emit_payload(Event::FormWritten { id: ctx.id, bytes })
            }
        }
    }

    /// The viewer for whole-file jobs. It shares the worker's bytes, so no copy is made.
    fn viewer(&mut self) -> Result<&PdfViewer, Stop> {
        if self.viewer.is_none() {
            self.viewer = Some(PdfViewer::open_shared(
                Arc::clone(&self.bytes),
                self.limits,
            )?);
        }
        self.viewer
            .as_ref()
            .ok_or_else(|| Stop::Failed("the viewer is not open".to_owned()))
    }
}
