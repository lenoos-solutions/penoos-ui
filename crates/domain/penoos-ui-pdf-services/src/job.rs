use crate::cancel::CancelToken;

/// Identifies a submitted job. Ids are unique within one [`Services`](crate::Services).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct JobId(pub(crate) u64);

impl JobId {
    /// The numeric value of the id.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// Work for the services. Page numbers are zero-based.
#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    /// Searches pages from `first_page`, for `page_count` pages or to the end. Emits a `Found`
    /// event for each page with matches, and a `Progress` event for each page searched. A page
    /// whose text cannot be read emits `PageFailed`, and the search goes on.
    Find {
        /// Text to search for. Must not be empty.
        query: String,
        /// Whether letter case must match.
        case_sensitive: bool,
        /// First page to search.
        first_page: usize,
        /// Pages to search, or `None` for every page from `first_page`.
        page_count: Option<usize>,
    },
    /// Rasterizes `page` at `scale` (1.0 is 72 dpi), in its own `/Rotate`. `rotation` turns the
    /// image clockwise by 0, 90, 180 or 270 degrees more. `scale` must be above 0 and at most 8.
    Render {
        /// Page to render.
        page: usize,
        /// Pixels per point.
        scale: f64,
        /// Extra clockwise rotation in degrees. `None` is 0.
        rotation: Option<u16>,
    },
    /// A thumbnail whose longest side is `max_side` pixels. Served from the worker's viewer cache.
    Thumbnail {
        /// Page to draw.
        page: usize,
        /// Longest side in pixels, from 1 to 2048.
        max_side: u32,
    },
    /// Resolves a link target the way `PdfViewer::link_target` does: `#<page>`, a named
    /// destination, or a URI. Nothing is opened.
    Navigate {
        /// Link target from the document.
        target: String,
    },
    /// Sets a text form field. Emits the whole file with the value written as an incremental
    /// update. The source bytes do not change.
    FormSet {
        /// Field name.
        field: String,
        /// New value.
        value: String,
    },
    /// Renders `pages` at `scale` at low priority, one `Rendered` event per page. A page that
    /// cannot be rendered emits `PageFailed`, and the job still finishes.
    Prefetch {
        /// Pages to render, in order.
        pages: Vec<usize>,
        /// Pixels per point, as for `Render`.
        scale: f64,
    },
}

/// What a submit returns: the job id, and a token that cancels the job.
#[derive(Clone, Debug)]
pub struct JobHandle {
    /// The job's id. Events carry it.
    pub id: JobId,
    /// Cancels the job. It stops at its next check, or never runs if it is still queued.
    pub cancel: CancelToken,
}

impl JobHandle {
    /// Requests cancellation of the job.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }
}
