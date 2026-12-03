# 17 — Component Behavior Specifications

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

This document defines the expected behavior of the components that the expanded scope introduces: the PDF viewer and its view modes, the flip book, form fields, pop-ups and popovers, carousels and slides, canvas, and the 3D model viewer. Each specification gives props and events, states, keyboard behavior, an accessibility contract (role, name, states, live regions), and the WCAG 2.2 criteria it must meet (see [15](./15-quality-security-accessibility.md)). Visual references are in [mockups/](./mockups/).

Rules that apply to every component below:

- **Opt-in state**: components never start in a state that needs a permission or a network call (see [12](./12-web-apis-extended.md)).
- **Keyboard first**: every action has a keyboard path. Pointer and touch are equal, not extra.
- **Reduced motion**: when `prefers-reduced-motion` is set, animations become crossfades or instant changes. Nothing that moves is required to understand content.
- **Focus is visible**: focus indicators meet WCAG 2.4.11 (Focus Not Obscured, minimum) and 2.4.13 (Focus Appearance, enhanced target).
- **Target size**: pointer targets are at least 24×24 CSS px (WCAG 2.5.8), and 44×44 for primary touch actions where feasible.
- **No hidden state**: changes in mode, page, or selection are announced (WCAG 4.1.3 Status Messages).

## 1. PDF viewer

Mockup: [pdf-viewer-modes.svg](./mockups/pdf-viewer-modes.svg).

### 1.1 Props and events

| Name | Kind | Description |
|------|------|-------------|
| `document` | prop | `PdfDocument` handle from `penoos-ui-pdf-core`. |
| `mode` | prop | `Vertical`, `Horizontal`, `Single`, `DualPages`, `Book`, `FlipSingle`, `FlipDual`, `Presentation`, `Slide`, `Card`, `Notebook`, `Reading`, `Carousel`. |
| `page` | prop/event | Current page, 1-based. Two-way bound. |
| `zoom` | prop/event | `Fit width`, `Fit page`, `Actual`, or a numeric scale. |
| `on_page_change` | event | Fired after the page is committed. |
| `on_mode_change` | event | Fired when the mode changes. |
| `on_search` | event | Fired with the result count and the active match index. |
| `on_link` | event | Fired for internal (page) and external (URL) links. External links require confirmation (see §1.4). |

### 1.2 Accessibility contract

| Element | Role | Accessible name | States and properties | Notes |
|---------|------|-----------------|-----------------------|-------|
| Viewer root | `document` | Document title | `aria-busy` while loading | Pages are not separately focusable in continuous modes. |
| Page container | `group` | "Page N of M" | `aria-roledescription="page"` | Each rendered page has a text layer for screen readers. |
| Toolbar | `toolbar` | "PDF tools" | arrow-key roving focus | |
| Mode selector | `combobox` or `radiogroup` | "View mode" | `aria-expanded`, selected value | Mode change is announced politely. |
| Page field | `spinbutton` | "Current page" | `aria-valuemin=1`, `aria-valuemax=M`, `aria-valuenow=N` | Typing a page number navigates on Enter. |
| Search field | `searchbox` | "Find in document" | `aria-describedby` points to the result count | Result count uses a polite live region. |
| Sidebar | `complementary` | "Document outline" | Tree for outline, list for thumbnails | Outline uses `tree`, `treeitem`, `aria-level`. |
| Status region | `status` | (none) | `aria-live="polite"` | Reports "Page 4 of 24", "3 matches", "Mode: Book". |

### 1.3 Keyboard map

| Key | Action |
|-----|--------|
| Page Down, Right, Down (continuous modes) | Next page |
| Page Up, Left, Up | Previous page |
| Home, End | First or last page |
| Ctrl/Cmd + F | Open find |
| Enter / Shift+Enter (in find) | Next or previous match |
| + / - / 0 | Zoom in, zoom out, fit width |
| Escape | Close find, or leave Presentation mode |
| Tab | Moves through toolbar, then document, then sidebar |

Presentation mode also has Space and Right to advance, and Backspace and Left to go back.

### 1.4 Behavior details

- **Modes** change layout only. Page state (current page, zoom, search) is kept across modes.
- **Search** results are highlighted in the text layer. The active match is scrolled into view and announced. Search is local, with no network calls.
- **External links** show a confirmation dialog (see §4) before navigating. The URL is shown in full.
- **Forms** use the form layer (see §2). Focus moves in tab order, and a failed validation keeps focus on the first invalid field.
- **Signatures** (digital) show a status (valid, unknown, invalid) as text plus an icon. Color is never the only signal (WCAG 1.4.1).
- **Reading mode** strips decorative chrome, increases line spacing, and provides a theme switch with contrast ratios of at least 4.5:1 (1.4.3).

## 2. Flip book

Mockup: [pdf-flip-book.svg](./mockups/pdf-flip-book.svg).

### 2.1 Props and events

