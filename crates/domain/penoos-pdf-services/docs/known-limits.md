# penoos-pdf-services: known limits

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
| KL-PDF-46 | P1 | Web | No Web Worker binding. On wasm32 every job runs inside `submit` on the calling (UI) thread, so a long find or render blocks it. | Web Worker pool with `postMessage`; send the bytes as a transferred buffer. |
| KL-PDF-47 | P1 | Threads | Inline mode opens the viewer again for each whole-file job (thumbnail, navigate, form set), so a thumbnail grid re-parses the file for every cell. | Keep one viewer per inline service, once `PageSource` is `Send` or the viewer can own an `Arc<[u8]>`. |
| KL-PDF-48 | P1 | Cancellation | Cancellation is checked between pages and before each result. A single core parse or page interpretation cannot be stopped, and a text search within one page is one core call. | Check inside the page interpreter and the text search, per operator budget. |
| KL-PDF-49 | P2 | Scheduling | Two FIFO queues and no aging: a long run of high jobs (for example a find over a large file) delays thumbnails indefinitely. There is no priority by viewport. | Aging for low jobs; viewport-based priority for thumbnails and prefetch. |
| KL-PDF-50 | P1 | Memory | Each worker holds its own copy of the file bytes (`PdfViewer` owns a `Vec`), plus its viewer caches. The thumbnail cache keeps 32 images of up to 2048 px a side. These are not counted in the event budget. | A viewer constructor that takes `Arc<[u8]>`; count the viewer caches against a budget. |
| KL-PDF-51 | P1 | Memory | A render is rasterized before the event budget is checked, so an over-budget result costs its full render time and memory. | Estimate the output size from the page box, and refuse before rendering. |
| KL-PDF-52 | P1 | Prefetch | A prefetched page that fails to render is skipped without a report. | Emit a per-page `Failed` progress event and keep going. |
| KL-PDF-53 | P1 | Find | One page whose text cannot be read fails the whole find. | Report the page as a failure event and continue to the next page. |
| KL-PDF-54 | P2 | Performance | Each find, render and prefetch job opens the document again (cross-reference table and page tree), and nothing is shared between jobs. `Services::open` does not validate the file, so a bad file is reported by each job. | Parse once per worker and reuse the page tree; validate in `open`. |
| KL-PDF-55 | P2 | Render | `rotation` turns the bitmap after rasterizing, which costs a copy. Scale is capped at 8. | Rotate the page transform before rasterizing; make the cap configurable if a host needs more. |

Last reviewed: 2026-12-02.
