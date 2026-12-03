use std::mem::size_of;

use penoos_ui_pdf_core::{LinkDest, Match};
use penoos_ui_pdf_render::RasterImage;

use crate::job::JobId;

/// A result or progress report for one job. Every job ends with exactly one of `Finished`,
/// `Cancelled` or `Failed`. `PageFailed` reports one page and does not end the job.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// `done` of `total` pages are handled.
    Progress {
        /// The job.
        id: JobId,
        /// Pages handled so far.
        done: usize,
        /// Pages the job will handle.
        total: usize,
    },
    /// The matches on one page, in page order. Emitted only for pages with matches.
    Found {
        /// The job.
        id: JobId,
        /// Matches on the page. Each carries its page number.
        matches: Vec<Match>,
    },
    /// A rendered page, from `Render` or `Prefetch`.
    Rendered {
        /// The job.
        id: JobId,
        /// The page.
        page: usize,
        /// The pixels.
        image: RasterImage,
    },
    /// A thumbnail, from `Thumbnail`.
    Thumbnail {
        /// The job.
        id: JobId,
        /// The page.
        page: usize,
        /// The pixels.
        image: RasterImage,
    },
    /// Where a link target leads, from `Navigate`.
    Navigated {
        /// The job.
        id: JobId,
        /// The classified target.
        dest: LinkDest,
    },
    /// The whole file with the form value written as an incremental update, from `FormSet`.
    FormWritten {
        /// The job.
        id: JobId,
        /// The updated file.
        bytes: Vec<u8>,
    },
    /// A page of a `Find` or `Prefetch` job could not be read or rendered. The job goes on with
    /// its other pages, and it still ends with `Finished` (or `Cancelled`). Find emits it when the
    /// page's text cannot be read, and prefetch when the page cannot be rendered.
    PageFailed {
        /// The job.
        id: JobId,
        /// The zero-based page.
        page: usize,
        /// Why the page failed.
        error: String,
    },
    /// The job failed. No `Finished` event follows.
    Failed {
        /// The job.
        id: JobId,
        /// Why it failed.
        error: String,
    },
    /// The job was cancelled, or removed while queued. No `Finished` event follows.
    Cancelled {
        /// The job.
        id: JobId,
    },
    /// The job completed. It is the last event of a job that succeeded.
    Finished {
        /// The job.
        id: JobId,
    },
}

impl Event {
    /// The job this event belongs to.
    pub fn id(&self) -> JobId {
        match self {
            Event::Progress { id, .. }
            | Event::Found { id, .. }
            | Event::Rendered { id, .. }
            | Event::Thumbnail { id, .. }
            | Event::Navigated { id, .. }
            | Event::FormWritten { id, .. }
            | Event::PageFailed { id, .. }
            | Event::Failed { id, .. }
            | Event::Cancelled { id }
            | Event::Finished { id } => *id,
        }
    }

    /// Bytes of pixels, file output or matches that count against the event budget.
    pub(crate) fn payload_bytes(&self) -> usize {
        match self {
            Event::Rendered { image, .. } | Event::Thumbnail { image, .. } => image.pixels.len(),
            Event::FormWritten { bytes, .. } => bytes.len(),
            Event::Found { matches, .. } => matches.len() * size_of::<Match>(),
            _ => 0,
        }
    }
}
