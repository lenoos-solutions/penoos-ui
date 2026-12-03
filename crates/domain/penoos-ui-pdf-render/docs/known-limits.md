# penoos-ui-pdf-render: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in [doc 13 §1](../../../../docs/architecture/drafts/13-pdf-subsystem.md), or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

The consolidated register, with every crate, is [doc 13 §14](../../../../docs/architecture/drafts/13-pdf-subsystem.md#14-known-limits-and-implementation-priority).

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-PDF-22 | P0 | Fonts | Standard-14 text is not drawn: there are no embedded outlines and no licence-clear font data in the repository. | Decide the font source (OQ-PDF-03), then outlines for the 14 base fonts. |
| KL-PDF-23 | P1 | Text | Text render modes stroke, clip, and invisible are not drawn. Rotated or skewed text keeps only its origin and size. | Glyph placement through the full text matrix; render modes. |
| KL-PDF-24 | P1 | Performance | The display list is not cached; each `render_page` call rebuilds it. | Per-page cache keyed by page, as doc 13 §2.3 requires. |
| KL-PDF-25 | P1 | Performance | No tiles, background workers, or progressive low-resolution pass. | Tile renderer and a worker split, as doc 13 §2.3 requires. |
| KL-PDF-26 | P1 | Performance | Each clip operation allocates a full-page coverage mask (64 MB at the pixel cap). | Path-based or sparse clipping. |
| KL-PDF-27 | P1 | Images | Images use nearest-neighbour sampling. The web binding is compile-checked but not run in a browser. | Filtered sampling; a browser test for the web canvas. |
| KL-PDF-28 | P2 | Output | PNG export uses stored deflate blocks, so files are large. | Deflate encoder. |
| KL-PDF-29 | P2 | Geometry | A line width of 0 draws one device pixel. Non-uniform scale uses sqrt(abs(det)) for stroke width. | Exact stroke transform. |
| KL-PDF-30 | P2 | Target | There is no GPU target. Doc 13 §2.1 lists it as optional. | Decide with the performance work (KL-PDF-25). |

Last reviewed: 2026-12-02.
