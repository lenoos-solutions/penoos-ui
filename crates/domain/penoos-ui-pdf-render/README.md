# penoos-ui-pdf-render

Turns a PDF page's display list into pixels. It has a native CPU rasterizer, a backend-neutral
`Canvas2d` trait with a recording double, and a web binding behind a feature flag.

| Feature | Status |
|---------|--------|
| Paths, clipping, transforms, colours, line styles | Supported |
| Embedded font glyphs | Supported as filled paths |
| Images | Supported in the raster canvas; web binding draws through an offscreen canvas |
| Standard-14 text | Not drawn (see known limits) |
| `web` feature (wasm32, `web-sys`) | Compile-checked; not run in a browser |
| PNG encoding | Supported, uncompressed |

## Example

```rust
use penoos_ui_pdf_core::{Document, Limits};
use penoos_ui_pdf_render::render_page;

let bytes = std::fs::read("file.pdf")?;
let doc = Document::open(&bytes, Limits::default())?;
let image = render_page(&doc, 0, 2.0, &Limits::default())?;
// image.width, image.height, and image.pixels (RGBA8, row 0 at the top)
```

## Known limits

Open limits, with priorities and next steps, are in [docs/known-limits.md](./docs/known-limits.md).
The consolidated register is in [doc 13 §14](../../../docs/architecture/drafts/13-pdf-subsystem.md).
The plan for the PDF subsystem is in [docs/planning.md](../../../docs/planning.md).
