# penoos-ui-pdf-services

Cancelable PDF jobs on background workers: find, render, thumbnails, link navigation, and form
writes. The UI thread submits a job and polls for its events, so it never parses or rasterizes.
Work runs on a `std::thread` pool on native, and in a module Web Worker in the browser.

| Feature | Status |
|---------|--------|
| Find over a page range, streamed one `Found` event per matching page | Supported; case-sensitive or not |
| Render a page at a scale, with an extra quarter-turn rotation | Supported |
| Thumbnails, served from the worker's viewer cache | Supported |
| Navigate: `#<page>`, named destinations, URIs (not opened) | Supported |
| Form text field write, returned as the whole file with an incremental update | Supported; encrypted files fail |
| Prefetch of rendered pages at low priority | Supported |
| Two priority queues, cancel before run, cancel between pages | Supported |
| Event byte budget (256 MiB by default); a render reserves its pixel bytes before it rasterizes | Supported |
| Per-page failures: `PageFailed` for an unreadable find page or an unrenderable prefetch page, and the job goes on | Supported |
| Inline mode for wasm32 (jobs run inside `submit`) | Supported; blocks the caller |
| Web Worker on wasm32 (`WorkerServices`): jobs run off the main thread, bytes sent once | Supported; one worker per service (KL-PDF-59), a running job is not cancelled (KL-PDF-58) |

```rust
use std::sync::Arc;
use penoos_ui_pdf_services::{Event, Job, Limits, Services, DEFAULT_WORKERS};

let bytes: Arc<[u8]> = Arc::from(std::fs::read("manual.pdf")?);
let services = Services::open(bytes, Limits::default(), DEFAULT_WORKERS)?;
let job = services.submit(Job::Render { page: 0, scale: 1.5, rotation: None });

// On each UI tick, without blocking:
for event in services.poll() {
    if let Event::Rendered { id, image, .. } = event {
        // paint `image` for job `id`
    }
}
job.cancel(); // stops the job at its next check
```

In the browser, `WorkerServices` runs the same jobs in a module worker. The worker entry is a
small module that calls `pdf_worker_main`; see [web/README](web/README) and the template
[web/worker.js](web/worker.js).

```rust
use penoos_ui_pdf_services::{Event, Job, Limits, WorkerServices};

let services = WorkerServices::new("/pdf/worker.js", bytes, Limits::default())?;
let job = services.submit(Job::Find { query: "alpha".into(), case_sensitive: false, first_page: 0, page_count: None });

// On each UI tick, without blocking:
for event in services.poll() {
    if let Event::Found { id, matches } = event {
        // show `matches` for job `id`
    }
}
```

Limits and open items are in [docs/known-limits.md](docs/known-limits.md).
