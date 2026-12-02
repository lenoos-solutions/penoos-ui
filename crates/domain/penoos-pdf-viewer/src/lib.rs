//! Renderer-neutral PDF viewer state.
//!
//! The viewer does not paint: a canvas, GPU or native backend paints `CanvasPage` values. It owns
//! the page order, zoom, search, modes, links, annotations, the table of contents and read-only
//! form fields. Every operation is bounded and no HTML or PDF script is executed.
//!
//! [`PdfViewer::render_visible`] is the one pixel path: it rasterizes the pages in view with
//! `penoos-pdf-render`. Files come in through [`PdfViewer::open_bytes`] (whole file) or
//! [`PdfViewer::open_streamed`] (a [`PageSource`] read by range).
//!
//! The view has a zoom and a pan in every [`PageMode`]. [`PdfViewer::pointer`] turns pointer
//! events into pan, pinch, and double-tap, and [`PdfViewer::screen_origin_of`] tells a painter
//! where each page is on screen.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;

use penoos_pdf_core::{
    page_text, write_incremental_update, Document, Limits, Page, PdfDocument, PdfError, SearchHit,
};
use penoos_pdf_render::{render_page, render_page_with_layers, RasterImage};

use cache::{PageCache, PageKey};
use page_turn::{Contact, PointerTurn};

mod annot;
mod book;
mod cache;
mod flip;
mod notebook;
mod page_turn;
mod stream;
mod transition;
mod turn;
mod viewport;
mod watermark;

pub use annot::{HighlightStroke, PopupState};
pub use book::{CurlPose, PageKind, RigidPose};
pub use cache::CacheStats;
pub use flip::{
    dual_geometry, flip_frames, sheet_geometry, DualPose, FlipDirection, FlipState, Leaf,
    SheetPose, Side, MAX_FLIP_FRAMES,
};
pub use notebook::{notebook_layout, NoteColumn, NoteRegion};
pub use penoos_pdf_core::{
    classify_uri, AnnotationSpec, Attachment, Destination, FieldKind, FormField, Layer, LinkDest,
    LinkTarget, OutlineItem, PageAnnotation, Rgb, ShapeKind, SignatureStatus, Unverified,
};
use stream::{load_geometry, read_geometry, settle, ChunkedBuffer};
pub use stream::{PageSource, RangeStats};
pub use transition::{card_offsets, crossfade, slide_offsets, CardPose, Easing, Transition};
pub use turn::{
    Direction, Grab, NotebookDrag, PageEdge, PageRect, TurnDrag, TurnEvent, TurnFaces,
    DEFAULT_GRAB_FRACTION, MAX_GRAB_FRACTION,
};
use viewport::{fit_page_zoom, fit_width_zoom};
pub use viewport::{
    wheel_factor, Gesture, GestureState, Pointer, Viewport, DOUBLE_TAP_MS, DOUBLE_TAP_PX, MAX_ZOOM,
    MIN_ZOOM,
};
pub use watermark::{Watermark, WatermarkPlacement};

/// Most quads in one highlight stroke the viewer collects.
const MAX_HIGHLIGHT_QUADS: usize = 1024;

/// Thumbnails kept in the cache. The least recently used one is dropped first.
const THUMBNAIL_CACHE_ENTRIES: usize = 32;
/// Longest side a thumbnail may ask for, in pixels.
const MAX_THUMBNAIL_SIDE: u32 = 2048;

/// Page layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageMode {
    /// One page at a time, vertical.
    SingleVertical,
    /// One page at a time, horizontal.
    SingleHorizontal,
    /// Two pages side by side.
    Dual,
    /// Cover and two-page spreads like a book.
    Book,
    /// Every page in an animated presentation.
    Presentation,
    /// Notebook cards, not a continuous page strip.
    Notebook,
    /// Continuous vertically. The same column as [`PageMode::Continuous`].
    ContinuousVertical,
    /// Continuous vertically, with the column from [`PdfViewer::layout`] and the window from
    /// [`PdfViewer::visible_range`].
    Continuous,
    /// Continuous horizontally.
    ContinuousHorizontal,
    /// Full-size slides with no page chrome.
    Slide,
    /// Card carousel.
    Card,
}

/// Page turn animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlipEffect {
    /// No animation. A turn completes at once.
    None,
    /// Curl from the lower-right corner, drawn from a [`SheetPose`].
    Curl,
    /// Slide with a shadow, drawn from [`slide_offsets`].
    Slide,
    /// A book turn about the spine, drawn from a [`SheetPose`], or a [`DualPose`] in Dual and Book
    /// modes.
    Book,
}

/// What a painter draws for a turn in progress. [`PdfViewer::flip_frame`] picks the variant from
/// the flip effect, the page mode and reduced motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlipFrame {
    /// One sheet turning about the spine.
    Sheet(SheetPose),
    /// A spread turning across the centre spine.
    Spread(DualPose),
    /// A soft leaf of a pointer turn: a base and a crease. The painter reflects the part beyond the
    /// crease across it. See [`CurlPose`].
    Curl(CurlPose),
    /// A rigid leaf of a pointer turn: a hard cover or a divider. See [`RigidPose`].
    Rigid(RigidPose),
    /// A notebook drag: the outgoing page and the incoming page, as vertical offsets in device
    /// units from the page's rest position. The incoming page starts one page height below and moves
    /// the same distance as the outgoing page, so `incoming_y - outgoing_y` is the page height.
    Notebook {
        /// Offset of the outgoing page.
        outgoing_y: f64,
        /// Offset of the incoming page.
        incoming_y: f64,
    },
    /// Slide offsets in device units, outgoing then incoming.
    Slide {
        /// Offset of the outgoing page.
        outgoing_x: f64,
        /// Offset of the incoming page.
        incoming_x: f64,
    },
    /// The card-stack turn of [`PageMode::Card`].
    Card(CardPose),
    /// The reduced-motion crossfade. Opacities sum to 1.
    Crossfade {
        /// Opacity of the outgoing page.
        outgoing: f64,
        /// Opacity of the incoming page.
        incoming: f64,
    },
}

/// A page ready for a canvas or native painter.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasPage {
    /// Page index in the PDF.
    pub page: usize,
    /// Width in points.
    pub width: f64,
    /// Height in points.
    pub height: f64,
    /// Scale from points to output pixels.
    pub scale: f64,
    /// Text of the text layer. Empty for a blank page.
    pub text: String,
    /// Whether the page is a divider, which shows no content. Its render is plain white.
    pub blank: bool,
}

/// A bookmark entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bookmark {
    /// Title.
    pub title: String,
    /// Page index.
    pub page: usize,
}

/// The position and size of one page on screen, in device units at the current scale. The position
/// includes the pan and the centring of content smaller than the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageSlot {
    /// Page index in the PDF.
    pub index: usize,
    /// Distance from the left edge of the view.
    pub left: f64,
    /// Distance from the top of the view.
    pub top: f64,
    /// Height after `/Rotate` and zoom.
    pub height: f64,
    /// Width after `/Rotate` and zoom.
    pub width: f64,
}

/// Counts of thumbnail requests served from the cache and rendered afresh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThumbnailStats {
    /// Requests answered from the cache.
    pub hits: usize,
    /// Requests that rendered the page.
    pub renders: usize,
}

/// Rendered thumbnails keyed by page and longest side, least recently used first.
#[derive(Default)]
struct ThumbnailCache {
    entries: Vec<((usize, u32), RasterImage)>,
    stats: ThumbnailStats,
}

/// The pages prefetched around the current view, in pages (spreads in Dual and Book).
///
/// The window is the view plus `before` pages on one side and `after` on the other. Pages in the
/// window are rendered by [`PdfViewer::prefetch_step`] and kept in the page cache; pages outside
/// it are dropped from the cache on navigation. The default is one page before and two after,
/// because readers mostly move forward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrefetchWindow {
    /// Pages before the view. Default 1.
    pub before: usize,
    /// Pages after the view. Default 2.
    pub after: usize,
}

