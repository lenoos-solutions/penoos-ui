# 13 — PDF Subsystem

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.0      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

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
| `penoos-pdf-viewer`   | Components, layouts, flip engine, tools, search UI                   | framework crates, `penoos-pdf-render` |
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

## 14. Change log for this document

- 0.2.0 (2026-11-28): display, HiDPI, and frame pacing subsection (2.3.1) linked to doc 18. Open questions linked to the register (20).
- 0.1.0 (2026-11-29): first PDF subsystem draft.
