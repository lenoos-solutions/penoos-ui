//! Renderer-neutral PDF viewer state.
//!
//! The viewer does not paint: a canvas, GPU or native backend paints `CanvasPage` values. It owns
//! the page order, zoom, search, modes, links, annotations, the table of contents and read-only
//! form fields. Every operation is bounded and no HTML or PDF script is executed.
//!
//! [`PdfViewer::render_visible`] is the one pixel path: it rasterizes the pages in view with
//! `penoos-pdf-render`. Files come in through [`PdfViewer::open_bytes`] (whole file) or
//! [`PdfViewer::open_streamed`] (a [`PageSource`] read by range).

use std::cell::OnceCell;
use std::ops::Range;

use penoos_pdf_core::{Document, Limits, Page, PdfDocument, PdfError, SearchHit};
use penoos_pdf_render::{render_page, RasterImage};

mod stream;

pub use stream::PageSource;
use stream::{load_geometry, read_geometry, ChunkedBuffer};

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
    /// No animation.
    None,
    /// Curl from the lower-right corner.
    Curl,
    /// Slide with a shadow.
    Slide,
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
    /// Text of the text layer.
    pub text: String,
}

/// A read-only form field shown by a viewer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormField {
    /// Field name.
    pub name: String,
    /// Field value.
    pub value: String,
}

/// A bookmark entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bookmark {
    /// Title.
    pub title: String,
    /// Page index.
    pub page: usize,
}

/// The position and size of one page in a vertical column, in device units at the current zoom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageSlot {
    /// Page index in the PDF.
    pub index: usize,
    /// Distance from the top of the column.
    pub top: f64,
    /// Height after `/Rotate` and zoom.
    pub height: f64,
    /// Width after `/Rotate` and zoom.
    pub width: f64,
}

/// Where the bytes of the file come from, for rendering.
enum Backing {
    /// Opened from a parsed `PdfDocument`, so there are no bytes to render.
    None,
    /// The whole file.
    Bytes(Vec<u8>),
    /// A streamed file. The whole file is read through `source` on the first render and kept,
    /// because rendering a page needs its content stream, which is not in the page tree.
    Source {
        source: Box<dyn PageSource>,
        size: u64,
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
    zoom: f64,
    mode: PageMode,
    flip: FlipEffect,
    searches: Vec<SearchHit>,
    search_index: usize,
    bookmarks: Vec<Bookmark>,
    fields: Vec<FormField>,
    scroll_top: f64,
    viewport_height: f64,
}

impl PdfViewer {
    /// Opens `doc` at page 0. The viewer has no file bytes, so [`PdfViewer::render_visible`] fails.
    pub fn open(doc: PdfDocument) -> Self {
        Self::from_parts(doc, Vec::new(), Backing::None)
    }

    /// Parses a whole file in memory and opens it at page 0. Rendering works.
    pub fn open_bytes(bytes: Vec<u8>, limits: Limits) -> Result<Self, PdfError> {
        let doc = PdfDocument::parse(&bytes, limits)?;
        let rotations = read_geometry(&bytes, limits)
            .map(|geometry| geometry.pages.iter().map(|page| page.rotate).collect())
            .unwrap_or_default();
        Ok(Self::from_parts(doc, rotations, Backing::Bytes(bytes)))
    }

