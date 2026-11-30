# Rich Editor and Onscreen Keyboard

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.1      |
| Status       | Draft      |
| Last updated | 2026-11-29 |

This document designs two input components: a WYSIWYG rich text editor (the Rich Editor), and a multi-language onscreen keyboard. The Rich Editor follows the role of Quasar's `QEditor`, adapted to the pluggable model described here. Both are listed in [25](./25-ui-components-catalog.md) (Rich Editor, Onscreen Keyboard).

> **Source check.** The Quasar editor is checked against `QEditor` in the `quasar` npm package, version 2.36.0 (`src/components/editor/QEditor.js`). It has the toolbar groups, the `definitions` (custom commands), `fonts`, `paragraphTag`, `readonly`, and `disable` props. The feature list below is the 1.0 scope. Compare it with the pinned `QEditor` before implementation (OQ-EDT-01).

## 1. Goals and non-goals

**Goals**

- A WYSIWYG editor with a document model that is not tied to `contenteditable` internals, so it can be tested, serialized, and secured.
- Pluggable: toolbar items, formats, and extensions are added without forking the editor.
- Safe by default: pasted and loaded HTML is sanitized (OWASP A03, injection).
- Accessible: a toolbar with the WAI-ARIA toolbar pattern, keyboard operable, and screen reader friendly text (WCAG 2.2).
- An onscreen keyboard that supports several languages, with IME for languages that need composition.

**Non-goals (1.0)**

- Real-time multi-user editing (CRDT). The model leaves room for it, but it is not in 1.0 (OQ-EDT-05).
- Editing binary embeds (video editing, drawing). Embeds are links and images in 1.0.

## 2. Rich Editor

### 2.1 Document model

The editor stores a tree of blocks and inline marks, not HTML. HTML is an import and export format.

- **Blocks:** paragraph, heading (levels 1 to 6), list (ordered, unordered, checklist), quote, code block, table, image, horizontal rule.
- **Inline marks:** bold, italic, underline, strike, code, link, color, highlight, sub- and superscript, font size.
- **Node identity:** each block has a stable ID, so undo, comments, and collaboration hooks can refer to it.
- **Serialization:** a versioned JSON form (`schema: 1`). Markdown and HTML are exporters. Each exporter is tested against a fixed corpus.

The model is held in Rust. The DOM view is rendered from it, and DOM edits are read back as model commands. Browser selection is mapped to model positions through the Selection API ([26](./26-web-platform-api-catalog.md) §2.1).

### 2.2 Plugin model

A plugin registers any of these, and nothing else:

| Extension point | Example |
|-----------------|---------|
| Format | A new inline mark (for example, a custom highlight color) |
| Block | A new block type with its own node view |
| Toolbar item | A button or select that issues a command |
| Shortcut | A key binding for a command ([26](./26-web-platform-api-catalog.md) §3.8) |
| Import and export rule | A converter for a custom format |
| Paste rule | How pasted content maps to blocks |

Plugins issue **commands** through the command history ([26](./26-web-platform-api-catalog.md) §3.9). Every command has an undo, so plugins get undo for free. Plugins cannot write raw DOM; they go through the model.

Plugins are declared in the app's configuration. They follow the same extension rules as the rest of the framework (module instances and registry slots in [23](./23-modules-and-micro-frontends.md)).

### 2.3 Toolbar

- The toolbar follows the WAI-ARIA toolbar pattern: one tab stop, arrow keys between items, `Home` and `End` to the ends.
- Each item has a name and a state (`aria-pressed` for toggles, `aria-expanded` for menus).
- Overflow items move into a menu on narrow screens (responsive, see [25](./25-ui-components-catalog.md) Responsive).
- Icon-only items have visible tooltips and accessible names.

### 2.4 Paste, import, and sanitization

This is the main security control in the editor.

1. Pasted or loaded HTML is parsed into a DOM tree in an inert document (no scripts, no network requests, no event handlers).
2. The parser keeps only the tags and attributes in the schema. Other content is dropped, and text is kept.
3. URLs are checked against an allow list of schemes (`https`, `http`, `mailto`, relative). `javascript:` and `data:` on links are dropped. Image `data:` URLs are checked for type and size.
4. Styles are reduced to the mark model. Inline style is not copied.
5. The result is validated against the model schema before it enters the document.

The sanitizer is one module with a test corpus of known bypasses (OWASP XSS cheat sheet cases, mutation XSS cases, and nested or malformed markup). Output escaping on the server follows [15](./15-quality-security-accessibility.md) §3 and R4 in [20](./20-decisions-and-open-questions.md).

### 2.5 Accessibility

- The editable area has `role="textbox"`, `aria-multiline="true"`, and an accessible name.
- Formatting changes are announced through a live region only when the user asked for them.
- Headings use real heading levels in the output, so the document outline matches what the user sees.
- Link text is editable and never replaced with the URL silently.
- Color marks do not carry meaning alone (WCAG 1.4.1).
- High-contrast themes are honoured ([19](./19-theming-and-configuration.md)).

### 2.6 Performance and energy

- Rendering is incremental: only changed blocks re-render. The block list uses virtual rendering for long documents ([25](./25-ui-components-catalog.md) Virtual Scroll).
- Large pastes are processed in chunks, off the main thread where possible ([18](./18-rendering-and-displays.md) §6).
- Autosave is debounced ([27](./27-ui-directives-and-composables.md) §4.1).

### 2.7 Testing

