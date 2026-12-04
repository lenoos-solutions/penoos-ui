# Changelog

All notable changes to Penoos UI are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Architecture document changes are
logged separately in [docs/architecture/drafts/CHANGELOG.md](docs/architecture/drafts/CHANGELOG.md).

## [Unreleased]

### Added

- `penoos dev` (KL-CLI-01 closed): serves a dist folder, polls the watched sources every 500 ms, runs an optional `--build` command after each change (after the saves settle), and reloads every open page when the build succeeds. Options: `--dir`, `--addr`, `--watch`, `--build`. The server answers only local requests, refuses paths outside its folder, and injects the reload client into HTML pages. Limits KL-DEV-02 to KL-DEV-05 are in [penoos-ui-devserver](crates/tooling/penoos-ui-devserver/docs/known-limits.md). Reloads use server-sent events; the WebSocket patch channel is still open.

### Changed

- Repository: `Cargo.lock` and every `*.lock`, `*.log`, `*.bak`, and `.DS_Store` file are ignored and no longer tracked. CI and the publish script drop `--locked`. Every `wasm-bindgen` pin is exact (`=0.2.130`), and `WASM_BINDGEN_VERSION` in `gate.yml` replaces the version that CI read from the lockfile. The lint job fails if a pin differs. Doc 31 is 0.2.0.
- `penoos serve` help and docs now say it validates a dist folder only. `penoos dev` serves files.

### Added

- `examples/component-gallery` (`penoos-ui-component-gallery`): a client-side catalog of 57 components with a search field, a category filter, live variant demos, and links to each component's docs and source. Host tests check that every component doc has a catalog entry and that every demo renders. A headless Chrome test checks search and filter. Known limits are in [KL-GAL-01..04](examples/component-gallery/docs/known-limits.md).
- VS Code: gallery launch configurations (Chrome attach, Chrome launch with the debug bundle, and tests) and the tasks `gallery: build wasm (debug)`, `gallery: serve (background)`, and `gallery: build and serve (debug)`.

### Changed

- Workspace: every crate under `crates/` and every example is named `penoos-ui-<area>` (was `penoos-<area>`), and each crate folder under `crates/` matches its name. The library names are `penoos_ui_<area>`. The CLI binary is still `penoos`. This is the crate naming rule in doc 29 §1 and §6. The five crates published to crates.io as `penoos-3d-core`, `penoos-a11y-check`, `penoos-bench`, `penoos-hot-reload`, and `penoos-json` at 0.1.46 keep their old names on the registry.

- CI/CD: `.github/workflows/ci.yml` runs lint and test on pull requests and pushes to `develop`, and the full gate (prepare, lint, test, browser tests, build, package) on `main`. `release.yml` runs on tags `v*.*.*`: it verifies the tag, runs the full gate, publishes the crates to crates.io in dependency order behind the `crates-io` environment, and creates the GitHub release with the changelog notes and checksummed crate files. Procedures, flowcharts, and the SRE runbook are in [doc 31](docs/architecture/drafts/31-cicd-and-release.md).
- Release scripts in `scripts/release/`: `publish_crates.py` (check, order, package, and a resumable publish), `verify-tag.sh`, and `release-notes.sh`.
- Development: `docs/guides/development.md` (setup check, build, test, examples, hydration, build and watch, hot-reload status, troubleshooting) and `docs/guides/debugging.md` (VS Code launch and attach configurations, tasks, browser debugging, notes). The README has step-by-step install paths for macOS, Linux, and Windows.
- VS Code: shared launch configurations for every binary example and the `penoos` CLI, a package picker that debugs unit tests of any of the 53 workspace packages, an integration-test picker, native and Chrome attach, and tasks for build, test, clippy, and the todo app. Recommended extensions are in `.vscode/extensions.json`.
- `examples/todo-ssr-hydrate/build.sh --debug` builds the browser bundle with DWARF for the browser debugger (about 15 MB, against 224 KB for release).
- Known limits: `examples/counter-csr`, `examples/desktop-hello`, `examples/native-gtk-hello` (KL-EX-*), and `examples/responsive-dashboard` KL-DASH-02. `penoos-ui-cli` KL-CLI-09 (unpinned wasm-bindgen-cli) and KL-CLI-10 (no native Windows installer).
- Architecture: 3D feature plan ([doc 30](docs/architecture/drafts/30-3d-feature-plan.md)) with a feature catalog, a 17-crate plan, stages A to E, three example crates, and an estimate of about 63,500 lines and 78 person-weeks. ADR-005 (Proposed) covers the GPU device layer. ([doc 30](docs/architecture/drafts/30-3d-feature-plan.md)) with a feature catalog, a 17-crate plan, stages A to E, three example crates, and an estimate of about 63,500 lines and 78 person-weeks. ADR-005 (Proposed) covers the GPU device layer.
- `penoos-ui-3d-core`: known limits KL-3D-09 to KL-3D-14 record the planned input, debug, physics, audio, XR, and scene gaps.

