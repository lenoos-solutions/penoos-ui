# penoos-ui-pdf-services: known limits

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
| KL-PDF-47 | P1 | Threads | Inline mode opens the viewer again for each whole-file job (thumbnail, navigate, form set), so a thumbnail grid re-parses the file for every cell. | Keep one viewer per inline service, once `PageSource` is `Send` or the viewer can own an `Arc<[u8]>`. |
| KL-PDF-48 | P1 | Cancellation | Cancellation is checked between pages and before each result. A single core parse or page interpretation cannot be stopped, and a text search within one page is one core call. | Check inside the page interpreter and the text search, per operator budget. |
| KL-PDF-49 | P2 | Scheduling | Two FIFO queues and no aging: a long run of high jobs (for example a find over a large file) delays thumbnails indefinitely. There is no priority by viewport. | Aging for low jobs; viewport-based priority for thumbnails and prefetch. |
| KL-PDF-50 | P1 | Memory | The file bytes are one shared `Arc<[u8]>`, but each worker's viewer keeps its own caches: the page cache (128 MiB by default) and the thumbnail cache (32 images of up to 2048 px a side). These caches are not counted in the event budget. | Count the viewer caches against a budget. |
| KL-PDF-54 | P2 | Performance | Each find, render and prefetch job opens the document again (cross-reference table and page tree), and nothing is shared between jobs. `Services::open` does not validate the file, so a bad file is reported by each job. | Parse once per worker and reuse the page tree; validate in `open`. |
| KL-PDF-55 | P2 | Render | `rotation` turns the bitmap after rasterizing, which costs a copy. Scale is capped at 8. | Rotate the page transform before rasterizing; make the cap configurable if a host needs more. |
| KL-PDF-58 | P1 | Web | In the Web Worker a running job cannot be cancelled. The worker reads messages only between jobs, so `cancel` and the next job wait until the running job ends. A long find or render blocks the worker's queue. | Let the worker check a cancel flag between pages, for example through a `SharedArrayBuffer`, or run jobs in slices. Same root cause as KL-PDF-48. |
| KL-PDF-59 | P1 | Web | `WorkerServices` runs one module worker. Parallel jobs need several services, and each one holds its own copy of the file bytes and viewer caches. | A worker pool that shares the bytes: one `load` message per worker, jobs routed by load. |

Last reviewed: 2026-12-02.
