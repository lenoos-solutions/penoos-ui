# penoos-pdf-viewer

Renderer-neutral viewer state for PDF documents: page modes, zoom, navigation, search, links,
outline, thumbnails, form fields, layers, attachments, page-turn state, pop-ups, highlights, and
watermarks. It does not paint. Pixels come from `penoos-pdf-render`, and the app shows them.

| Feature | Status |
|---------|--------|
| Page modes: continuous, horizontal, single, dual, book, presentation, card | Supported (some modes have known limits) |
| Notebook layout | Helper only, not a page mode |
| Zoom, fit, pan, pinch, wheel, double-tap | Supported in every page mode; see `viewport` |
| Search, outline, destinations, links | Supported; streamed viewers have geometry only |
| Thumbnails | Supported, with a 32-entry cache |
| Page-turn state and frames | Supported; the app paints the frames |
| Streamed loading from a `PageSource` | Supported; the first render reads the whole file (KL-PDF-33) |
| Page cache and prefetch window | Supported: `render_page_cached`, `prefetch_plan`, `prefetch_step` (run on a worker by the caller) |
| Export | Page images only |

## Example

```rust
use penoos_pdf_core::Limits;
use penoos_pdf_viewer::{PageMode, PdfViewer};

let bytes = std::fs::read("file.pdf")?;
let mut viewer = PdfViewer::open_bytes(bytes, Limits::default())?;
viewer.set_mode(PageMode::Continuous);
let visible = viewer.render_visible(&Limits::default())?;
// visible: Vec<(page index, RasterImage)>
```

## Known limits

Open limits, with priorities and next steps, are in [docs/known-limits.md](./docs/known-limits.md).
The consolidated register is in [doc 13 §14](../../../docs/architecture/drafts/13-pdf-subsystem.md).