| Name | Kind | Description |
|------|------|-------------|
| `pages` | prop | Page source. Two pages per spread in dual mode. |
| `spread` | prop/event | Current spread index. |
| `duration` | prop | Flip duration in ms (default 600). Ignored under reduced motion. |
| `curl` | prop | `Realistic` (default) or `Simple` (fade and slide). |
| `on_flip_start`, `on_flip_progress`, `on_flip_end` | event | Drag and animation lifecycle. |

### 2.2 Behavior

- The realistic curl uses a shadow under the lifted page and a gradient on the curled back face (see the mockup). The shadow and curl are derived from the flip progress (0..1), so the pointer can scrub the turn.
- A drag starts a flip only after a 6 px threshold, so scrolling and text selection still work.
- A turn that is released before 50% progress returns to the previous spread. A release after 50% completes the turn.
- Clicking or tapping the page edge flips by one spread. The edge hit area is at least 24 px wide.
- **Reduced motion**: the flip becomes a crossfade of 150 ms, and the spread changes at once.
- **Accessibility**: the flip book is a wrapper around the same page list. Keyboard users use arrow keys (see §1.3) and the spread change is announced ("Pages 4 and 5 of 24"). The drag gesture is never required. Each page keeps its text layer.

### 2.3 Accessibility contract

| Element | Role | Name | Notes |
|---------|------|------|-------|
| Book | `group` | "Flip book, pages 4 and 5 of 24" | Updated on each spread change. |
| Next and previous | `button` | "Next pages" / "Previous pages" | Visible even when touch flipping is used. |
| Spread announcer | `status` | (none) | Polite, debounced to avoid repeated announcements during drag. |

WCAG: 2.1.1 Keyboard, 2.2.2 Pause, Stop, Hide (flip animations stop under reduced motion), 2.3.3 Animation from Interactions.

## 3. Form fields and validation

### 3.1 Field components

`TextField`, `NumberField`, `DateField`, `Select`, `Checkbox`, `RadioGroup`, `Switch`, `FileField`, `SignatureField`, and `PdfFormField` (the same props, bound to PDF AcroForm fields).

| Prop | Description |
|------|-------------|
| `label` | Required. Always rendered as a visible `<label>` (WCAG 1.3.1). |
| `help` | Optional help text, linked with `aria-describedby`. |
| `error` | Optional error text, linked with `aria-describedby` and `aria-invalid`. |
| `required` | Sets `aria-required`, and a text indicator, not only an asterisk. |
| `autocomplete` | Required for personal data fields (WCAG 1.3.5). |

### 3.2 Behavior

- **Validation timing**: a field validates on blur and on submit. It does not validate on each key stroke, to avoid announcing errors while typing.
- **Errors** appear next to the field and in a summary at the top of the form. Focus moves to the summary when submit fails (WCAG 3.3.1 Error Identification and 3.3.3 Error Suggestion).
- **Redundant entry**: the framework does not ask for data already entered in the same process (WCAG 3.3.7, Redundant Entry).
- **Accessible authentication**: no cognitive function test is required for login. Paste is allowed (WCAG 3.3.8).
- **Target size**: checkboxes and radio buttons have a hit area of at least 24×24 px, including the label (WCAG 2.5.8).
- **Dragging alternatives**: `FileField` drop zones have a button alternative (WCAG 2.5.7).

### 3.3 Accessibility contract

| Component | Role | Required states |
|-----------|------|-----------------|
| `TextField` | `textbox` | `aria-invalid`, `aria-required`, `aria-describedby` |
| `Select` | `combobox` (listbox popup) | `aria-expanded`, `aria-activedescendant` |
| `Checkbox` | `checkbox` | `aria-checked` (`mixed` is supported) |
| `RadioGroup` | `radiogroup` with `radio` | Arrow keys move selection, Tab leaves the group |
| `Switch` | `switch` | `aria-checked` |
| `SignatureField` | `img` with a text alternative, and a `button` to type or upload | Text alternative is required, drawing is optional |

## 4. Pop-ups, popovers, and dialogs

### 4.1 Behavior

- **Dialog** (modal): traps focus, returns focus to the trigger on close, and closes on Escape. Background content gets `inert`.
- **Popover** (non-modal): opens from a trigger, does not trap focus, closes on Escape or an outside click, and keeps the trigger reachable.
- **Pop-up in PDF** (link preview, annotation note): anchored to the content, dismissible with Escape, and never blocks the document's tab order.
- **Stacking**: only one modal dialog is open at a time. Opening a second one queues it.

### 4.2 Accessibility contract

| Component | Role | Name | Focus behavior |
|-----------|------|------|----------------|
| `Dialog` | `dialog` (with `aria-modal="true"`) | `aria-labelledby` the title | Focus to the first focusable element or the title. Restored on close. |
| `AlertDialog` | `alertdialog` | Title | Focus to the least destructive action. |
| `Popover` | `dialog` (non-modal) | `aria-labelledby` | Focus stays on the trigger until the user moves into the popover. |
| `Tooltip` | `tooltip` | (described by) | Shown on focus and hover, dismissible with Escape (WCAG 1.4.13). |