impl Default for PrefetchWindow {
    fn default() -> Self {
        Self {
            before: 1,
            after: 2,
        }
    }
}

/// Where the bytes of the file come from, for rendering.
enum Backing {
    /// Opened from a parsed `PdfDocument`, so there are no bytes to render.
    None,
    /// The whole file, shared with the caller.
    Bytes(Arc<[u8]>),
    /// A streamed file. Renders read the byte ranges they need into `sparse`. `bytes` holds the
    /// whole file, and is filled only when a call needs every byte (see `PdfViewer::file_bytes`).
    Source {
        source: Box<dyn PageSource>,
        size: u64,
        sparse: RefCell<ChunkedBuffer>,
        bytes: OnceCell<Vec<u8>>,
    },
}

/// Viewer state.
pub struct PdfViewer {
    doc: PdfDocument,
    /// `/Rotate` of each page, in degrees. Empty when the file was not parsed with `penoos-pdf-core`.
    rotations: Vec<i64>,
    backing: Backing,
    current: usize,
    /// Zoom and pan. The pan is kept clamped to the content (see [`PdfViewer::settle`]).
    viewport: Viewport,
    /// True while Presentation and Notebook show the page fitted to the view. A zoom or gesture
    /// ends the fit and freezes the fitted scale into `viewport`.
    fit_follows: bool,
    gestures: GestureState,
    mode: PageMode,
    flip: FlipEffect,
    flip_state: Option<FlipState>,
    transition: Transition,
    reduced_motion: bool,
    searches: Vec<SearchHit>,
    search_index: usize,
    bookmarks: Vec<Bookmark>,
    fields: Vec<FormField>,
    viewport_height: f64,
    viewport_width: f64,
    limits: Limits,
    thumbnails: RefCell<ThumbnailCache>,
    /// Rendered pages for the view and its prefetch window (see [`PdfViewer::render_page_cached`]).
    cache: RefCell<PageCache>,
    prefetch: PrefetchWindow,
    popup: Option<PopupState>,
    highlights: Vec<HighlightStroke>,
    watermark: Option<Watermark>,
    /// Layer visibility set by [`PdfViewer::set_layer_visible`], keyed by layer index.
    layer_overrides: BTreeMap<usize, bool>,
    /// Kinds of the pages that are not [`PageKind::Soft`], keyed by page.
    page_kinds: BTreeMap<usize, PageKind>,
    /// Share of the page diagonal that a grab zone spans. See [`PdfViewer::set_grab_fraction`].
    grab_fraction: f64,
    /// The pointer turn in progress, if any.
    turn: Option<PointerTurn>,
    /// Pointers that are down, as the page turn sees them.
    contacts: Vec<Contact>,
}

/// The axis that pages are stacked along.
#[derive(Clone, Copy)]
enum Axis {
    Vertical,
    Horizontal,
}

impl PdfViewer {
    /// Opens `doc` at page 0. The viewer has no file bytes, so [`PdfViewer::render_visible`] and
    /// the outline, link, destination, form and thumbnail reads are empty or fail.
    pub fn open(doc: PdfDocument) -> Self {
        let fields = legacy_fields(&doc);
        Self::from_parts(doc, Vec::new(), Backing::None, fields, Limits::default())
    }

    /// Parses a whole file in memory and opens it at page 0. Rendering works. The bytes are moved
    /// into a shared buffer; use [`PdfViewer::open_shared`] to keep one copy across viewers.
    pub fn open_bytes(bytes: Vec<u8>, limits: Limits) -> Result<Self, PdfError> {
        Self::open_shared(Arc::from(bytes), limits)
    }

    /// Like [`PdfViewer::open_bytes`], but the viewer shares `bytes` instead of copying them. Each
    /// clone of the `Arc` is one reference, so many viewers over one file hold one allocation.
    pub fn open_shared(bytes: Arc<[u8]>, limits: Limits) -> Result<Self, PdfError> {
        let doc = PdfDocument::parse(&bytes, limits)?;
        let rotations = read_geometry(&bytes, limits)
            .map(|geometry| geometry.pages.iter().map(|page| page.rotate).collect())
            .unwrap_or_default();
        let fields = Document::open(&bytes, limits)
            .map(|file| file.form_fields())
            .unwrap_or_default();
        Ok(Self::from_parts(
            doc,
            rotations,
            Backing::Bytes(bytes),
            fields,
            limits,
        ))
    }