### Changed

- Workspace: all 43 crates that are not examples are publishable (`publish = true` in `[workspace.package]`). The 10 examples set `publish = false`.
- Workspace: Rust edition 2024 (was 2021). `penoos new` scaffolds use edition 2024. Clippy's `collapsible_if` fixes use let-chains; the drop-order changes of the 2024 edition were reviewed and are benign.
- Architecture: physics, WebXR, spatial audio, and device input are in the 1.x scope (docs 14 and 16). Native AR and VR stay post-1.0.
- `penoos-ui-pdf-services`: Web Worker binding on wasm32 (`WorkerServices`, `pdf_worker_main`, `web/worker.js`). Jobs and events cross `postMessage`; file bytes are transferred once per worker. Browser tests pass in headless Chrome.

### Changed

- `penoos-ui-pdf-services`: the file bytes are one shared allocation across workers. A render is refused by its pixel size before rasterizing when it exceeds the event budget. Prefetch and find report a failing page and continue (`PageFailed` event).
- `penoos-ui-pdf-viewer`: `ContinuousHorizontal` renders and caches only the pages in its x window (`visible_range_x`, `scroll_to_x`).
- `penoos-ui-pdf-core`: sparse documents (`Document::open_sparse`) read only loaded byte ranges and fail on any read outside them, so a missing range is an error, not a blank page.
- `penoos-ui-pdf-viewer`: streamed renders load only the ranges a page needs. A 2.1 MB padded file renders one page after reading 9.4% of its bytes (KL-PDF-33 closed).
- `penoos-ui-pdf-viewer`: divider pages are blank. `CanvasPage::blank` is set, their text is empty, and their render is white without rasterizing the content.

### Added

- `docs/planning.md`: PDF subsystem plan with the verified status of zoom, range loading, page turns, and async services, and the next steps in priority order.
- `penoos-ui-pdf-services`: new crate. Cancelable background jobs for find, render, thumbnails, navigation, form writes, and prefetch. Native uses a worker pool with two priority queues and a byte budget for results. wasm runs jobs inline; Web Workers are not yet implemented.
- `penoos-ui-pdf-viewer`: page-turn drag for the flipbook (soft, hard, and divider pages; corner and edge grabs; release by position or flick) and vertical page drag for notebook. Geometry only; the app paints the frames.

### Changed

- `penoos-ui-pdf-viewer`: zoom, fit-width, fit-page, pinch, pan, wheel factor, and double-tap work in every page mode (`viewport` module). `set_zoom` clamps to 10% to 800% (was 25% to 400%). Content smaller than the view is centred.
- `penoos-ui-pdf-viewer`: `render_visible` takes its images from a page cache (12 entries, 128 MiB). Presentation and Notebook render each page at its own fit scale.
- Docs: each PDF crate has a README and a `docs/known-limits.md` with prioritised limits. Architecture doc 13 §14 holds the consolidated register (KL-PDF-01 to KL-PDF-42). AGENTS.md §3.5 requires future work to start from the highest-priority open limit.

### Added

- `penoos-ui-pdf-viewer`: a page cache keyed by page, scale, and rotation, kept to a prefetch window (`PrefetchWindow`, one page before and two after by default). `window_pages`, `prefetch_plan`, and `prefetch_step` (one page per call, so a worker can stop between calls), `render_page_cached`, `cache_stats`, and `range_stats` for streamed files.