- Model tests: commands, undo and redo, merge rules, and schema validation.
- Sanitizer corpus tests (see §2.4), run in CI on every change.
- Export round-trip tests for JSON, Markdown, and HTML on a fixed corpus.
- Selection tests against the Selection API in a browser test runner.
- Accessibility checks: toolbar keyboard pattern, roles, and names ([15](./15-quality-security-accessibility.md) §2.3).

## 3. Onscreen keyboard

### 3.1 Purpose and modes

The onscreen keyboard is a component. It is used on touch screens, kiosks, and TV or large-screen apps, where the system keyboard is not available or not wanted. It can also replace the system keyboard when a field needs a specific layout.

Modes:

- **Attached.** Opens for a focused input and writes into it through the input's value, not by simulated key events.
- **Standalone.** Used as an input of its own, with a callback for each key.
- **Floating or docked.** Placement is chosen by the app and by the screen size.

Two implementation paths are supported. The system keyboard is the default, and the drawn keyboard is for kiosk and TV (OQ-KBD-01, accepted):

| Path | When | Trade-off |
|------|------|-----------|
| Penoos-drawn keyboard | Kiosk, TV, consistent layouts across platforms | Full control; the layouts are our maintenance |
| System keyboard | Phones and tablets | Best IME and autocorrect; no layout control |

### 3.2 Layouts and languages

- A layout is data: rows of keys, a shift and a symbol state, and optional dead keys and combining marks.
- Layouts are loaded per language as separate packages, so an app ships only the languages it needs.
- Right-to-left layouts mirror the key order. Numbers and code stay left-to-right ([22](./22-providers-i18n-and-access.md) §5).
- Language switch is a key with a name, not only an icon.
- Layout data is validated in tests: every key appears once per state, and no two keys share a code point by mistake.

### 3.3 IME and composition

Some languages need input method composition (for example, Japanese, Chinese, Korean, and some Indic scripts). The keyboard has three rules:

- Composition is handled through `compositionstart`, `compositionupdate`, and `compositionend`, not through per-key insertion.
- The keyboard shows the candidate list when an IME is attached to the field. For a Penoos-drawn keyboard, IME is a plugin that receives keys and returns candidates.
- Composition text is not announced key by key to screen readers. It is announced when committed.

### 3.4 Accessibility

- Every key has a name (for example, "Shift" or "Backspace"), not only a glyph.
- Keys are reachable by keyboard, so the keyboard can be used without touch.
- Key repeat for Backspace and arrows is configurable ([27](./27-ui-directives-and-composables.md) `touch-repeat`).
- Key press feedback uses reduced motion when the setting is on.
- Targets are at least 44 by 44 CSS px on touch devices ([25](./25-ui-components-catalog.md) cross-cutting rules).

### 3.5 Security and privacy

- The keyboard does not log key input. Analytics and crash reports never include keystrokes.
- A password field can disable suggestions and layout memory.
- Keyboard layout data is local; no keystrokes leave the device.

### 3.6 Testing

- Layout data validation tests (see §3.2).
- Composition tests with scripted IME sequences.
- Target-size and keyboard-operability checks.
- Privacy test: no network call during key input.

## 4. Open questions

All eight questions were accepted on 2026-11-29 (register [20](./20-decisions-and-open-questions.md), v0.8.0). The Default column is the decision.

| ID | Question | Default or leaning | Decide by |
|----|----------|--------------------|-----------|
| OQ-EDT-01 | Which `QEditor` features are in 1.0 (for example, fonts, tables, images, source view)? | Blocks, marks, lists, links, images, and code block in 1.0; tables and source view post-1.0 | Phase 5 |
| OQ-EDT-02 | Does the document model use a Rust crate, or a Penoos-owned tree? | Penoos-owned tree; no runtime dependency (D3) | Phase 5 |
| OQ-EDT-03 | Does the sanitizer use a maintained crate or only Penoos code? | Evaluate one crate against the corpus; ship only if it passes all cases | Phase 10 |
| OQ-EDT-04 | Which export formats are first-class? | JSON and HTML in 1.0; Markdown import and export in 1.x | Phase 5 |
| OQ-EDT-05 | Is real-time collaboration in the roadmap for 1.x? | Not in 1.x; the schema keeps block IDs for later | Post-1.0 |
| OQ-KBD-01 | Drawn keyboard, system keyboard, or both by default? | System keyboard by default; drawn keyboard for kiosk and TV | Phase 16 |
| OQ-KBD-02 | Which language packs ship in the first release? | English, Persian, Arabic, and one CJK pack as the reference set | Phase 16 |
| OQ-KBD-03 | Is IME a plugin contract in 1.0 or after 1.0? | After 1.0; 1.0 supports the system IME only | Phase 16 |

## 5. Change log for this document

- 0.2.1 (2026-11-29): Source note updated. `QEditor` props were checked against the `quasar` npm package, version 2.36.0. Register 20 is v0.8.1.
- 0.2.0 (2026-11-29): OQ-EDT-01 to OQ-EDT-05 and OQ-KBD-01 to OQ-KBD-03 accepted. The system keyboard is the default, and the drawn keyboard is for kiosk and TV (OQ-KBD-01). Register 20 is v0.8.0.
- 0.1.0 (2026-11-29): first design for the Rich Editor (model, plugins, toolbar, sanitization, accessibility, performance, tests) and the onscreen keyboard (modes, layouts, IME, accessibility, privacy). Added OQ-EDT-01 to OQ-EDT-05 and OQ-KBD-01 to OQ-KBD-03.