    /// Opens a file of `size` bytes that is read through `source` by range.
    ///
    /// Opening reads the header and the last 64 KiB, and more of the file only when the parse needs
    /// it. Page geometry is exact. Text, annotations, search and form fields are empty, because they
    /// come from a full-file parse at open. A render reads the byte ranges of its page: the page
    /// tree, the content stream and the objects it refers to, and the object streams that hold them.
    /// The outline, links, destinations and thumbnails read the rest of the file on first use.
    pub fn open_streamed<S: PageSource + 'static>(
        source: S,
        size: u64,
        limits: Limits,
    ) -> Result<Self, PdfError> {
        let (geometry, sparse) = load_geometry(&source, size, limits)?;
        let rotations = geometry.pages.iter().map(|page| page.rotate).collect();
        let pages = geometry
            .pages
            .iter()
            .enumerate()
            .map(|(index, page)| Page {
                index,
                width: page.width,
                height: page.height,
                text: String::new(),
            })
            .collect();
        let doc = PdfDocument {
            version: geometry.version,
            pages,
            links: Vec::new(),
            annotations: Vec::new(),
            attachments: Vec::new(),
            signatures: Vec::new(),
            outline: Vec::new(),
            object_count: 0,
        };
        let backing = Backing::Source {
            source: Box::new(source),
            size,
            sparse: RefCell::new(sparse),
            bytes: OnceCell::new(),
        };
        Ok(Self::from_parts(
            doc,
            rotations,
            backing,
            Vec::new(),
            Limits::default(),
        ))
    }

    fn from_parts(
        doc: PdfDocument,
        rotations: Vec<i64>,
        backing: Backing,
        fields: Vec<FormField>,
        limits: Limits,
    ) -> Self {
        let bookmarks = doc
            .outline
            .iter()
            .enumerate()
            .map(|(i, title)| Bookmark {
                title: title.clone(),
                page: i,
            })
            .collect();
        Self {
            doc,
            rotations,
            backing,
            current: 0,
            viewport: Viewport::default(),
            fit_follows: false,
            gestures: GestureState::new(),
            mode: PageMode::ContinuousVertical,
            flip: FlipEffect::Curl,
            flip_state: None,
            transition: Transition {
                duration_ms: 350.0,
                easing: Easing::EaseOutCubic,
            },
            reduced_motion: false,
            searches: Vec::new(),
            search_index: 0,
            bookmarks,
            fields,
            viewport_height: 0.0,
            viewport_width: 0.0,
            limits,
            thumbnails: RefCell::new(ThumbnailCache::default()),
            cache: RefCell::new(PageCache::default()),
            prefetch: PrefetchWindow::default(),
            popup: None,
            highlights: Vec::new(),
            watermark: None,
            layer_overrides: BTreeMap::new(),
            page_kinds: BTreeMap::new(),
            grab_fraction: DEFAULT_GRAB_FRACTION,
            turn: None,
            contacts: Vec::new(),
        }
    }

    /// The document.
    pub fn document(&self) -> &PdfDocument {
        &self.doc
    }

    /// The current page index.
    pub fn current(&self) -> usize {
        self.current
    }

    /// Sets the zoom, clamped to [`MIN_ZOOM`]..=[`MAX_ZOOM`]. A zoom ends a fit, so the value is
    /// used as given until the mode or the view changes it. Non-finite values are ignored.
    pub fn set_zoom(&mut self, zoom: f64) {
        if zoom.is_finite() {
            self.settle();
            self.viewport.zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
            self.fit_follows = false;
            self.settle();
        }
    }

    /// The zoom on screen, 1.0 is 100%. In Presentation and Notebook, before a zoom or gesture, this
    /// is the fitted scale.
    pub fn zoom(&self) -> f64 {
        self.page_scale()
    }

    /// The view as it is on screen: the zoom and the pan of the content origin.
    pub fn viewport(&self) -> Viewport {
        let (pan_x, pan_y) = self.origin();
        Viewport {
            zoom: self.page_scale(),
            pan_x,
            pan_y,
        }
    }

    /// Sets the page mode. The pan returns to the top left, and the zoom on screen is kept. Entering
    /// Presentation or Notebook fits the page to the view again. A page turn in progress is dropped.
    pub fn set_mode(&mut self, mode: PageMode) {
        self.turn = None;
        self.leave_fit();
        self.mode = mode;
        self.viewport.pan_x = 0.0;
        self.viewport.pan_y = 0.0;
        self.fit_follows = fits_by_default(mode);
        self.settle();
    }

    /// The page mode.
    pub fn mode(&self) -> PageMode {
        self.mode
    }

    /// Multiplies the zoom by `factor` and keeps the page point under `(focal_x, focal_y)` fixed on
    /// screen. A wheel uses [`wheel_factor`]; a pinch uses the factor of a [`Gesture::Pinch`]. The
    /// caller decides whether a wheel zooms or pans. Returns `false` when the view did not change.
    pub fn zoom_at(&mut self, factor: f64, focal_x: f64, focal_y: f64) -> bool {
        let before = self.view_state();
        self.leave_fit();
        self.viewport.zoom_at(factor, focal_x, focal_y);
        self.settle();
        self.view_state() != before
    }

    /// Moves the content by `(dx, dy)` device units, clamped so that it stays on screen. Returns
    /// `false` when the view did not change, for example when the content fits the view.
    pub fn pan_by(&mut self, dx: f64, dy: f64) -> bool {
        let before = self.view_state();
        self.settle();
        self.viewport.pan_by(dx, dy);
        self.settle();
        self.view_state() != before
    }

    /// Sizes the zoom so the current page, or the current spread in Dual and Book, fills the
    /// viewport width, and puts the origin at the top left. Returns `false` without a page or a
    /// viewport width (see [`PdfViewer::set_viewport`]).
    pub fn fit_width(&mut self) -> bool {
        let Some((width, _)) = self.unit_points() else {
            return false;
        };
        let view_width = self.viewport_width;
        self.apply_fit(|viewport| viewport.fit_width(width, view_width))
    }

    /// Sizes the zoom so the current page, or the current spread in Dual and Book, fits inside the
    /// viewport, and puts the origin at the top left. Returns `false` without a page or a viewport
    /// (see [`PdfViewer::set_viewport`]).
    pub fn fit_page(&mut self) -> bool {
        let Some((width, height)) = self.unit_points() else {
            return false;
        };
        let (view_width, view_height) = (self.viewport_width, self.viewport_height);
        self.apply_fit(|viewport| viewport.fit_page(width, height, view_width, view_height))
    }

    /// Returns to the mode's default view: 100% with the origin at the top left. Presentation and
    /// Notebook fit the page to the view again.
    pub fn reset_view(&mut self) {
        self.viewport = Viewport::default();
        self.fit_follows = fits_by_default(self.mode);
        self.settle();
    }

    /// Feeds a pointer event at `now_ms` and applies the gesture it makes: one pointer pans, two
    /// pointers pinch, and a double tap toggles fit-width and 100% around the tap. Returns `true`
    /// when the view changed. Times are milliseconds on a clock that only grows.
    pub fn pointer(&mut self, event: Pointer, now_ms: f64) -> bool {
        match self.gestures.handle(event, now_ms) {
            Gesture::None => false,
            Gesture::Pan { dx, dy } => self.pan_by(dx, dy),
            Gesture::Pinch {
                factor,
                focal_x,
                focal_y,
                dx,
                dy,
            } => {
                let zoomed = self.zoom_at(factor, focal_x, focal_y);
                let panned = self.pan_by(dx, dy);
                zoomed || panned
            }
            Gesture::DoubleTap { x, y } => self.toggle_zoom_at(x, y),
        }
    }

    /// The clamped pan: the screen position of the content origin, in device units.
    fn origin(&self) -> (f64, f64) {
        let mut viewport = self.viewport;
        viewport.clamp(
            self.view_content_size(),
            (self.viewport_width, self.viewport_height),
        );
        viewport.pan()
    }

    /// Ends the view's fit and clamps the pan. Every change of the view also re-syncs the page
    /// cache with the prefetch window, so cached pages stay within it.
    fn settle(&mut self) {
        let (pan_x, pan_y) = self.origin();
        self.viewport.pan_x = pan_x;
        self.viewport.pan_y = pan_y;
        self.sync_cache();
    }

    /// Ends a fit by storing the fitted scale and pan, so that a zoom or gesture starts from the
    /// page as it is on screen.
    fn leave_fit(&mut self) {
        if self.fit_follows {
            let (pan_x, pan_y) = self.origin();
            self.viewport.zoom = self.page_scale();
            self.viewport.pan_x = pan_x;
            self.viewport.pan_y = pan_y;
            self.fit_follows = false;
        }
    }

    /// Applies a fit made on a copy of the viewport. Returns `false` when the fit is refused.
    fn apply_fit(&mut self, fit: impl FnOnce(&mut Viewport) -> bool) -> bool {
        let mut next = self.viewport;
        if !fit(&mut next) {
            return false;
        }
        self.viewport = next;
        self.fit_follows = false;
        self.settle();
        true
    }

    /// Double tap: fits the width when the zoom is not already fitted, and goes to 100% otherwise.
    fn toggle_zoom_at(&mut self, x: f64, y: f64) -> bool {
        let current = self.zoom();
        let target = match self
            .unit_points()
            .and_then(|(width, _)| fit_width_zoom(width, self.viewport_width))
        {
            Some(fit) if (current / fit - 1.0).abs() > 1e-6 => fit,
            _ => 1.0,
        };
        self.zoom_at(target / current, x, y)
    }

    /// The size in points of what a fit uses: the current page, or the current spread in Dual and
    /// Book.
    fn unit_points(&self) -> Option<(f64, f64)> {
        let (width, height) = match self.mode {
            PageMode::Dual | PageMode::Book => {
                let mut width = 0.0;
                let mut height: f64 = 0.0;
                for index in self.current_spread() {
                    let (page_width, page_height) = self.oriented_points(index)?;
                    width += page_width;
                    height = height.max(page_height);
                }
                (width, height)
            }
            _ => self.oriented_points(self.current)?,
        };
        (width > 0.0 && height > 0.0).then_some((width, height))
    }

    /// The zoom and pan as they are on screen, for detecting whether a call changed the view.
    fn view_state(&self) -> (f64, f64, f64) {
        let (pan_x, pan_y) = self.origin();
        (self.page_scale(), pan_x, pan_y)
    }

    /// Sets the page flip effect. A page turn in progress is dropped.
    pub fn set_flip(&mut self, flip: FlipEffect) {
        self.turn = None;
        self.flip = flip;
    }

    /// The page flip effect.
    pub fn flip(&self) -> FlipEffect {
        self.flip
    }

    /// The frame a painter draws for the turn in progress, or `None` without a turn. A pointer turn
    /// ([`PdfViewer::begin_drag`], [`PdfViewer::turn_pointer`]) gives its pose, and a button turn
    /// gives the frame of the flip effect and the page mode. Reduced motion always gives a
    /// crossfade. The width is the page width in device units.
    pub fn flip_frame(&self, width: f64) -> Option<FlipFrame> {
        if let Some(frame) = self.pointer_turn_frame() {
            return Some(frame);
        }
        let state = self.flip_state?;
        let progress = state.progress;
        if self.reduced_motion || self.flip == FlipEffect::None {
            let (outgoing, incoming) = crossfade(progress);
            return Some(FlipFrame::Crossfade { outgoing, incoming });
        }
        let spread = matches!(self.mode, PageMode::Dual | PageMode::Book);
        let frame = match self.flip {
            FlipEffect::Slide if self.mode == PageMode::Card => {
                FlipFrame::Card(card_offsets(progress, state.direction, width))
            }
            FlipEffect::Slide => {
                let (outgoing_x, incoming_x) = slide_offsets(progress, state.direction, width);
                FlipFrame::Slide {
                    outgoing_x,
                    incoming_x,
                }
            }
            FlipEffect::Book | FlipEffect::Curl if spread => {
                FlipFrame::Spread(dual_geometry(progress, state.direction))
            }
            FlipEffect::Book | FlipEffect::Curl => FlipFrame::Sheet(sheet_geometry(progress)),
            FlipEffect::None => unreachable!("handled above"),
        };
        Some(frame)
    }

    /// Starts a page turn in `direction`, from the current page to the next or previous one.
    /// Returns false when there is no page that way. With reduced motion the turn is committed
    /// at once and no turn stays in progress.
    pub fn begin_flip(&mut self, direction: FlipDirection) -> bool {
        if self.turn.is_some() {
            return false;
        }
        let last = self.doc.pages.len().saturating_sub(1);
        let to = match direction {
            FlipDirection::Forward if self.current < last => self.current + 1,
            FlipDirection::Backward if self.current > 0 => self.current - 1,
            _ => return false,
        };
        let state = FlipState::new(self.current, to, direction);
        if self.reduced_motion {
            self.current = to;
            self.flip_state = None;
            self.sync_cache();
        } else {
            self.flip_state = Some(state);
        }
        true
    }

    /// Sets the progress of the turn in progress, clamped to 0..=1. Does nothing without a turn.
    pub fn set_flip_progress(&mut self, progress: f64) {
        if let Some(state) = self.flip_state.as_mut() {
            state.set_progress(progress);
        }
    }

    /// The turn in progress, if any.
    pub fn flip_in_progress(&self) -> Option<FlipState> {
        self.flip_state
    }

    /// Completes the turn in progress and shows its target page.
    pub fn finish_flip(&mut self) {
        if let Some(state) = self.flip_state.take() {
            self.current = state.finish();
            self.sync_cache();
        }
    }

    /// Abandons the turn in progress and keeps the current page.
    pub fn cancel_flip(&mut self) {
        if let Some(state) = self.flip_state.take() {
            self.current = state.cancel();
        }
    }

    /// Turns reduced motion on or off. With it on, page turns complete at once.
    pub fn set_reduced_motion(&mut self, on: bool) {
        self.reduced_motion = on;
        if on {
            self.finish_flip();
        }
    }

    /// Whether reduced motion is on.
    pub fn reduced_motion(&self) -> bool {
        self.reduced_motion
    }

    /// The transition timing used for page turns.
    pub fn transition(&self) -> Transition {
        self.transition
    }

    /// Sets the transition timing used for page turns.
    pub fn set_transition(&mut self, transition: Transition) {
        self.transition = transition;
    }

    /// Opens a pop-up for an annotation on `page` with its anchor rectangle and text.
    pub fn open_popup(&mut self, page: usize, rect: [f64; 4], text: &str) {
        let anchor = [
            rect[0].min(rect[2]),
            rect[1].min(rect[3]),
            rect[0].max(rect[2]),
            rect[1].max(rect[3]),
        ];
        self.popup = Some(PopupState {
            page,
            anchor,
            text: text.to_owned(),
            open: true,
        });
    }

    /// The current pop-up, open or closed.
    pub fn popup(&self) -> Option<&PopupState> {
        self.popup.as_ref()
    }

    /// Closes the open pop-up. The app calls this on Escape.
    pub fn close_popup(&mut self) {
        if let Some(popup) = self.popup.as_mut() {
            popup.open = false;
        }
    }

    /// Adds a highlight stroke on `page`. Strokes past the quad limit are refused.
    pub fn add_highlight(&mut self, page: usize, quads: Vec<[f64; 8]>) -> bool {
        if quads.is_empty() || quads.len() > MAX_HIGHLIGHT_QUADS {
            return false;
        }
        self.highlights.push(HighlightStroke { page, quads });
        true
    }

    /// The highlight strokes collected so far.
    pub fn highlights(&self) -> &[HighlightStroke] {
        &self.highlights
    }

    /// Sets or clears the watermark drawn over pages.
    pub fn set_watermark(&mut self, watermark: Option<Watermark>) {
        self.watermark = watermark;
    }

    /// Where the watermark goes on a page of `page_size` points, or nothing without one.
    pub fn watermark_layout(&self, page_size: (f64, f64)) -> Vec<WatermarkPlacement> {
        self.watermark
            .as_ref()
            .map_or_else(Vec::new, |w| w.layout(page_size))
    }

    /// Annotations of `page` read from the file, or none when the page cannot be read.
    pub fn page_annotations(&self, page: usize) -> Vec<penoos_pdf_core::PageAnnotation> {
        self.with_document(|doc| doc.page_annotations(page))
            .unwrap_or_default()
    }

    /// The layers of the file, with the visibility the viewer uses: the default from `/D`, or the
    /// value set by [`PdfViewer::set_layer_visible`]. Empty when the viewer has no file bytes.
    pub fn layers(&self) -> Vec<Layer> {
        self.with_document(|doc| self.apply_layer_state(doc.layers()))
            .unwrap_or_default()
    }

    /// Shows or hides layer `index`, in the order of [`PdfViewer::layers`]. The viewer keeps the
    /// state and [`PdfViewer::render_visible`] applies it. The file is not changed.
    ///
    /// Fails with `PdfError::Invalid` for an index past the last layer, and with the file's errors.
    pub fn set_layer_visible(&mut self, index: usize, visible: bool) -> Result<(), PdfError> {
        let count = self.with_document(|doc| doc.layers().len())?;
        if index >= count {
            return Err(PdfError::Invalid(format!("layer {index} does not exist")));
        }
        self.layer_overrides.insert(index, visible);
        self.cache.get_mut().clear();
        Ok(())
    }

    /// The layers with the viewer's visibility state applied.
    fn apply_layer_state(&self, mut layers: Vec<Layer>) -> Vec<Layer> {
        for (index, layer) in layers.iter_mut().enumerate() {
            if let Some(&visible) = self.layer_overrides.get(&index) {
                layer.visible = visible;
            }
        }
        layers
    }

    /// The embedded files, in the order that [`PdfViewer::attachment_bytes`] indexes them. Empty
    /// when the viewer has no file bytes.
    pub fn attachments(&self) -> Vec<Attachment> {
        self.with_document(|doc| doc.attachments())
            .unwrap_or_default()
    }

    /// The decoded bytes of attachment `index`. The viewer never opens or saves the file: the caller
    /// hands the bytes to the platform's file or download API.
    ///
    /// Fails with `PdfError::Invalid` for an index that does not exist or a viewer without bytes,
    /// and with `PdfError::Limit` for a file over `Limits::max_attachment_bytes`.
    pub fn attachment_bytes(&self, index: usize) -> Result<Vec<u8>, PdfError> {
        self.with_document(|doc| doc.attachment_bytes(index))?
    }

    /// The signatures of the file with their structural status. Validity is never claimed: each
    /// status lists the checks that were not run (see [`SignatureStatus::unverified`]).
    pub fn signatures(&self) -> Vec<SignatureStatus> {
        self.with_document(|doc| doc.signatures())
            .unwrap_or_default()
    }

    /// Sets the value of a form field and returns the whole file, with the change appended as an
    /// incremental update. The viewer's bytes and field values do not change: save the returned
    /// bytes, or open them to read the new value.
    ///
    /// Fails for an unknown, read-only or non-text field, an encrypted or repaired file, and a
    /// viewer without bytes (see `penoos_pdf_core::Document::set_field_value`).
    pub fn set_field_value(&self, name: &str, value: &str) -> Result<Vec<u8>, PdfError> {
        let bytes = self.file_bytes()?;
        let update = Document::open(bytes, self.limits)?.set_field_value(name, value)?;
        write_incremental_update(bytes, &[update])
    }

    /// The notebook layout of `page`: its text lines, and its notes beside them. See
    /// [`notebook_layout`]. Empty when the page cannot be read.
    pub fn notebook_pages(&self, page: usize) -> Vec<NoteRegion> {
        self.with_document(|doc| {
            let Ok(info) = doc.page(page) else {
                return Vec::new();
            };
            let Ok(text) = page_text(doc, page, &self.limits) else {
                return Vec::new();
            };
            notebook_layout(&text.runs, &doc.page_annotations(page), info.width())
        })
        .unwrap_or_default()
    }

    /// Moves to `page`, clamped to the document.
    pub fn go(&mut self, page: usize) {
        self.current = page.min(self.doc.pages.len().saturating_sub(1));
        self.sync_cache();
    }

    /// Moves one page forward.
    pub fn next(&mut self) {
        self.go(self.current + 1);
    }

    /// Moves one page back.
    pub fn previous(&mut self) {
        self.go(self.current.saturating_sub(1));
    }

    /// Canvas pages in the current layout. Presentation shows only the current page. Dual and Book
    /// show the spread that holds the current page. Continuous modes show every page.
    pub fn visible(&self) -> Vec<CanvasPage> {
        let indices: Vec<usize> = match self.mode {
            PageMode::Dual | PageMode::Book => self.current_spread(),
            PageMode::ContinuousVertical
            | PageMode::Continuous
            | PageMode::ContinuousHorizontal => (0..self.doc.pages.len()).collect(),
            _ => self.current_indices(),
        };
        let scale = self.page_scale();
        indices
            .into_iter()
            .filter_map(|index| self.doc.pages.get(index).map(|page| (index, page)))
            .map(|(index, page)| {
                let blank = self.page_kind(index) == PageKind::Divider;
                CanvasPage {
                    page: index,
                    width: page.width,
                    height: page.height,
                    scale,
                    text: if blank {
                        String::new()
                    } else {
                        page.text.clone()
                    },
                    blank,
                }
            })
            .collect()
    }

    /// The page groups of a spread layout. Dual pairs pages 0 and 1, 2 and 3, and so on, and a
    /// last odd page stands alone. Book shows page 0 alone as the right-hand cover, then pairs
    /// from page 1. The pairs are the same in other modes, so a caller can lay them out itself.
    pub fn spreads(&self) -> Vec<Vec<usize>> {
        let n = self.doc.pages.len();
        let mut out = Vec::new();
        let mut start = 0;
        if self.mode == PageMode::Book && n > 0 {
            out.push(vec![0]);
            start = 1;
        }
        let mut i = start;
        while i < n {
            let end = (i + 2).min(n);
            out.push((i..end).collect());
            i = end;
        }
        out
    }

    /// The spread that holds the current page, empty when there are no pages.
    fn current_spread(&self) -> Vec<usize> {
        self.spreads()
            .into_iter()
            .find(|spread| spread.contains(&self.current))
            .unwrap_or_default()
    }

    /// The current page alone, or nothing when there are no pages.
    fn current_indices(&self) -> Vec<usize> {
        if self.current < self.doc.pages.len() {
            vec![self.current]
        } else {
            Vec::new()
        }
    }

    fn is_vertical_continuous(&self) -> bool {
        matches!(
            self.mode,
            PageMode::Continuous | PageMode::ContinuousVertical
        )
    }

    /// Width and height of `page` after `/Rotate`, in points.
    fn oriented_size(&self, index: usize, page: &Page) -> (f64, f64) {
        let rotate = self.rotations.get(index).copied().unwrap_or(0);
        let quarter = ((rotate.rem_euclid(360) + 45) / 90) % 4;
        if quarter % 2 == 1 {
            (page.height, page.width)
        } else {
            (page.width, page.height)
        }
    }

    /// Width and height of page `index` after `/Rotate`, in points, or `None` past the end.
    fn oriented_points(&self, index: usize) -> Option<(f64, f64)> {
        let page = self.doc.pages.get(index)?;
        Some(self.oriented_size(index, page))
    }

    /// The scale from points to device units for the current page.
    fn page_scale(&self) -> f64 {
        self.scale_of(self.current)
    }

    /// The scale from points to device units for `page`. Presentation and Notebook fit each page to
    /// the viewport set by [`PdfViewer::set_viewport`] until a zoom or gesture ends the fit. Every
    /// other mode uses the zoom.
    fn scale_of(&self, page: usize) -> f64 {
        if self.fit_follows
            && fits_by_default(self.mode)
            && self.viewport_width > 0.0
            && self.viewport_height > 0.0
        {
            if let Some((width, height)) = self.oriented_points(page) {
                if let Some(zoom) =
                    fit_page_zoom(width, height, self.viewport_width, self.viewport_height)
                {
                    return zoom;
                }
            }
        }
        self.viewport.zoom
    }

    /// Places `indices` one after another along `axis`, scaled by `scale`.
    fn stack(&self, indices: &[usize], scale: f64, axis: Axis) -> Vec<PageSlot> {
        let mut offset = 0.0;
        let mut slots = Vec::with_capacity(indices.len());
        for &index in indices {
            let Some((points_w, points_h)) = self.oriented_points(index) else {
                continue;
            };
            let (width, height) = (points_w * scale, points_h * scale);
            let (left, top, step) = match axis {
                Axis::Vertical => (0.0, offset, height),
                Axis::Horizontal => (offset, 0.0, width),
            };
            offset += step;
            slots.push(PageSlot {
                index,
                left,
                top,
                width,
                height,
            });
        }
        slots
    }

    /// Places a spread side by side with the tops aligned. A lone cover in Book mode sits on the
    /// right, with an empty space of its own width on the left.
    fn spread_slots(&self, spread: &[usize]) -> Vec<PageSlot> {
        let scale = self.page_scale();
        let mut left = 0.0;
        if self.mode == PageMode::Book && spread.len() == 1 && spread[0] == 0 {
            left = self
                .oriented_points(0)
                .map_or(0.0, |(width, _)| width * scale);
        }
        let mut slots = Vec::with_capacity(spread.len());
        for &index in spread {
            let Some((points_w, points_h)) = self.oriented_points(index) else {
                continue;
            };
            let width = points_w * scale;
            slots.push(PageSlot {
                index,
                left,
                top: 0.0,
                width,
                height: points_h * scale,
            });
            left += width;
        }
        slots
    }

    /// Page placements on screen, in device units, for the current mode.
    ///
    /// Continuous vertical stacks every page in a column. Continuous horizontal stacks every page
    /// in a row. Dual and Book place the current spread side by side. Single, Presentation and the
    /// card, notebook and slide modes place the current page alone. Every mode scales by the zoom,
    /// and Presentation and Notebook fit the page to the viewport until a zoom or gesture ends the
    /// fit. The positions include the pan, and content smaller than the view is centred.
    pub fn layout(&self) -> Vec<PageSlot> {
        let (pan_x, pan_y) = self.origin();
        let mut slots = self.content_layout();
        for slot in &mut slots {
            slot.left += pan_x;
            slot.top += pan_y;
        }
        slots
    }

    /// The top left of page `page` on screen, in device units, after the zoom and the pan. `None`
    /// when the page is not in the layout of the current mode.
    pub fn screen_origin_of(&self, page: usize) -> Option<(f64, f64)> {
        self.layout()
            .iter()
            .find(|slot| slot.index == page)
            .map(|slot| (slot.left, slot.top))
    }

    /// The size of the content in device units at the current zoom, before the pan: the extent of
    /// the pages of the current layout. Zero when the layout has no pages.
    pub fn view_content_size(&self) -> (f64, f64) {
        self.content_layout()
            .iter()
            .fold((0.0, 0.0), |(width, height), slot| {
                (
                    width.max(slot.left + slot.width),
                    height.max(slot.top + slot.height),
                )
            })
    }

    /// Page placements relative to the content origin, before the pan.
    fn content_layout(&self) -> Vec<PageSlot> {
        let scale = self.page_scale();
        match self.mode {
            PageMode::ContinuousVertical | PageMode::Continuous => {
                let all: Vec<usize> = (0..self.doc.pages.len()).collect();
                self.stack(&all, scale, Axis::Vertical)
            }
            PageMode::ContinuousHorizontal => {
                let all: Vec<usize> = (0..self.doc.pages.len()).collect();
                self.stack(&all, scale, Axis::Horizontal)
            }
            PageMode::Dual | PageMode::Book => self.spread_slots(&self.current_spread()),
            _ => self.stack(&self.current_indices(), scale, Axis::Vertical),
        }
    }

    /// Sets the viewport size in device units. Presentation and Notebook fit the current page to it
    /// until a zoom or gesture ends the fit. The pan is clamped to the new size. Non-finite or
    /// negative sizes are ignored.
    pub fn set_viewport(&mut self, width: f64, height: f64) {
        if width.is_finite() && height.is_finite() && width >= 0.0 && height >= 0.0 {
            self.viewport_width = width;
            self.viewport_height = height;
            self.settle();
        }
    }

    /// The pages that intersect the window of the view from `scroll_top` down `viewport_height`,
    /// in device units on screen (see [`PdfViewer::layout`]). The window starts at the top of the
    /// view or below it, so a negative `scroll_top` counts as 0. Pages outside the window need no
    /// canvas, so the viewer can skip them. An empty viewport gives an empty range.
    pub fn visible_range(&self, scroll_top: f64, viewport_height: f64) -> Range<usize> {
        if viewport_height.is_nan() || viewport_height <= 0.0 {
            return 0..0;
        }
        let top = scroll_top.max(0.0);
        let bottom = top + viewport_height;
        let slots = self.layout();
        let start = slots.partition_point(|slot| slot.top + slot.height <= top);
        let end = slots.partition_point(|slot| slot.top < bottom).max(start);
        start..end
    }

    /// The horizontal counterpart of [`PdfViewer::visible_range`]: the pages that intersect the
    /// window of the view from `scroll_left` across `viewport_width`, in device units on screen
    /// (see [`PdfViewer::layout`]). A negative `scroll_left` counts as 0. Used by Continuous
    /// horizontal, where pages sit in a row, so the window follows the x pan the way the vertical
    /// window follows the y pan.
    pub fn visible_range_x(&self, scroll_left: f64, viewport_width: f64) -> Range<usize> {
        if viewport_width.is_nan() || viewport_width <= 0.0 {
            return 0..0;
        }
        let left = scroll_left.max(0.0);
        let right = left + viewport_width;
        let slots = self.layout();
        let start = slots.partition_point(|slot| slot.left + slot.width <= left);
        let end = slots.partition_point(|slot| slot.left < right).max(start);
        start..end
    }

    /// Scrolls the content so that `scroll_top` of it is at the top of the view, and sets the view
    /// height. This sets the vertical pan to `-scroll_top`, clamped to the content. Continuous modes
    /// render the pages of the view (see [`PdfViewer::render_visible`]). Non-finite values are
    /// ignored.
    pub fn scroll_to(&mut self, scroll_top: f64, viewport_height: f64) {
        if scroll_top.is_finite() && viewport_height.is_finite() {
            self.viewport_height = viewport_height.max(0.0);
            self.viewport.pan_y = -scroll_top.max(0.0);
            self.settle();
        }
    }

    /// Scrolls the content so that `scroll_left` of it is at the left of the view, and sets the view
    /// width. This sets the horizontal pan to `-scroll_left`, clamped to the content. Continuous
    /// horizontal renders the pages of the view (see [`PdfViewer::render_visible`]). Non-finite
    /// values are ignored.
    pub fn scroll_to_x(&mut self, scroll_left: f64, viewport_width: f64) {
        if scroll_left.is_finite() && viewport_width.is_finite() {
            self.viewport_width = viewport_width.max(0.0);
            self.viewport.pan_x = -scroll_left.max(0.0);
            self.settle();
        }
    }

    /// Rasterizes the pages in view at the current zoom, one pixel per point at 100%.
    ///
    /// Continuous vertical renders the pages of `visible_range(0, viewport height)`, and Continuous
    /// horizontal the pages of `visible_range_x(0, viewport width)`. These are the pages that show
    /// on screen with the pan applied. Other modes render the pages of
    /// [`PdfViewer::visible`]. Returns `(page index, image)` pairs in page order. Place each image
    /// at [`PdfViewer::screen_origin_of`]. Images come from the page cache (see
    /// [`PdfViewer::render_page_cached`]), so a repeated call renders nothing.
    ///
    /// Fails with `PdfError::Invalid` when the viewer was opened with [`PdfViewer::open`], and with
    /// the renderer's errors for a bad page or a limit.
    pub fn render_visible(&self, limits: &Limits) -> Result<Vec<(usize, RasterImage)>, PdfError> {
        let indices: Vec<usize> = if self.is_vertical_continuous() {
            self.visible_range(0.0, self.viewport_height).collect()
        } else if self.mode == PageMode::ContinuousHorizontal {
            self.visible_range_x(0.0, self.viewport_width).collect()
        } else {
            self.visible().iter().map(|page| page.page).collect()
        };
        Ok(self
            .render_cached_pages(&indices, limits)?
            .into_iter()
            .map(|(page, image)| (page, RasterImage::clone(&image)))
            .collect())
    }

    /// Rasterizes the pages `pages`, in the order given, at `scale` (one pixel per point at 1.0),
    /// with the layer visibility the viewer currently shows.
    ///
    /// The viewer does not print and does not write a PDF. The app sends these images to the
    /// platform print dialog, or saves them with `penoos_pdf_render::encode_png`. Pages past the end
    /// of the document, and a page over `limits`, fail as in [`PdfViewer::render_visible`].
    pub fn export_page_images(
        &self,
        pages: &[usize],
        scale: f64,
        limits: &Limits,
    ) -> Result<Vec<RasterImage>, PdfError> {
        let targets: Vec<(usize, f64)> = pages.iter().map(|&page| (page, scale)).collect();
        Ok(self
            .render_pages(&targets, limits)?
            .into_iter()
            .map(|(_, image)| image)
            .collect())
    }

    /// Rasterizes the page `page` at the scale the view uses for it, from the page cache when it is
    /// there, and caches the image otherwise. The image is shared, so a caller can keep it while the
    /// cache evicts it.
    ///
    /// The cache is keyed by page, scale and rotation. It is kept to the prefetch window, and it is
    /// cleared when a layer changes. Renders are cached only when they succeed. Fails as in
    /// [`PdfViewer::render_visible`].
    pub fn render_page_cached(
        &self,
        page: usize,
        limits: &Limits,
    ) -> Result<Arc<RasterImage>, PdfError> {
        self.render_cached_pages(&[page], limits)?
            .pop()
            .map(|(_, image)| image)
            .ok_or_else(|| PdfError::Invalid(format!("page {page} was not rendered")))
    }

    /// Renders the pages `pages` at their view scales, taking the cached ones from the cache. The
    /// misses are rendered together, so the file is opened once, and each one is then cached.
    fn render_cached_pages(
        &self,
        pages: &[usize],
        limits: &Limits,
    ) -> Result<Vec<(usize, Arc<RasterImage>)>, PdfError> {
        let keys: Vec<PageKey> = pages.iter().map(|&page| self.page_key(page)).collect();
        let found: Vec<Option<Arc<RasterImage>>> = {
            let mut cache = self.cache.borrow_mut();
            keys.iter().map(|key| cache.get(key)).collect()
        };
        let misses: Vec<(usize, f64)> = keys
            .iter()
            .zip(&found)
            .filter(|(_, hit)| hit.is_none())
            .map(|(key, _)| (key.page, key.scale()))
            .collect();
        let mut rendered = self.render_pages(&misses, limits)?.into_iter();
        let mut cache = self.cache.borrow_mut();
        let mut out = Vec::with_capacity(keys.len());
        for (key, hit) in keys.iter().zip(found) {
            let image = match hit {
                Some(image) => image,
                None => {
                    let (_, image) = rendered
                        .next()
                        .ok_or_else(|| PdfError::Invalid("renderer returned no page".to_owned()))?;
                    let image = Arc::new(image);
                    cache.insert(*key, Arc::clone(&image));
                    image
                }
            };
            out.push((key.page, image));
        }
        Ok(out)
    }

    /// Rasterizes each `(page, scale)` in `targets`, in order, with the layer visibility the viewer
    /// currently shows. The file is parsed once for all of them. A streamed file is parsed from its
    /// sparse buffer, which reads each range the pages need (see `settle`).
    fn render_pages(
        &self,
        targets: &[(usize, f64)],
        limits: &Limits,
    ) -> Result<Vec<(usize, RasterImage)>, PdfError> {
        if targets.is_empty() {
            return Ok(Vec::new());
        }
        match &self.backing {
            Backing::Source { source, sparse, .. } => {
                let mut buffer = sparse.borrow_mut();
                settle(&**source, &mut buffer, *limits, |doc| {
                    self.render_targets(doc, targets, limits)
                })
            }
            _ => {
                let doc = Document::open(self.file_bytes()?, *limits)?;
                self.render_targets(&doc, targets, limits)
            }
        }
    }

    /// Rasterizes each `(page, scale)` in `targets` from `doc`, with the layer visibility the viewer
    /// currently shows.
    fn render_targets(
        &self,
        doc: &Document<'_>,
        targets: &[(usize, f64)],
        limits: &Limits,
    ) -> Result<Vec<(usize, RasterImage)>, PdfError> {
        let layer_visible: Vec<bool> = self
            .apply_layer_state(doc.layers())
            .iter()
            .map(|layer| layer.visible)
            .collect();
        targets
            .iter()
            .map(|&(index, scale)| {
                if self.page_kind(index) == PageKind::Divider {
                    let page = &self.doc.pages[index];
                    return Ok((index, blank_page(page.width, page.height, scale)));
                }
                render_page_with_layers(doc, index, scale, limits, &layer_visible)
                    .map(|image| (index, image))
            })
            .collect()
    }

    /// The pages of the prefetch window (see [`PrefetchWindow`]): the pages in view, with
    /// `before` and `after` more on either side. Dual and Book count spreads, so the view is the
    /// spread of the current page. Continuous vertical counts the pages of the scroll window
    /// ([`PdfViewer::visible_range`] at scroll 0), or the current page when no height is set.
    /// Continuous horizontal counts the pages of the horizontal scroll window
    /// ([`PdfViewer::visible_range_x`] at scroll 0), or the current page when no width is set.
    /// Empty when there are no pages.
    pub fn window_pages(&self) -> Range<usize> {
        let count = self.doc.pages.len();
        if count == 0 {
            return 0..0;
        }
        let PrefetchWindow { before, after } = self.prefetch;
        let expand =
            |view: Range<usize>| view.start.saturating_sub(before)..(view.end + after).min(count);
        match self.mode {
            PageMode::Dual | PageMode::Book => {
                let spreads = self.spreads();
                let at = spreads
                    .iter()
                    .position(|spread| spread.contains(&self.current))
                    .unwrap_or(0);
                let first = at.saturating_sub(before);
                let last = (at + after).min(spreads.len() - 1);
                spreads[first][0]..spreads[last][spreads[last].len() - 1] + 1
            }
            PageMode::ContinuousHorizontal => {
                let view = self.visible_range_x(0.0, self.viewport_width);
                if view.is_empty() {
                    expand(self.current..self.current + 1)
                } else {
                    expand(view)
                }
            }
            PageMode::ContinuousVertical | PageMode::Continuous => {
                let view = self.visible_range(0.0, self.viewport_height);

                if view.is_empty() {
                    expand(self.current..self.current + 1)
                } else {
                    expand(view)
                }
            }
            _ => expand(self.current..self.current + 1),
        }
    }

    /// The prefetch window. See [`PrefetchWindow`].
    pub fn prefetch_window(&self) -> PrefetchWindow {
        self.prefetch
    }

    /// Sets the prefetch window and drops the cached pages that fall outside it.
    pub fn set_prefetch_window(&mut self, window: PrefetchWindow) {
        self.prefetch = window;
        self.sync_cache();
    }

    /// The pages that [`PdfViewer::prefetch_step`] renders, nearest the current page first (the
    /// current page, then one page forward, then one back, and so on).
    ///
    /// These are the window pages that are not cached at the scale the view uses for them. The list
    /// is cut where the cache would have to evict one of its own pages, so every page in it fits in
    /// the cache. A page whose raster would have more pixels than `limits.max_image_pixels` is left
    /// out, and so is a page too large for the cache's byte budget.
    pub fn prefetch_plan(&self, limits: &Limits) -> Vec<usize> {
        let cache = self.cache.borrow();
        let (max_entries, max_bytes) = cache.limits();
        let mut entries = cache.len();
        let mut bytes = cache.bytes();
        let mut candidates: Vec<usize> = self.window_pages().collect();
        candidates.sort_by_key(|&page| (page.abs_diff(self.current), page < self.current));
        let mut plan = Vec::new();
        for page in candidates {
            let key = self.page_key(page);
            if cache.contains(&key) {
                continue;
            }
            let Some(cost) = self.raster_bytes(&key, limits) else {
                continue;
            };
            if cost > max_bytes {
                continue;
            }
            if entries + 1 > max_entries || bytes + cost > max_bytes {
                break;
            }
            entries += 1;
            bytes += cost;
            plan.push(page);
        }
        plan
    }

    /// Renders the first page of [`PdfViewer::prefetch_plan`] into the page cache and returns its
    /// index, or `None` when nothing is left to prefetch. A page that fails to render is skipped
    /// for this call and tried again on a later one.
    ///
    /// Each call renders at most one page, so a caller that runs it on a worker can stop between
    /// calls. The services layer is expected to do that; the viewer does not start threads.
    pub fn prefetch_step(&self, limits: &Limits) -> Option<usize> {
        self.sync_cache();
        for page in self.prefetch_plan(limits) {
            let key = self.page_key(page);
            let Ok(mut rendered) = self.render_pages(&[(page, key.scale())], limits) else {
                continue;
            };
            let Some((_, image)) = rendered.pop() else {
                continue;
            };
            if self.cache.borrow_mut().insert(key, Arc::new(image)) {
                return Some(page);
            }
        }
        None
    }

    /// Counts of cache hits, misses and evictions since the viewer was opened.
    pub fn cache_stats(&self) -> CacheStats {
        self.cache.borrow().stats()
    }

    /// How much of the file has been read from its source. A file that is in memory reports all of
    /// its bytes. A streamed file reports the chunks read so far: the header and tail at open, then
    /// the ranges that renders and other reads needed. It reports every byte once a call has needed
    /// the whole file.
    pub fn range_stats(&self) -> RangeStats {
        match &self.backing {
            Backing::None => RangeStats::default(),
            Backing::Bytes(bytes) => RangeStats::whole(bytes.len() as u64),
            Backing::Source {
                size,
                sparse,
                bytes,
                ..
            } => {
                if bytes.get().is_some() {
                    RangeStats::whole(*size)
                } else {
                    sparse.borrow().stats()
                }
            }
        }
    }

    /// The cache key of `page` at the scale and rotation the view uses for it.
    fn page_key(&self, page: usize) -> PageKey {
        let rotation = self
            .rotations
            .get(page)
            .map_or(0, |rotate| rotate.rem_euclid(360) as u16);
        PageKey::new(page, self.scale_of(page), rotation)
    }

    /// Bytes of the raster of the page under `key`, sized as the renderer sizes it, or `None` when
    /// the page has no size or its raster has more pixels than `limits.max_image_pixels`.
    fn raster_bytes(&self, key: &PageKey, limits: &Limits) -> Option<usize> {
        let (width, height) = self.oriented_points(key.page)?;
        let width = (width * key.scale()).round().max(1.0);
        let height = (height * key.scale()).round().max(1.0);
        let pixels = width * height;
        (pixels <= limits.max_image_pixels as f64).then(|| pixels as usize * 4)
    }

    /// Drops the cached pages outside the prefetch window, and those rendered at a scale or rotation
    /// the view no longer uses. Called after every change of the view and of the current page, so
    /// the cache never holds a page that a navigation has left behind.
    fn sync_cache(&self) {
        let window = self.window_pages();
        let mut cache = self.cache.borrow_mut();
        cache.evict_outside(&window);
        cache.retain(|key| *key == self.page_key(key.page));
    }

    fn file_bytes(&self) -> Result<&[u8], PdfError> {
        match &self.backing {
            Backing::None => Err(PdfError::Invalid(
                "viewer has no file bytes; open it with open_bytes or open_streamed".to_owned(),
            )),
            Backing::Bytes(bytes) => Ok(&bytes[..]),
            Backing::Source {
                source,
                size,
                bytes,
                ..
            } => {
                if bytes.get().is_none() {
                    let mut buffer = ChunkedBuffer::new(*size)?;
                    buffer.load(&**source, 0, *size)?;
                    let _ = bytes.set(buffer.into_bytes());
                }
                bytes
                    .get()
                    .map(Vec::as_slice)
                    .ok_or_else(|| PdfError::Invalid("file bytes were not cached".to_owned()))
            }
        }
    }

    /// Searches every text layer and moves to the first hit.
    pub fn search(&mut self, query: &str) {
        self.searches = self.doc.search(query);
        self.search_index = 0;
        if let Some(hit) = self.searches.first() {
            self.go(hit.page);
        }
    }

    /// Every search hit.
    pub fn hits(&self) -> &[SearchHit] {
        &self.searches
    }

    /// Moves to the next search hit.
    pub fn next_hit(&mut self) {
        if self.searches.is_empty() {
            return;
        }
        self.search_index = (self.search_index + 1).min(self.searches.len() - 1);
        self.go(self.searches[self.search_index].page);
    }

    /// The table-of-contents page entries.
    pub fn bookmarks(&self) -> &[Bookmark] {
        &self.bookmarks
    }

    /// Read-only form fields, from the AcroForm of a file opened with [`PdfViewer::open_bytes`].
    /// A viewer opened from a `PdfDocument` lists its widget annotations with unknown kinds.
    /// Streamed viewers have none, because the whole file is not parsed.
    pub fn fields(&self) -> &[FormField] {
        &self.fields
    }

    /// The outline (table of contents) in depth-first order. Empty when the viewer has no file
    /// bytes or the file has no outline.
    pub fn outline(&self) -> Vec<OutlineItem> {
        self.with_document(|doc| doc.outline()).unwrap_or_default()
    }

    /// The link annotations of `page` (zero-based). Empty when the viewer has no file bytes.
    pub fn page_links(&self, page: usize) -> Vec<LinkTarget> {
        self.with_document(|doc| doc.page_links(page))
            .unwrap_or_default()
    }

    /// The page and top coordinate of a named destination. `None` when the name is unknown or
    /// the viewer has no file bytes.
    pub fn resolve_destination(&self, name: &str) -> Option<Destination> {
        self.with_document(|doc| doc.named_destination(name.as_bytes()))
            .ok()
            .flatten()
    }

    /// Classifies a link target as the viewer sees it, without following it. `#<page>` is a page
    /// index, a named destination is looked up, and anything else is classified as a URI: only
    /// `http`, `https` and `mailto` are allowed, and other schemes are rejected.
    pub fn link_target(&self, target: &str) -> LinkDest {
        if let Some(page) = target.strip_prefix('#') {
            return match page.parse::<usize>() {
                Ok(page) => LinkDest::Page(page, None),
                Err(_) => LinkDest::Rejected(target.to_owned()),
            };
        }
        match self.resolve_destination(target) {
            Some(Destination { page, top }) => LinkDest::Page(page, top),
            None => classify_uri(target),
        }
    }

    /// Moves to the page of an internal link target, as [`PdfViewer::link_target`] classifies it.
    /// Returns `true` when it moved. External targets are never opened here: the caller shows
    /// [`LinkDest::Uri`] for confirmation.
    pub fn follow_link(&mut self, target: &str) -> bool {
        match self.link_target(target) {
            LinkDest::Page(page, _) => {
                self.go(page);
                true
            }
            LinkDest::Uri(_) | LinkDest::Rejected(_) => false,
        }
    }

    /// A thumbnail of `page` whose longest side is `max_side` pixels, rendered with
    /// `penoos-pdf-render`. The 32 most recent thumbnails are cached by page and size.
    ///
    /// Fails with `PdfError::Invalid` for an unknown page, a size of 0 or over 2048, or a viewer
    /// without file bytes, and with the renderer's errors.
    pub fn thumbnail(&self, page: usize, max_side: u32) -> Result<RasterImage, PdfError> {
        if max_side == 0 || max_side > MAX_THUMBNAIL_SIDE {
            return Err(PdfError::Invalid(format!(
                "thumbnail side {max_side} is not between 1 and {MAX_THUMBNAIL_SIDE}"
            )));
        }
        let key = (page, max_side);
        {
            let mut cache = self.thumbnails.borrow_mut();
            if let Some(at) = cache.entries.iter().position(|(k, _)| *k == key) {
                let entry = cache.entries.remove(at);
                let image = entry.1.clone();
                cache.entries.push(entry);
                cache.stats.hits += 1;
                return Ok(image);
            }
        }
        let (width, height) = self
            .oriented_points(page)
            .ok_or_else(|| PdfError::Invalid(format!("page {page} does not exist")))?;
        let longest = width.max(height);
        if !(longest.is_finite() && longest > 0.0) {
            return Err(PdfError::Invalid(format!("page {page} has no size")));
        }
        let scale = f64::from(max_side) / longest;
        let image = self.with_document(|doc| render_page(doc, page, scale, &self.limits))??;
        let mut cache = self.thumbnails.borrow_mut();
        cache.stats.renders += 1;
        if cache.entries.len() == THUMBNAIL_CACHE_ENTRIES {
            cache.entries.remove(0);
        }
        cache.entries.push((key, image.clone()));
        Ok(image)
    }

    /// Thumbnail cache hits and renders since the viewer was opened.
    pub fn thumbnail_stats(&self) -> ThumbnailStats {
        self.thumbnails.borrow().stats
    }

    /// Opens the file bytes as a parsed document and passes it to `f`.
    fn with_document<T>(&self, f: impl FnOnce(&Document<'_>) -> T) -> Result<T, PdfError> {
        let document = Document::open(self.file_bytes()?, self.limits)?;
        Ok(f(&document))
    }
}

/// Widget annotations of a parsed document, for a viewer without file bytes. Each has an unknown
/// kind and no page.
fn legacy_fields(doc: &PdfDocument) -> Vec<FormField> {
    doc.annotations
        .iter()
        .filter(|a| a.subtype == "Widget")
        .map(|a| FormField {
            name: a.text.clone(),
            kind: FieldKind::Unknown,
            value: String::new(),
            read_only: false,
            page: None,
        })
        .collect()
}

/// Whether a mode fits its page to the view until the user zooms.
fn fits_by_default(mode: PageMode) -> bool {
    matches!(mode, PageMode::Presentation | PageMode::Notebook)
}

/// A white page of the size `width` by `height` points at `scale`, for a divider page.
fn blank_page(width: f64, height: f64, scale: f64) -> RasterImage {
    let w = (width * scale).round().max(1.0) as u32;
    let h = (height * scale).round().max(1.0) as u32;
    RasterImage {
        width: w,
        height: h,
        pixels: vec![255; w as usize * h as usize * 4],
    }
}