- `penoos-ui-pdf-core`: signing through a pluggable `Signer` (the library never holds a key; the CMS blob is embedded into a placeholder, with no CMS verification). `Pkcs11Signer` is a documented stub. Encryption on write for R4 (AES-128). CMYK uses a polynomial SWOP-to-sRGB approximation (pdf.js coefficients).
- `penoos-ui-pdf-render`: PNG encoding with stored deflate blocks (uncompressed).
- `penoos-ui-pdf-viewer`: `export_page_images` for saving pages as images. Printing is left to the platform dialog. PDF/UA reflow is not started.
- `penoos-ui-pdf-core`: optional content layers (visibility applied when drawing), embedded files and file attachments with a size limit, signature fields (byte ranges and SHA-256 digest, always reporting that the certificate chain and signature are not verified), incremental-update form writing, and GIF decoding.
- `penoos-ui-pdf-viewer`: layers, attachments, and a notebook layout helper.
- `penoos-ui-pdf-viewer`: `flip_frame` picks the frame a painter draws for a turn from the flip effect, page mode, and reduced motion.
- `penoos-ui-pdf-viewer`: page-turn flip state (`begin_flip`, `set_flip_progress`, `finish_flip`, `cancel_flip`), with sheet and dual poses, slide and card offsets, easing, and reduced motion that commits turns at once. Pop-ups (`open_popup`, `close_popup`), highlight collection (`add_highlight`), and watermark layout.
- `penoos-ui-pdf-core`: annotation reading (highlight, shapes, ink, notes) and an annotation object writer. Writing an incremental update file is not included yet.
- `penoos-ui-pdf-viewer`: page modes Horizontal, Single, Dual, Book, and Presentation, with `spreads()`. Outline (table of contents) and named and explicit destinations. Page links with an http, https, and mailto allow-list (`link_target` returns the target without following it). Thumbnails with a 32-entry cache. Form fields report kind, read-only flag, and page.
- `penoos-ui-pdf-render`: the web binding draws images through an offscreen canvas.
- `penoos-ui-pdf-core`: SASLprep for R5 and R6 passwords (space mapping, removals, prohibited characters, bidi rule; NFKC is not applied).
- `penoos-ui-pdf-core`: standard security handler. Decrypts revisions 2 to 6 (RC4 40 and 128, AES-128, AES-256) with user and owner passwords (`open_with_password`). Files that need a password fail with `PasswordRequired`. The legacy `PdfDocument::parse` path refuses encrypted files instead of returning an empty text layer. Public-key security and encryption on write are not supported.
- `penoos-ui-pdf-core`: image decoding. Raw samples at 1 to 16 bits, Indexed, Gray, RGB, and CMYK color spaces, stencil masks, soft and explicit masks, and baseline and extended-sequential JPEG (DCTDecode). Progressive JPEG, JPX, JBIG2, CCITT, and LZW are refused with clear errors.
- `penoos-ui-pdf-render`: images are drawn with nearest-neighbour sampling, honoring the clip. The web binding does not draw images yet.
- `penoos-ui-pdf-core`: glyph outlines for embedded fonts: TrueType (simple and composite glyphs, cmap formats 0, 4, 6, 12), CFF and Type 1C (Type 2 charstrings), and Type 1 (eexec, charstrings, seac). Malformed programs return errors.
- `penoos-ui-pdf-render`: text with embedded font outlines is filled as paths. Standard-14 text is not drawn yet.
- `penoos-ui-pdf-viewer`: `render_visible` rasterizes the visible pages at zoom, a continuous layout with `visible_range` for page virtualization, and `open_streamed` for range-based loading from a `PageSource` (re-parse based; streamed viewers have page geometry only). `open_bytes` makes whole-file viewers renderable.
- `penoos-ui-pdf-render`: native CPU rasterizer (`RasterCanvas`, `render_page`) with anti-aliased nonzero and even-odd fills, strokes with joins, caps and dashes, clipping, and rotation. Text and images are not drawn yet.
- `penoos-ui-pdf-render`: new crate. Maps a display list to draw commands, replays them on a `Canvas2d` trait (with a recording test double), and provides a feature-gated (`web`) binding over `web-sys`. Glyph outlines, image decoding, and a native CPU rasterizer are not yet supported.
- `penoos-ui-pdf-core`: display lists and text. `display_list` interprets page content (paths, clipping, colors, text, images, form XObjects, inline images) under operator, item, and nesting limits. Fonts give glyph widths from `/Widths`, the standard-14 AFM tables, and Type0 `/W`. `page_text` extracts text with positions and searches it across kerning. Shading, patterns, transparency, and glyph outlines are not yet supported.
- `penoos-ui-pdf-core`: object parser. Lexer, object model, classic and stream cross-reference tables, object streams, repair mode for damaged files, page tree with inherited attributes, and FlateDecode, ASCIIHex, ASCII85, and RunLength filters. Every read is bounded by `Limits`, and malformed input returns `PdfError`, never a panic. Decryption and fonts are not yet supported.
- `penoos-ui-view`: `KeyEvent::composing` (IME), `Renderer::files` and a drop listener for file zones, and horizontal scroll metrics. `penoos-ui-validate`: `Schema::fields()`, so `AutoField::from_schema` builds fields from a schema.
- `penoos-ui-components`: dropdown menu radio items and submenus; horizontal scroll-area overflow; rich-prompt ignores Enter during IME composition; dropzone file picker and drop (`on_files`); dialog and sheet backdrops (`backdrop`); bottom navigation arrow keys (`arrow_keys`).
- `penoos-ui-view`: `Renderer::scroll_metrics` and `set_scroll_top` (defaults keep existing renderers compiling). `penoos-ui-backend-web` implements them.
- `penoos-ui-components`: the remaining component items across overlays, layout, data, media, and forms: scroll-area axes, max size, reach-end and scroll-to-bottom; sheet resize and snap points; toast regions with a shortcut, swipe, and actions; command palette groups and disabled items; context menu positioning; dialog stacks; popover modal; carousel vertical, dots, and swipe; dropzone file list and validation; tabs vertical, RTL, disabled, closable, and reorder; toolbar items, groups, and pressed state; slider ranges, ticks, and named values; stepper clickable, vertical, errors, and reactive; table selection, sticky header, and spans; pagination page sizes, jump, links, and live region; chips overflow, add input, and reorder; bottom navigation badges and hiding; breadcrumb links, separator, and collapse; image preview, srcset, fallback, and aspect ratio; marquee controls; chat bubble status and grouping; progress buffer, segments, and announcements; accordion animation; multi-select groups, type-ahead, and chips; combobox filter, suggestions, and loading; phone-input countries and validation; date-picker disabled dates and formats; checkbox indeterminate and group; switch confirm and saving; OTP paste and masking; rich-prompt length limit; spinner sizes and captions; empty-state live regions; form submit, validation, error summary, and pending; auto-form repeat, custom, and number formats; split button.
- `penoos-ui-components`: menu bar and navigation menu close on an outside press or focus move (`close_on_outside_press`), and the navigation menu opens on hover with `hover_open()`. Dialog and sheet keep focus inside. Dropdown menus close on outside press or focus.
- `penoos-ui-components`: textarea counts characters, words, bytes, or UTF-16 units (`count_in`) and grows with its content (`auto_grow`). Text fields take `prefix` and `suffix` text. Select options group under `<optgroup>` (`SelectOption::group`).
- `penoos-ui-components`: component states: disabled accordion sections, tabs, and radio options; avatar fallback, status, and groups; badge icon and live status; button icon-only and loading label; card media, footer, and link; collapsible disabled, read-only, and preview; empty-state icon; `kbd` platform keys; label required marker and `control_id`; shimmer and skeleton shapes, groups, and text lines; toggle-group aria labels.
- `penoos-ui-components`: timers for `alert_auto_dismiss` (runs its handler after a delay; Dismiss cancels it), `spinner_with_timeout` (reveals a "still working" message), `tooltip_with_delays` (show and hide delays), and `CarouselProps::autoplay` (rotation with a "Pause slides" button). Each uses the `Timers` port.
- `penoos-ui-platform`: `Pointer::listen_focus` reports the node that gains focus anywhere in the document. `KeyPress::composing` is true while an input method is composing text. `penoos-ui-web-api` implements both.
- `penoos-ui-components`: `DialogProps` and `SheetProps` keep focus inside when focus moves outside them through the pointer port. `SheetProps::close_on_outside_press` closes a sheet on an outside press. `DropdownMenuProps::close_on_outside_press` closes a menu on an outside press (focus returns to the trigger) or when focus leaves it. `popover_closing_outside` closes a popover on an outside press or focus move.
- `penoos-ui-components`: `data_grid` loads rows as the user reaches the end. `RowFeed` holds the rows, the host appends to it, and `on_end` requests the next batch once per new row count. Arrow keys move past the rendered window: the grid scrolls the target row into view and focuses it.
- `penoos-ui-components`: `data_grid` cells open their editor on double-click. `DataColumn::validated(check)` rejects an edit with a message beside the cell (`aria-invalid`) and keeps the editor open. Ctrl+Z (Cmd+Z) undoes the most recent committed edit and reports it through `on_edit`.
- `penoos-ui-components`: `data_grid` status reports the matching row count while a filter is set. It edits cells from the keyboard: `DataColumn::editable(setter)` opens an editor on Enter, and `on_edit` reports each committed edit. It renders only the rows in view (`virtualized`), with spacer rows and ARIA row counts. It resizes columns by pointer drag (`pointer`, with `resizable`). It gains multi-column sorting (`multi_sort`, with a "Clear sorts" control). It gains frozen leading columns (`frozen_columns`) and keyboard column resizing (`resizable`). It gains a "Rows per page" select (`page_sizes`), a "Page number" jump, and an `id` prefix for its controls. It is a table with ARIA grid navigation (roving `tabindex`, arrow keys, Home and End), a case-insensitive text filter over all columns, pagination with "Previous page" and "Next page" buttons, single-column sorting on sortable headers, and row selection with select-all.
- `penoos-ui-components`: `auto_form` supports array paths (`products[3].name`), read-only text and number fields, and a decimal keyboard on number fields. It maps validation errors to fields by path (`AutoFormProps::errors`), groups fields in sections with dotted names, and lays them out in two columns (`two_columns`). It builds a form from typed field descriptions (`AutoField::text`, `number`, `long_text`, `flag`, `choice`). Choices of four or fewer use a radio group, and more use a select. `InputKind::Number` is added for numeric text fields.
- `penoos-ui-platform`: `Pointer` port gains `listen_drag` with `Drag::Move` and `Drag::End` events, for drags. `WebPointer` feeds them from `pointermove` and `pointerup`.
- `penoos-ui-platform`: `Pointer` port with document presses and `contains`, with `FakePointer`. `penoos-ui-web-api` implements it as `WebPointer`.
- `penoos-ui-components`: `DialogProps::close_on_outside_press` and `CommandPaletteProps::close_on_outside_press` close the component on a press outside it, through the `Pointer` port.
- `penoos-ui-pdf-core`: `flate_decode(data, max_out)` decodes FlateDecode (zlib and DEFLATE, all three
  block types) with a hard output limit and a checked Adler-32. It never panics on bad input.
