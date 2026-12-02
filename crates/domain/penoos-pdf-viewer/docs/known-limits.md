# penoos-pdf-viewer: known limits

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
| KL-PDF-32 | P1 | Loading | Streamed viewers have page geometry only: no text, links, outline, fields, or search. | Read objects lazily through the chunked buffer. |
| KL-PDF-33 | P1 | Loading | The first render of a streamed file reads the whole file. Core reads an object up to its `endobj` and a stream up to its `endstream` with no read tracking, so a range read of one page cannot yet be shown to cover its bytes. | Read tracking in penoos-pdf-core, or an xref reader that exposes object extents, so a page loads only its object closure (doc 13 §2.2). |
| KL-PDF-34 | P1 | HiDPI | The device pixel ratio is ignored; the scale is zoom only. | Scale by the device pixel ratio (doc 13 §2.3.1). |
| KL-PDF-35 | P1 | Modes | Horizontal mode renders every page, with no lazy window. | Virtualise the horizontal layout the way continuous mode does. |
| KL-PDF-36 | P1 | Annotations | Highlights and shapes are kept in memory; nothing writes them to the file. | Save through the incremental-update writer (KL-PDF-20). |
| KL-PDF-37 | P1 | Export | Export is page images only. There is no flattened PDF and no watermark export. | Flattened PDF export (doc 13 §1.2). |
| KL-PDF-38 | P2 | Modes | Dual mode has no cover-offset option. | Add the option. |
| KL-PDF-39 | P2 | Modes | `Continuous` and `ContinuousVertical` behave identically. | Consolidate into one variant before 1.0. |
| KL-PDF-40 | P2 | Notebook | Notebook is a layout helper, not a UI mode. | Consume the helper from a `penoos-ui-components` view. |
| KL-PDF-41 | P2 | Structure | PDF/UA reflow is not started. | Structure-tree parser and reflow layout (doc 13 stage E). |
| KL-PDF-42 | P2 | Links | `follow_link` returns `bool`. External targets are read through `link_target`. | Return a typed result. |
| KL-PDF-43 | P2 | Page turns | The soft curl is a two-piece fold: a rotated base and a reflected tip, not a bent surface. A painter cannot draw a smooth bend from it. | Add a mesh pose to `FlipFrame` when a native painter needs smoother curls. |
| KL-PDF-44 | P2 | Page turns | Continuous vertical has no page-turn drag. Its column shows every page, so it has no single page to turn. | Decide whether a drag is wanted there, or keep continuous modes scroll-only. |
| KL-PDF-45 | P1 | Page turns | A divider page is blank only in turn faces. `visible()` still lists its page content, so a static view shows it. | Blank divider pages in `visible()` and in the render paths. |

Last reviewed: 2026-12-02.
