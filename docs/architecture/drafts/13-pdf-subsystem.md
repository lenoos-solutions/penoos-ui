# 13 — PDF Subsystem

| Field        | Value      |
|--------------|------------|
| Version      | 0.10.0     |
| Status       | Draft      |
| Last updated | 2026-12-02 |

This document designs `penoos-pdf`, a PDF reader, renderer, and viewer that aims at feature parity with the main capabilities of PDF.js (`pdfjs-dist`) plus the viewing modes listed in the product request. It is delivered as a separate crate family, so apps that do not need PDF pay nothing for it.

PDF.js is a reference for scope and user expectations, not a code base to port. The implementation is written in Rust, with the parser, document model, and rendering core separated from the viewer UI.

## 1. Scope

### 1.1 Document and format support

| Area                     | Requirement                                                                                   | Priority |
|--------------------------|-----------------------------------------------------------------------------------------------|----------|
| Parsing                  | PDF 1.0 to 2.0 object model, cross-reference tables and streams, object streams, linearized files, repair mode for damaged files | P0 |
| Fonts                    | Type 1, CFF, TrueType, OpenType, Type 3, and embedded or substituted standard fonts          | P0       |
| Color                    | DeviceGray, RGB, CMYK (with a documented conversion), ICCBased, Indexed, Separation, DeviceN, Lab | P0 |
| Images                   | JPEG, JPEG 2000, JBIG2, CCITT, Flate, LZW, RunLength, and transparency groups and masks      | P0       |
| Encryption               | RC4 and AES (standard security handler), user and owner passwords, and an explicit password prompt | P0 |
| Text layer               | Text extraction with positions for selection, search, and screen readers                     | P0       |
| Forms                    | AcroForm fields (text, checkbox, radio, choice, signature) and XFA detection (XFA rendering is out of scope for 1.0) | P1 |
| Annotations              | Read and render standard annotations; create and edit highlight, ink, text, shapes, and stamps | P1 |
| Optional content         | Layers (Optional Content Groups) with visibility toggles                                     | P1       |
| Attachments              | List and open embedded files (`EmbeddedFiles`, file attachment annotations)                  | P1       |
| Digital signatures       | Verify signature status (PKCS#7 and CAdES), show signer and validity; signing with a user certificate through a pluggable signer | P1 |
| Multimedia               | Rich media, screen, and sound annotations with a sandboxed player                            | P2       |
| JavaScript in PDF        | Not executed. Detected and reported. See §8.                                                 | Out of scope |

### 1.2 Viewer features

| Area                  | Feature                                                                                              | Priority |
|-----------------------|-------------------------------------------------------------------------------------------------------|----------|
| Navigation            | Table of contents (outline), thumbnails, page number input, previous and next, go to destination    | P0       |
| Links                 | Internal (named destinations, page jumps) and external links, with confirmation for external targets | P0       |
| Search                | Find in document, match count, highlight all, next and previous, whole-word and case options          | P0       |
| Highlighting          | Text highlight tool, saved as annotations                                                             | P1       |
| Shapes                | Rectangle, ellipse, line, arrow, polygon, and freehand ink, saved as annotations                      | P1       |
| Watermarks            | Text and image watermarks rendered on screen (view-only) and as document annotation (export)         | P1       |
| Zoom and fit          | Zoom levels, fit width, fit page, actual size, and pinch zoom on touch                               | P0       |
| Rotation              | Per-view rotation (not saved unless the user confirms)                                              | P1       |
| Popovers and pop-ups  | Pop-up annotations and link previews anchored to the page, closed by Escape                          | P1       |
| Forms                 | Fill form fields with validation and tab order                                                       | P1       |
| Print and export      | Print through the platform dialog; export flattened copy                                             | P1       |

### 1.3 View modes

| Mode                       | Behavior                                                                                       |
|----------------------------|------------------------------------------------------------------------------------------------|
| Vertical continuous        | Pages in one vertical column, lazy rendering around the viewport                               |
| Horizontal continuous      | Pages in one row, scrolled horizontally                                                        |
| Single page                | One page visible at a time                                                                     |
| Two pages (dual)          | Two pages side by side, with a configurable cover page offset                                  |
| Book (spread) mode         | Spreads with the first page as a right-hand cover, matching a printed book                      |
| Flip book (single)         | Realistic page-turn animation for one page at a time (see §4)                                  |
| Flip book (dual)           | Realistic page-turn animation for two-page spreads (see §4)                                    |
| Presentation               | Full screen, one page per step, black background, no chrome, keyboard and pointer advance      |
| Slide mode                 | Slides with transitions between pages (fade, slide, zoom), optional auto-advance               |
| Card mode                  | Pages as cards in a grid or carousel, with drag to reorder in the viewer only                  |
| Notebook mode              | Pages with a ruled or grid background and a writing layer (ink and text notes), saved as annotations |
| Reading mode (vertical)    | Column with a reading width limit, larger text reflow when the document has a text layer       |
| Reading mode (horizontal)  | Row layout with the same width rule                                                            |
| Carousel                   | Horizontal scroll with snap points per page, for touch                                         |

View modes are a `ViewMode` enum plus a layout function `layout(mode, viewport, pages) -> Placement[]`. Layout is pure and tested without rendering.

### 1.4 Embedded media and rich content

- **GIF**: animated GIF images in page content, or in media annotations, play with pause and frame step. Frame timing follows the GIF data, with a minimum frame delay.
- **Video and audio**: rich media and sound annotations play in a sandboxed `<video>` or `<audio>` element. Autoplay is off. Only declared streams are loaded (see §8).
- **Slides**: slide mode (§1.3) with per-page transitions from the PDF `Trans` dictionary when present, otherwise from viewer settings.
- **Carousel**: carousel mode uses the same page renderer.

## 2. Architecture

```mermaid
flowchart TB
    subgraph Core[penoos-pdf core, no UI]
        PARSE[parser: objects, xref, streams]
        CRYPT[crypto: RC4, AES, passwords]
        DOC[document model: pages, resources, outline]
        FONT[font engine]
        IMG[image codecs]
        COLOR[color spaces]
        OPS[content stream interpreter]
        TEXT[text extraction]
        ANNOT[annotations and forms]
        SIG[signatures]
        OC[optional content]
    end
    subgraph Render[Render targets]
        CANVAS2D[Canvas 2D backend]
        RAST[CPU rasterizer]
        GPU[WebGPU or WebGL backend, optional]
    end
    subgraph Viewer[penoos-pdf-viewer UI]
        LAYOUT[view mode layout]
        FLIP[page flip engine]
        TOOLS[tools: highlight, shapes, notes]
        UIC[toolbar, sidebar, find bar, popovers]
    end
    PARSE --> CRYPT --> DOC
    DOC --> OPS
    FONT --> OPS
    IMG --> OPS
    COLOR --> OPS
    OPS --> CANVAS2D
    OPS --> RAST
    OPS --> GPU
    DOC --> TEXT
    DOC --> ANNOT
    DOC --> SIG
    DOC --> OC
    LAYOUT --> UIC
    FLIP --> UIC
    TOOLS --> ANNOT
    CANVAS2D --> UIC
```

### 2.1 Crate split

| Crate                 | Contents                                                             | Depends on                       |
|-----------------------|----------------------------------------------------------------------|----------------------------------|
| `penoos-pdf-core`     | Parser, document model, crypto, fonts, codecs, interpreter, text     | std only (codecs may be optional) |
| `penoos-pdf-render`   | Render targets (Canvas 2D, CPU raster, GPU optional)                 | `penoos-pdf-core`, `penoos-web-api` (web) |
| `penoos-pdf-annot`    | Annotation read and write, forms, watermark and highlight objects    | `penoos-pdf-core`                |
| `penoos-pdf-sign`     | Signature verification and signing trait                             | `penoos-pdf-core`, pluggable crypto |
| `penoos-pdf-viewer`   | Renderer-neutral viewer state: layouts, viewport, cache, page turns, tools | `penoos-pdf-core`, `penoos-pdf-render` |
| `penoos-pdf-services` | Cancelable background jobs (find, render, thumbnails, forms, navigation) on worker threads, inline on wasm | `penoos-pdf-core`, `penoos-pdf-render`, `penoos-pdf-viewer` |
| `penoos-pdf-media`    | GIF decoding, media annotation player bridge                         | `penoos-pdf-core`, `penoos-web-api` (web) |

### 2.2 Parsing and safety

- The parser works on byte slices with bounds-checked reads. Every object, stream length, and recursion depth has a limit (defaults: nesting 64, object count 10 million, decompressed stream size 256 MB, total image pixels 200 megapixels).
- The parser is fuzzed (see [15](./15-quality-security-accessibility.md)) and must never panic on malformed input. Errors are typed and recoverable through the repair path.
- Decompression limits protect against zip bombs (Flate, LZW).

### 2.3 Rendering

- The content stream interpreter emits drawing operations into a display list. The display list is the cache unit: it is built once per page and replayed at any zoom or target.
- Target backends consume the same display list. Canvas 2D is the default web target. The CPU rasterizer is used for native and for server-side rendering (thumbnails, previews, SSR images).
- Tiles: large pages are rendered in tiles of 512 px, so zooming does not need a full re-render. Tiles outside the viewport are evicted under a memory budget.
- Workers: parsing and tile rasterization run in a Web Worker on web (or on background threads on native). The UI thread only places and composites.
- Progressive rendering: low-resolution first, then full resolution, so the first page appears quickly.

### 2.3.1 Display, HiDPI, and frame pacing

- Tiles are rasterized at the device pixel ratio of the host window or canvas, so text stays sharp on HiDPI and on high-resolution monitors. A page moved to a monitor with a different scale is re-tiled, not stretched.
- Flip and slide animations run on the frame pacing rules in [18](./18-rendering-and-displays.md) §5: the animation loop is decoupled from tile rasterization, and a dropped tile never blocks a flip frame.
- Tile rasterization uses the parallelism model in [18](./18-rendering-and-displays.md) §6 (worker pool on web, thread pool on native). Presentation mode uses the screen-capture and multi-monitor rules in [18](./18-rendering-and-displays.md) §7 and §8 when a page is mirrored to another display.
- Backend choice (Canvas 2D, WebGL, or CPU) follows the host selection rules in [18](./18-rendering-and-displays.md) §3.

### 2.4 Text layer and search

- Text extraction keeps glyph boxes, font size, and reading order. The layer is built lazily per page.
- Search runs on the extracted text in a worker. Results are page and box ranges, highlighted by an overlay (not by changing the page pixels).
- Selection maps DOM text spans over the page for copy and screen readers.

## 3. Layers, attachments, and signatures

### 3.1 Optional content (layers)

- The document's `OCProperties` lists groups with default visibility. The viewer shows a layer panel with toggles.
- Visibility is applied during interpretation, so hidden content is never drawn or searched.
- Layer state is per view and is not written to the file unless the user saves a copy.

### 3.2 Attachments

- Embedded files are listed in a sidebar with name, size, description, and MIME type.
- Opening an attachment is a user action. The bytes are handed to the platform file or download API. The viewer never executes attached content.
- Attachments with dangerous types (executables, scripts, HTML) show a warning and require confirmation. The allowlist is configurable.

### 3.3 Digital signatures

- **Verify**: the viewer reads signature dictionaries, computes the byte-range digest, checks the PKCS#7 or CAdES signature, and reports integrity, signer identity, and certificate chain status. Revocation checks are optional and off by default because they need the network.
- **Sign**: signing uses a `Signer` trait. Implementations can use a platform keystore (Windows, macOS, Linux PKCS#11, Android Keystore, iOS Keychain) or a hardware token. The framework does not contain private keys.
- **Incremental update**: signing appends an incremental update, so earlier signatures remain valid. The viewer shows when a document has been modified after signing.
- **Status**: signing is P1 and requires a security review before release. Cryptographic primitives come from audited crates, selected in phase 9 (see the dependency policy D3 in [11](./11-recommendations-and-decisions.md)).

## 4. Page-flip (book) animation

The realistic flip is a dedicated engine, not a CSS trick.

- **Model**: each page is a sheet with a front and back face. The flip is parameterized by a corner (`Top`, `Bottom`) and a progress value in `0..=1`.
- **Geometry**: a cylinder-based curl model gives a curved fold, with the fold line moving across the page. The visible back face is mirrored.
- **Shading**: a shadow gradient is painted on the page under the curl and on the static page beneath. Light direction and intensity are constants in the theme, so the effect is consistent.
- **Rendering**: the flip is drawn on a canvas layer over the page textures. The page textures come from tiles at the displayed zoom.
- **Input**: pointer drag, touch drag, keyboard arrows, and a corner click. The engine follows the pointer and snaps when released (threshold 35% of the page width).
- **Events**: `FlipStart`, `FlipProgress`, `FlipCommit`, `FlipCancel`, `PageChanged`. Events are emitted through the reactive system so apps can observe page changes.
- **Reduced motion**: when `prefers-reduced-motion` is set, the engine uses a crossfade instead of a curl. This is required by WCAG (see [15](./15-quality-security-accessibility.md)).
- **Performance budget**: 60 frames per second on a mid-range phone for a single-page flip, and no layout work during a drag (only transform and draw).
- **Sizing**: the book width adapts to the viewport. Dual mode switches to single mode below a breakpoint.

## 5. Transitions and animations

- Transitions for slide mode: `none`, `fade`, `slide`, `zoom`, `flip`, and a `Trans` dictionary import for PDF-defined transitions.
- All animations are expressed as data (duration, easing, property), and they honor reduced-motion settings.
- Animations run on compositor-friendly properties (transform, opacity) wherever possible.

## 6. Forms and fields

- AcroForm fields are mapped to typed view models (`TextField`, `CheckBox`, `RadioGroup`, `ChoiceField`, `SignatureField`).
- Fields are rendered as real HTML elements over the page, so keyboard and screen reader support comes from the platform.
- Validation uses `penoos-validate` (see 04).
- Tab order follows the `/Tabs` setting and then visual order.
- Form values are kept in the document model until the user saves or exports. JavaScript actions in forms are not run; known simple actions (show or hide, format) can be mapped to rules in a later phase.

## 7. Links, table of contents, and pop-ups

- **Internal links**: named destinations and explicit destinations resolve to a page and view. Jumps keep history, so the back button returns.
- **External links**: shown with the target URL. Opening requires a confirmation dialog. Only `http`, `https`, and `mailto` schemes are allowed by default.
- **Table of contents**: from the outline tree. Collapsible, keyboard navigable, with page numbers.
- **Pop-ups**: annotation pop-ups and link previews appear as anchored popovers. The popover uses the framework's focus trap and Escape handling (see 07).

## 8. Security model for PDF content

PDF is an active format. The viewer treats every document as untrusted.

- **No JavaScript**: PDF JavaScript actions are not executed. They are detected and reported to the user as "This document contains scripts that are not run."
- **No network by default**: external resources (URIs in actions, remote images, remote fonts) are never fetched automatically. Link targets are shown and confirmed before opening.
- **Media sandbox**: rich media and sound annotations run in a sandboxed element with no access to app storage, cookies, or the parent DOM. Only declared stream types are allowed.
- **Resource limits**: see §2.2. Exceeding a limit stops the render with a clear message, and the app keeps running.
- **Crypto**: encrypted documents use audited crypto crates. Passwords are kept in memory only and cleared after use.
- **Threat test suite**: a corpus of malicious and malformed PDFs (billion laughs style objects, cyclic references, oversized images, scripts, invalid signatures) is part of CI. See [15](./15-quality-security-accessibility.md).

## 9. Accessibility of the viewer

- Full keyboard operation of toolbar, sidebar, find bar, and page navigation.
- Pages expose text through the text layer, with reading order from the structure tree when the document is tagged (PDF/UA).
- Tagged PDFs use the structure tree for headings and lists in the accessibility tree.
- Untagged PDFs show a warning and a reflow option.
- Sufficient contrast for viewer controls, zoom and reading mode options for low vision, and a high-contrast theme.
- Screen reader announcements for page changes, search results, and form errors.

## 10. Performance and energy

- Virtualized page list: only pages near the viewport have canvases and text layers.
- Tile cache with a byte budget (default 128 MB web, configurable).
- Workers for parse, rasterize, and search.
- Idle work (thumbnails, text extraction of far pages) runs in `requestIdleCallback` slices and stops when the tab is hidden.
- Benchmarks cover parse time, first page time, tile render time, and flip frame time (see [15](./15-quality-security-accessibility.md)).

## 11. Testing

- **Conformance**: a corpus of public PDF test files (pdf.js and veraPDF-style sets, with license checks) measures render and text results against reference images with a pixel tolerance.
- **Unit tests**: parser, filters, crypto vectors, color conversions, layout functions for each view mode.
- **Visual tests**: screenshot tests for each view mode and the flip engine at fixed progress values.
- **Fuzzing**: `cargo fuzz` targets for parser and filters, running nightly.
- **Accessibility tests**: automated checks plus manual screen reader checks for the viewer (see [15](./15-quality-security-accessibility.md)).
- **Interaction tests**: drag, keyboard, and touch on the flip engine, in headless browsers.

## 12. Phasing

| Stage | Scope                                                                                   | Roadmap phase |
|-------|-----------------------------------------------------------------------------------------|---------------|
| A     | Parser, fonts for standard 14 and embedded TrueType/CFF, Canvas 2D render, vertical continuous mode, text layer, search | 11 |
| B     | Horizontal, single, dual, book, presentation modes, TOC, links, thumbnails, forms (read) | 11 |
| C     | Flip engine (single and dual), slide and card modes, transitions, annotations (highlight, shapes, pop-ups), watermark | 12 |
| D     | Layers, attachments, signature verification, forms (write), notebook mode, GIF and media | 12 |
| E     | Signing, encryption (write), print and export, CMYK and ICC refinement, PDF/UA reflow | 13 |

## 13. Open questions

Open questions are tracked in the single register, [20](./20-decisions-and-open-questions.md), and are not repeated here.

- Whether the CPU rasterizer is in 1.0 or deferred to 1.x: OQ-RND-02 (leaning to 1.0 for SSR thumbnails).
- Whether XFA forms get a read-only fallback in 1.x: OQ-PDF-01.
- Signing key storage on desktop Linux without a keyring: OQ-PDF-02 (PKCS#11 only in 1.0).
- Which licence-clear font data provides the standard-14 glyph outlines: OQ-PDF-03 (see §14, KL-PDF-22).
- Which CMS and X.509 verifier is used, and whether it is a pure-Rust dependency: OQ-PDF-04 (see §14, KL-PDF-16).

## 14. Known limits and implementation priority

Every limit the PDF crates know about is listed here, once, with a stable ID (`KL-PDF-NN`). The
per-crate lists in `crates/domain/penoos-pdf-*/docs/known-limits.md` use the same IDs. A limit is
removed from both places in the change that fixes it.

Priorities, as [AGENTS.md §3.5](../../../AGENTS.md) defines them:

- **P0** blocks a P0 requirement in §1, or is a correctness or safety defect. Work on it first.
- **P1** is a documented requirement that is not blocking.
- **P2** belongs to a later stage, or is a convenience.

Future work on the PDF subsystem starts from the highest-priority open ID.

| ID | Crate | Priority | Area | Limit | Next step |
|----|-------|----------|------|-------|-----------|
| KL-PDF-01 | core | P0 | Images | Progressive JPEG (SOF2), lossless, arithmetic, and 12-bit JPEG are refused. | Progressive decoder, then 12-bit. |
| KL-PDF-02 | core | P0 | Images | JPEG 2000, JBIG2, and CCITT are refused. | One decoder per filter, tested against a reference encoder. |
| KL-PDF-03 | core | P0 | Filters | LZWDecode is not implemented. | LZW decoder with EarlyChange. |
| KL-PDF-04 | core | P1 | Fonts | Type 0 fonts with a non-Identity CMap read codes as two bytes. | Parse predefined and embedded CMaps. |
| KL-PDF-05 | core | P1 | Fonts | Vertical writing (vertical CMaps, W2 and DW2, text rise) is not supported. | Vertical metrics and writing mode. |
| KL-PDF-06 | core | P1 | Fonts | CFF custom Encoding and Expert charsets are not read; CharstringType 1 is rejected. | Read the custom encoding; add Expert charsets. |
| KL-PDF-07 | core | P1 | Fonts | TrueType composite glyphs treat point-matching arguments as zero offset; no post glyph names. | Implement point matching. |
| KL-PDF-08 | core | P1 | Fonts | Type 1 flex is drawn from its end points; FontMatrix uses only its scale term. | Full flex and FontMatrix. |
| KL-PDF-09 | core | P1 | Colour | Separation, DeviceN, and Lab colour spaces paint black. | Tint transforms through functions; Lab conversion. |
| KL-PDF-10 | core | P1 | Colour | ICC profiles are not parsed; CMYK is a polynomial estimate. | Parse ICC profiles. |
| KL-PDF-11 | core | P1 | Graphics | Shading, patterns, alpha, and blend modes are not supported. | Transparency first, then shading and patterns. |
| KL-PDF-12 | core | P1 | Security | The public-key security handler is not supported. | Recipient decryption, after OQ-PDF-04. |
| KL-PDF-13 | core | P1 | Security | Encryption on write covers R4 only. | R6 writer. |
| KL-PDF-14 | core | P1 | Security | SASLprep does not apply NFKC; the bidi check approximates letter classes. | Unicode normalisation data. |
| KL-PDF-15 | core | P1 | Security | AES and hash code is not constant-time. | Constant-time code, or an accepted threat model. |
| KL-PDF-16 | core | P1 | Signatures | No CMS/PKCS#7 verification and no certificate chain; the status reports both as unverified. | CMS verifier, after OQ-PDF-04. |
| KL-PDF-17 | core | P1 | Signatures | The signature field is not attached to a page; no `/M` date; `Pkcs11Signer` is a stub. | Attach to the page; PKCS#11 per OQ-PDF-02. |
| KL-PDF-18 | core | P1 | Forms | Form writes do not regenerate appearance streams. | Appearance streams. |
| KL-PDF-19 | core | P2 | Forms | XFA is detected but not rendered. | Read-only fallback in 1.x (OQ-PDF-01). |
| KL-PDF-20 | core | P1 | Annotations | The annotation writer returns object text; no save path writes it. | Incremental-update writer in the viewer's save path. |
| KL-PDF-21 | core | P2 | Multimedia | RichMedia, Screen, Sound, and Movie annotations are not rendered. | Media follow-up with a sandboxed player. |
| KL-PDF-22 | render | P0 | Fonts | Standard-14 text is not drawn: no embedded outlines and no licence-clear font data. | Decide the font source (OQ-PDF-03), then outlines. |
| KL-PDF-23 | render | P1 | Text | Stroke, clip, and invisible text render modes are not drawn; rotated text keeps only origin and size. | Full text matrix; render modes. |
| KL-PDF-24 | render | P1 | Performance | The display list is not cached; each `render_page` call rebuilds it. | Per-page cache (§2.3). |
| KL-PDF-25 | render | P1 | Performance | No tiles, background workers, or progressive low-resolution pass. | Tile renderer and worker split (§2.3). |
| KL-PDF-26 | render | P1 | Performance | Each clip operation allocates a full-page mask (64 MB at the pixel cap). | Path-based or sparse clipping. |
| KL-PDF-27 | render | P1 | Images | Nearest-neighbour sampling; the web binding is compile-checked, not run in a browser. | Filtered sampling; browser test. |
| KL-PDF-28 | render | P2 | Output | PNG export uses stored deflate blocks, so files are large. | Deflate encoder. |
| KL-PDF-29 | render | P2 | Geometry | A line width of 0 draws one device pixel; non-uniform scale uses sqrt(abs(det)). | Exact stroke transform. |
| KL-PDF-30 | render | P2 | Target | No GPU target (optional in §2.1). | Decide with KL-PDF-25. |
| KL-PDF-32 | viewer | P1 | Loading | Streamed viewers have page geometry only: no text, links, outline, fields, or search. | Lazy object reads through the chunked buffer. |
| KL-PDF-34 | viewer | P1 | HiDPI | The device pixel ratio is ignored (§2.3.1). | Scale by the device pixel ratio. |
| KL-PDF-35 | viewer | P1 | Modes | Horizontal mode renders every page, with no lazy window. | Virtualise the horizontal layout. |
| KL-PDF-36 | viewer | P1 | Annotations | Highlights and shapes are kept in memory; nothing writes them to the file. | Save through KL-PDF-20. |
| KL-PDF-37 | viewer | P1 | Export | Export is page images only; no flattened PDF and no watermark export (§1.2). | Flattened PDF export. |
| KL-PDF-38 | viewer | P2 | Modes | Dual mode has no cover-offset option. | Add the option. |
| KL-PDF-39 | viewer | P2 | Modes | `Continuous` and `ContinuousVertical` behave identically. | Consolidate before 1.0. |
| KL-PDF-40 | viewer | P2 | Notebook | Notebook is a layout helper, not a UI mode. | Consume from a component view. |
| KL-PDF-41 | viewer | P2 | Structure | PDF/UA reflow is not started (stage E). | Structure-tree parser and reflow layout. |
| KL-PDF-42 | viewer | P2 | Links | `follow_link` returns `bool`; external targets go through `link_target`. | Typed result. |
| KL-PDF-43 | viewer | P2 | Page turns | The soft curl is a two-piece fold, not a bent surface. | Mesh pose in `FlipFrame`. |
| KL-PDF-44 | viewer | P2 | Page turns | Continuous vertical has no page-turn drag. | Decide whether a drag is wanted there. |
| KL-PDF-56 | viewer | P1 | Loading | A classic xref table outside the tail costs one parse round per 64 KiB chunk; tables above 16 MiB fail the open. | Read the classic xref table in one bounded pass. |
| KL-PDF-46 | services | P1 | Web | No Web Worker binding. On wasm32 every job runs inside `submit` on the calling (UI) thread, so a long find or render blocks it. | Web Worker pool with `postMessage`; send the bytes as a transferred buffer. |
| KL-PDF-47 | services | P1 | Threads | Inline mode opens the viewer again for each whole-file job (thumbnail, navigate, form set), so a thumbnail grid re-parses the file for every cell. | Keep one viewer per inline service, once `PageSource` is `Send` or the viewer can own an `Arc<[u8]>`. |
| KL-PDF-48 | services | P1 | Cancellation | Cancellation is checked between pages and before each result. A single core parse or page interpretation cannot be stopped, and a text search within one page is one core call. | Check inside the page interpreter and the text search, per operator budget. |
| KL-PDF-49 | services | P2 | Scheduling | Two FIFO queues and no aging: a long run of high jobs (for example a find over a large file) delays thumbnails indefinitely. There is no priority by viewport. | Aging for low jobs; viewport-based priority for thumbnails and prefetch. |
| KL-PDF-50 | services | P1 | Memory | Each worker holds its own copy of the file bytes (`PdfViewer` owns a `Vec`), plus its viewer caches. The thumbnail cache keeps 32 images of up to 2048 px a side. These are not counted in the event budget. | A viewer constructor that takes `Arc<[u8]>`; count the viewer caches against a budget. |
| KL-PDF-51 | services | P1 | Memory | A render is rasterized before the event budget is checked, so an over-budget result costs its full render time and memory. | Estimate the output size from the page box, and refuse before rendering. |
| KL-PDF-52 | services | P1 | Prefetch | A prefetched page that fails to render is skipped without a report. | Emit a per-page `Failed` progress event and keep going. |
| KL-PDF-53 | services | P1 | Find | One page whose text cannot be read fails the whole find. | Report the page as a failure event and continue to the next page. |
| KL-PDF-54 | services | P2 | Performance | Each find, render and prefetch job opens the document again (cross-reference table and page tree), and nothing is shared between jobs. `Services::open` does not validate the file, so a bad file is reported by each job. | Parse once per worker and reuse the page tree; validate in `open`. |
| KL-PDF-55 | services | P2 | Render | `rotation` turns the bitmap after rasterizing, which costs a copy. Scale is capped at 8. | Rotate the page transform before rasterizing; make the cap configurable if a host needs more. |

Stage status, for orientation: stages A to E are implemented to the extent listed above, and the
open items are the limits in this table. Printing is left to the platform dialog and is not a
limit.

## 15. Change log for this document

- 0.10.0 (2026-12-02): KL-PDF-33 closed. Streamed renders read only the ranges they need (9.4% of a 2.1 MB padded file in the acceptance test) and fail on any missing range. KL-PDF-56 recorded for large classic xref tables.
- 0.9.0 (2026-12-02): KL-PDF-45 closed. Divider pages are blank in the view and in their render.
- 0.8.0 (2026-12-02): KL-PDF-46 to 55 recorded in §14 from the services crate.
- 0.7.0 (2026-12-02): `penoos-pdf-services` crate added to the crate split (§2.1): background jobs for find, render, thumbnails, forms, and navigation, cancelable and polled. Limits KL-PDF-46 to 55 are recorded in §14.
- 0.6.0 (2026-12-02): page turns (KL-PDF-43 to 45 recorded in §14); divider pages are a P1 gap.
- 0.5.0 (2026-12-02): KL-PDF-33 narrowed. The first render of a streamed file still reads the whole file, because core has no read tracking. Opening, the page cache, and the prefetch window are in place; the limit's next step is named in §14.
- 0.4.0 (2026-12-02): KL-PDF-31 closed. Fit-width, fit-page, pinch, pan, and double-tap work in every page mode through the viewport model (§1.2 zoom row).
- 0.3.0 (2026-12-02): known limits register with priorities and stable IDs (§14), with per-crate lists in `docs/known-limits.md`. Open questions OQ-PDF-03 and OQ-PDF-04 added to §13 and the register (20).
- 0.2.0 (2026-11-28): display, HiDPI, and frame pacing subsection (2.3.1) linked to doc 18. Open questions linked to the register (20).
- 0.1.0 (2026-11-29): first PDF subsystem draft.