WCAG: 1.4.13 Content on Hover or Focus, 2.4.3 Focus Order, 2.1.2 No Keyboard Trap, 3.2.1 On Focus.

## 5. Carousel, slide, and card

Mockup for the modes: [pdf-viewer-modes.svg](./mockups/pdf-viewer-modes.svg) (Presentation and Carousel panels).

### 5.1 Behavior

- **Carousel** rotates slides automatically only if it is started by the user, or if the user has not set reduced motion. It has a visible pause button (WCAG 2.2.2).
- **Slide** mode shows one item at a time. It keeps a page counter ("Slide 3 of 12").
- **Card** mode shows a stack. Swiping or the arrow keys move between cards, and each card keeps its own content and focus.
- **Gestures** always have a button alternative (WCAG 2.5.7).

### 5.2 Accessibility contract

| Element | Role | Name |
|---------|------|------|
| Carousel | `region` with `aria-roledescription="carousel"` | Label from the caller |
| Slide | `group` with `aria-roledescription="slide"` | "Slide N of M" |
| Pause and play | `button` | "Pause carousel" / "Play carousel" |
| Next and previous | `button` | "Next slide" / "Previous slide" |

## 6. Canvas component

The canvas API (see [12](./12-web-apis-extended.md) §3) is a low-level surface. The component wraps it with the rules below.

### 6.1 Behavior

- A canvas is decorative by default and has `role="img"` with a text alternative when it carries meaning.
- A canvas with interactive regions exposes each region as a focusable element in a shadow list, so keyboard users can reach the same actions (WCAG 2.1.1).
- Rendering is scheduled by the frame loop. The component does not redraw when nothing has changed.
- Context loss (`webglcontextlost`) shows a status message and recreates resources when the context is restored.

### 6.2 Accessibility contract

| Element | Role | Name | Notes |
|---------|------|------|-------|
| Canvas (meaningful) | `img` | Caller-provided alt | Changes to meaning are announced through a `status` region. |
| Canvas (interactive) | `application` only with a documented keyboard model | Caller-provided | Prefer a list of actions over `application`. |

## 7. 3D model viewer

Mockup: [model-viewer.svg](./mockups/model-viewer.svg). The design of the renderer is in [14](./14-model-3d-renderer.md).

### 7.1 Props and events

| Name | Kind | Description |
|------|------|-------------|
| `model` | prop | Loaded scene (glTF, OBJ, STL). |
| `camera` | prop/event | Orbit, pan, zoom state. |
| `selected` | prop/event | Selected node id. |
| `animation` | prop | Clip name and playback state. |
| `on_select` | event | Fired when a node is selected. |

### 7.2 Behavior

- **Outline**: the scene graph is shown as a tree next to the viewport (see the mockup). It is the accessible model of the scene, and it mirrors the selection.
- **Keyboard**: arrow keys move between nodes in the outline, and the viewport follows. R resets the camera. + and - zoom. Space pauses animation.
- **Orbit and pan** with a pointer or touch are optional. The same actions are always available as buttons or keys (WCAG 2.5.7).
- **Animation** starts paused under reduced motion. The pause control is always visible (WCAG 2.2.2).
- **Wireframe and snapshot** are buttons. A snapshot saves an image through the file API, and only after the user confirms.
- **Alt text**: the model has a required `alt` (a short description). The viewer announces the selected node and its name.

### 7.3 Accessibility contract

| Element | Role | Name |
|---------|------|------|
| Viewport | `img` | Model's `alt` text. Updated on selection. |
| Outline | `tree` with `treeitem` | "Scene outline" |
| Control bar | `toolbar` | "Model controls" |
| Status | `status` | (none) |

WCAG: 1.1.1 Non-text Content, 2.1.1 Keyboard, 2.2.2 Pause, Stop, Hide, 2.3.3 Animation from Interactions.

## 8. Test requirements

Each component above needs:

- **Unit tests** for state transitions and keyboard handlers (no browser).
- **Accessibility tests** with an automated checker (axe-core in CI, see [09](./09-extensibility-testing-docs.md)) and a manual screen reader script for each component.
- **Visual regression** for each mode, with reduced motion on and off.
- **Keyboard-only** end-to-end tests for every action in the keyboard map.

The test gates are in [15](./15-quality-security-accessibility.md) §8.

## 9. Open questions

Tracked in the single register, [20](./20-decisions-and-open-questions.md):

1. Presentation mode: Fullscreen API or stay in the viewer, with a user gesture and an Escape path (WCAG 2.1.2): OQ-CMP-01.
2. Canvas component: is `application` ever acceptable, or must every interactive canvas use the action list (§6.2): OQ-CMP-02.
3. Carousel auto-advance in 1.0 (default off): OQ-CMP-03.

## 10. Change log for this document

- 0.1.1 (2026-11-28): open questions linked to the register (20). Document dates corrected.
- 0.1.0 (2026-11-28): first draft with PDF viewer, flip book, form fields, pop-ups, carousel and slides, canvas, and 3D viewer.
