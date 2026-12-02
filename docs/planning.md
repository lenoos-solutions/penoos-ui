# PDF subsystem: planning

| Field        | Value      |
|--------------|------------|
| Status       | Working plan |
| Last updated | 2026-12-02 |
| Architecture | [doc 13](./architecture/drafts/13-pdf-subsystem.md) |
| Limits       | [doc 13 §14](./architecture/drafts/13-pdf-subsystem.md) (the register) and each crate's `docs/known-limits.md` |

This plan tracks the PDF crates against the architecture. It is a planning document, not a
decision record. Decisions stay in doc 13 and doc 20. Work starts from the highest-priority open
limit, as [AGENTS.md §3.5](../AGENTS.md) requires.

## 1. Crates

| Crate | Role |
|-------|------|
| `penoos-pdf-core` | Parser, content interpreter, fonts, images, security, signatures, forms, layers, attachments, GIF. |
| `penoos-pdf-render` | Display list to draw commands; native raster canvas; web canvas binding (feature `web`); PNG. |
| `penoos-pdf-viewer` | Renderer-neutral viewer state: layouts, viewport, cache, prefetch, page turns, tools. |
| `penoos-pdf-services` | Cancelable background jobs: find, render, thumbnails, navigation, form writes, prefetch. |

## 2. Interaction features

These are the four requests in the current plan, with their verified status.

| Area | Request | Status | Open limits |
|------|---------|--------|-------------|
| Zoom, pan, touch | Pinch, touch, zoom, and pan in every view: continuous, single, flip, card, notebook. | Done for all 11 page modes (viewport model, pinch, double-tap, fit-width, fit-page). | KL-PDF-35 (horizontal modes render every page). |
| Range loading | Load and render a few pages before and after the current page; support large files. | Partly done. Page cache with count and byte budgets, prefetch window per mode, and cached rendering. | KL-PDF-33: a single-page render of a streamed file still reads the whole file, because core has no read tracking. |
| Page turn | Realistic grab-and-drag page turns: corner and edge grabs; soft, hard, and divider pages for the flipbook; vertical drag for notebook. | Done as geometry. The app paints the frames. | KL-PDF-43 (a two-piece curl, not a bent surface), KL-PDF-44 (no drag in continuous vertical), KL-PDF-45 (divider content still listed in `visible()`). |
| Async services | Async find, render, thumbnails, forms, and navigation, cancelable and off the UI thread. | Done on native (worker pool, two priority queues, cancellation, byte budget). wasm runs jobs inline. | KL-PDF-46 (no Web Worker binding), KL-PDF-48 (cancellation is per page), KL-PDF-50 and KL-PDF-51 (memory), KL-PDF-52 and KL-PDF-53 (skipped prefetch and find failures). |

## 3. Next steps, in priority order

1. **KL-PDF-45 (P1):** blank divider pages in `visible()` and the render paths. This is a user requirement.
2. **KL-PDF-33 (P1):** per-page range reads for streamed files. This needs core to track reads, so a sparse file is never rendered silently blank. It is the largest remaining item for large files.
3. **KL-PDF-46 (P1):** Web Worker binding for the services crate, so the browser UI thread never runs a job.
4. **KL-PDF-50, KL-PDF-51 (P1):** share the file bytes across workers instead of copying them, and check the event budget before rasterizing.
5. **KL-PDF-35 (P1):** lazy window for horizontal modes, as continuous mode already has.
6. **KL-PDF-52, KL-PDF-53 (P1):** report prefetch and find failures per page, not silently.
7. **KL-PDF-43 (P2):** a mesh pose for a smooth curl, when a native painter needs it.

## 4. Architecture-level work still open

- Standard-14 text needs a font source decision (OQ-PDF-03).
- Signature verification needs a CMS verifier decision (OQ-PDF-04).
- PDF/UA reflow is not started (KL-PDF-41).
- The three page-turn modules (`book.rs`, `turn.rs`, `page_turn.rs`) overlap in name and should be merged once the turn API is settled.

## 5. Verification rule for each step

Each step is done when:

- `cargo test` for the crates it touches passes, and clippy passes with `-D warnings`.
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` passes for those crates.
- The crate's `docs/known-limits.md` and doc 13 §14 agree on every ID.
- The change is committed with a PATCH version bump, and the drafts and changelog entries match.
