# penoos-ui-pdf-viewer

Renderer-neutral viewer state for PDF documents: page modes, zoom, navigation, search, links,
outline, thumbnails, form fields, layers, attachments, page-turn state, pop-ups, highlights, and
watermarks. It does not paint. Pixels come from `penoos-ui-pdf-render`, and the app shows them.

| Feature | Status |
|---------|--------|
| Page modes: continuous, horizontal, single, dual, book, presentation, card | Supported (some modes have known limits) |
| Notebook layout | Helper only, not a page mode |
| Zoom, fit, pan, pinch, wheel, double-tap | Supported in every page mode; see `viewport` |
| Search, outline, destinations, links | Supported; streamed viewers have geometry only |
| Thumbnails | Supported, with a 32-entry cache |
| Page-turn state and frames | Supported; the app paints the frames |
| Pointer page turns: flipbook drag (soft, hard, and divider leaves) and notebook drag | Supported as geometry; the app paints the poses (see `turn_pointer`) |
| Streamed loading from a `PageSource` | Supported; a render reads only the byte ranges of its page |
| Page cache and prefetch window | Supported: `render_page_cached`, `prefetch_plan`, `prefetch_step` (run on a worker by the caller) |
| Export | Page images only |
| Background jobs (find, render, thumbnails, forms, navigation) | Not in this crate; use `penoos-ui-pdf-services` |

## Example

```rust
use penoos_ui_pdf_core::Limits;
use penoos_ui_pdf_viewer::{PageMode, PdfViewer};

let bytes = std::fs::read("file.pdf")?;
let mut viewer = PdfViewer::open_bytes(bytes, Limits::default())?;
viewer.set_mode(PageMode::Continuous);
let visible = viewer.render_visible(&Limits::default())?;
// visible: Vec<(page index, RasterImage)>
```

A pointer turn needs a book layout and `FlipEffect::Book`. Send every pointer event to
`turn_pointer` first and to `pointer` when it returns `TurnEvent::NotHandled`. Paint
`flip_frame(page_width)` while a turn is in progress, and call `advance_turn(elapsed_ms)` from
your frame loop after a release.

```rust
use penoos_ui_pdf_viewer::{FlipEffect, PageMode, PdfViewer, Pointer, TurnEvent};

viewer.set_mode(PageMode::Dual);
viewer.set_flip(FlipEffect::Book);
if viewer.turn_pointer(Pointer::Down { id, x, y }, now_ms) == TurnEvent::NotHandled {
    viewer.pointer(Pointer::Down { id, x, y }, now_ms);
}
```

## Known limits

Open limits, with priorities and next steps, are in [docs/known-limits.md](./docs/known-limits.md).
The consolidated register is in [doc 13 §14](../../../docs/architecture/drafts/13-pdf-subsystem.md).
The plan for the PDF subsystem is in [docs/planning.md](../../../docs/planning.md).
