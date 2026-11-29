//! Renderer-neutral PDF viewer state.
//!
//! The viewer does not paint: a canvas, GPU or native backend paints `CanvasPage` values. It owns
//! the page order, zoom, search, modes, links, annotations, the table of contents and read-only
//! form fields. Every operation is bounded and no HTML or PDF script is executed.

use penoos_pdf_core::{PdfDocument, SearchHit};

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
    /// Continuous vertically.
    ContinuousVertical,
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

/// Viewer state.
pub struct PdfViewer {
    doc: PdfDocument,
    current: usize,
    zoom: f64,
    mode: PageMode,
    flip: FlipEffect,
    searches: Vec<SearchHit>,
    search_index: usize,
    bookmarks: Vec<Bookmark>,
    fields: Vec<FormField>,
}

impl PdfViewer {
    /// Opens `doc` at page 0.
    pub fn open(doc: PdfDocument) -> Self {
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
            current: 0,
            zoom: 1.0,
            mode: PageMode::ContinuousVertical,
            flip: FlipEffect::Curl,
            searches: Vec::new(),
            search_index: 0,
            bookmarks,
            fields,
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
            PageMode::ContinuousVertical | PageMode::ContinuousHorizontal => {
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