- `penoos-ui-view`: `Renderer::active_element`, `focusable_within`, and `same_node`, with free helpers. Each has a default, so existing renderers keep compiling. The web and test renderers implement them.
- `penoos-ui-components`: dialogs and sheets keep Tab inside while focus is inside them, and return focus to the trigger when they close.
- `penoos-ui-components`: `badge_removable(r, text, variant, on_remove)` adds a close button.
- `penoos-ui-components`: `alert_dismissible(r, variant, title, message, on_dismiss)` adds a
  dismiss button.
- `penoos-ui-components`: `separator_with_label(r, label)` draws a labelled separator such as "or".
- `penoos-ui-components`: `breadcrumb_with_current(r, items, current)` marks a current item that is
  not the last one. `breadcrumb` keeps its signature.

### Changed

- Component pages for badge, separator, and breadcrumb list the new behavior and no longer list
  it under "Not yet".

## [0.1.0] - 2026-11-29

### Added

- Workspace with the reactive core (`penoos-reactive`, `penoos-runtime`), the platform ports and
  web APIs (`penoos-platform`, `penoos-web-api`, `penoos-backend-web`), the view macro and renderer
  (`penoos-macros`, `penoos-view`), the router, SSR, hydration, and server functions.
- Accessible UI components (`penoos-ui-components`) with one page per component in
  `crates/ui/penoos-ui-components/docs/components/`.
- Token-based design system (`penoos-ui-tokens`) and a component stylesheet that uses logical
  properties, visible focus rings, and reduced-motion rules.
- Draft architecture set under `docs/architecture/drafts/` and the Architecture Decision Records.