    /// Opens a file of `size` bytes that is read through `source` by range.
    ///
    /// Opening reads the header and the last 64 KiB, and more of the file only when the parse needs
    /// it: the suffix doubles until the page tree parses. Page geometry is exact. Text, links,
    /// outline, annotations and search are empty, because they come from a full-file parse that
    /// streaming avoids. Rendering reads the rest of the file on the first call.
    ///
    /// This is the final streamed path for Stage A. Each full-file operation re-parses the bytes
    /// read so far, and an incremental parser is not planned for Stage A.
    pub fn open_streamed<S: PageSource + 'static>(
        source: S,
        size: u64,
        limits: Limits,
    ) -> Result<Self, PdfError> {
        let geometry = load_geometry(&source, size, limits)?;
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
            bytes: OnceCell::new(),
        };
        Ok(Self::from_parts(doc, rotations, backing))
    }

    fn from_parts(doc: PdfDocument, rotations: Vec<i64>, backing: Backing) -> Self {
        let bookmarks = doc
            .outline
            .iter()
            .enumerate()
            .map(|(i, title)| Bookmark {
                title: title.clone(),
                page: i,
            })
            .collect();
        let fields = doc
            .annotations
            .iter()
            .filter(|a| a.subtype == "Widget")
            .map(|a| FormField {
                name: a.text.clone(),
                value: String::new(),
            })
            .collect();
        Self {
            doc,
            rotations,
            backing,
            current: 0,
            zoom: 1.0,
            mode: PageMode::ContinuousVertical,
            flip: FlipEffect::Curl,
            searches: Vec::new(),
            search_index: 0,
            bookmarks,
            fields,
            scroll_top: 0.0,
            viewport_height: 0.0,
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

    /// Sets the zoom, clamped from 25% to 400%.
    pub fn set_zoom(&mut self, zoom: f64) {
        if zoom.is_finite() {
            self.zoom = zoom.clamp(0.25, 4.0);
        }
    }

    /// The zoom, 1.0 is 100%.
    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    /// Sets the page mode.
    pub fn set_mode(&mut self, mode: PageMode) {
        self.mode = mode;
    }

    /// The page mode.
    pub fn mode(&self) -> PageMode {
        self.mode
    }

    /// Sets the page flip effect.
    pub fn set_flip(&mut self, flip: FlipEffect) {
        self.flip = flip;
    }

    /// The page flip effect.
    pub fn flip(&self) -> FlipEffect {
        self.flip
    }

    /// Moves to `page`, clamped to the document.
    pub fn go(&mut self, page: usize) {
        self.current = page.min(self.doc.pages.len().saturating_sub(1));
    }

    /// Moves one page forward.
    pub fn next(&mut self) {
        self.go(self.current + 1);
    }

    /// Moves one page back.
    pub fn previous(&mut self) {
        self.go(self.current.saturating_sub(1));
    }

    /// Canvas pages in the current layout.
    pub fn visible(&self) -> Vec<CanvasPage> {
        match self.mode {
            PageMode::Dual | PageMode::Book => self.dual_pages(),
            _ => self.single_or_continuous(),
        }
    }

    fn single_or_continuous(&self) -> Vec<CanvasPage> {
        let mut pages = Vec::new();
        match self.mode {
            PageMode::ContinuousVertical
            | PageMode::Continuous
            | PageMode::ContinuousHorizontal => {
                for page in &self.doc.pages {
                    pages.push(CanvasPage {
                        page: page.index,
                        width: page.width,
                        height: page.height,
                        scale: self.zoom,
                        text: page.text.clone(),
                    });
                }
            }
            _ => {
                if let Some(page) = self.doc.pages.get(self.current) {
                    pages.push(CanvasPage {
                        page: page.index,
                        width: page.width,
                        height: page.height,
                        scale: self.zoom,
                        text: page.text.clone(),
                    });
                }
            }
        }
        pages
    }

    fn dual_pages(&self) -> Vec<CanvasPage> {
        let mut pages = Vec::new();
        for page in self.doc.pages.iter().skip(self.current).take(2) {
            pages.push(CanvasPage {
                page: page.index,
                width: page.width,
                height: page.height,
                scale: self.zoom,
                text: page.text.clone(),
            });
        }
        pages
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

    /// The page column for vertical continuous modes, with pages stacked from the top at the
    /// current zoom. Other modes lay out only the current page, at the top.
    pub fn layout(&self) -> Vec<PageSlot> {
        let indices: Vec<usize> = if self.is_vertical_continuous() {
            (0..self.doc.pages.len()).collect()
        } else if self.current < self.doc.pages.len() {
            vec![self.current]
        } else {
            Vec::new()
        };
        let mut top = 0.0;
        let mut slots = Vec::with_capacity(indices.len());
        for index in indices {
            let page = &self.doc.pages[index];
            let (width, height) = self.oriented_size(index, page);
            let slot = PageSlot {
                index,
                top,
                height: height * self.zoom,
                width: width * self.zoom,
            };
            top += slot.height;
            slots.push(slot);
        }
        slots
    }

    /// The pages that intersect the window `scroll_top..scroll_top + viewport_height`, in device
    /// units at the current zoom. Pages outside it need no canvas, so the viewer can skip them.
    /// An empty viewport gives an empty range.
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

    /// Sets the scroll position and viewport height, in device units at the current zoom. Continuous
    /// modes render the pages in this window. Non-finite values are ignored.
    pub fn scroll_to(&mut self, scroll_top: f64, viewport_height: f64) {
        if scroll_top.is_finite() && viewport_height.is_finite() {
            self.scroll_top = scroll_top.max(0.0);
            self.viewport_height = viewport_height.max(0.0);
        }
    }

    /// Rasterizes the pages in view at the current zoom, one pixel per point at 100%.
    ///
    /// Continuous modes render `visible_range(scroll_top, viewport_height)`, set by
    /// [`PdfViewer::scroll_to`]. Other modes render the pages of [`PdfViewer::visible`]. Returns
    /// `(page index, image)` pairs in page order.
    ///
    /// Fails with `PdfError::Invalid` when the viewer was opened with [`PdfViewer::open`], and with
    /// the renderer's errors for a bad page or a limit.
    pub fn render_visible(&self, limits: &Limits) -> Result<Vec<(usize, RasterImage)>, PdfError> {
        let indices: Vec<usize> = if self.is_vertical_continuous() {
            self.visible_range(self.scroll_top, self.viewport_height)
                .collect()
        } else {
            self.visible().iter().map(|page| page.page).collect()
        };
        if indices.is_empty() {
            return Ok(Vec::new());
        }
        let bytes = self.file_bytes()?;
        let doc = Document::open(bytes, *limits)?;
        indices
            .into_iter()
            .map(|index| render_page(&doc, index, self.zoom, limits).map(|image| (index, image)))
            .collect()
    }

    fn file_bytes(&self) -> Result<&[u8], PdfError> {
        match &self.backing {
            Backing::None => Err(PdfError::Invalid(
                "viewer has no file bytes; open it with open_bytes or open_streamed".to_owned(),
            )),
            Backing::Bytes(bytes) => Ok(bytes.as_slice()),
            Backing::Source {
                source,
                size,
                bytes,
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

    /// Read-only form fields.
    pub fn fields(&self) -> &[FormField] {
        &self.fields
    }

    /// Internal links whose target starts with `#` are page links; external links stay external.
    pub fn follow_link(&mut self, target: &str) -> bool {
        if let Some(page) = target
            .strip_prefix('#')
            .and_then(|v| v.parse::<usize>().ok())
        {
            self.go(page);
            true
        } else {
            false
        }
    }
}
