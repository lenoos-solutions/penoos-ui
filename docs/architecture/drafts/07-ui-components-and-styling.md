# 07 — UI Components and Styling

| Field        | Value      |
|--------------|------------|
| Version      | 0.3.9      |
| Status       | Draft      |
| Last updated | 2026-11-30 |

## 1. Component system overview

Penoos UI uses two complementary delivery models:

1. **Copy-in components (primary).** Like rust-ui for Dioxus, components are source files that the CLI copies into the user's project. The user owns the code, edits it freely, and is not blocked by a library upgrade.
2. **Crate components (secondary).** `penoos-ui-components` is a versioned crate for teams that prefer dependency management. It exposes the same components with the same props.

Both models use the same source of truth in the repository, so they cannot drift. The crate is generated from the copy-in source at release time.

rust-ui's [component catalogue](https://rust-ui.com/docs/components) (accordion, dialog, data table, combobox, toast, date picker, and others) is the reference scope for the P0/P1 component list below. The reference set is a **target list**, not a commitment to copy any specific implementation or design.

Each component has a catalog entry in [25-ui-components-catalog.md](./25-ui-components-catalog.md) with its name, title, description, behavior, variations, and an SVG mockup under [mockups/catalog/](./mockups/catalog/). The catalog table of contents links to every entry.

## 2. Component anatomy

Each component is a folder in the registry:

```text
registry/components/dialog/
├── component.toml        # name, version, description, deps on other components, tokens used, a11y notes
├── dialog.rs             # component code (view! and props)
├── dialog.css            # optional pure CSS fallback
├── dialog.tw.txt         # Tailwind class presets (when the Tailwind path is used)
├── demo.rs               # runnable example
├── tests.rs              # unit and DOM tests
└── README.md             # usage, props table, accessibility notes, examples
```

- `component.toml` declares the registry version. The CLI uses it for `penoos add dialog` and for upgrades.
- Props are typed structs. Optional props have defaults. Event props use `Callback<T>`.
- Slots are typed fields, for example `header: View`, `footer: Option<View>`.
- `penoos fmt` and `penoos lint` check the component's `view!` body. Rules and levels are in [08](./08-tooling-cli-devtools.md) §3.1.

## 3. Registry and CLI workflow

```text
penoos add button dialog          # copies the sources into src/components/ui/
penoos add --list                 # shows the catalogue with versions
penoos update dialog              # shows a diff; applies only if the user confirms
penoos remove dialog
```

Rules:

- The CLI never overwrites a modified file without a diff prompt. It stores a checksum per copied file in `penoos.toml` to detect local edits.
- Dependencies between components are resolved from `component.toml`. The CLI prints the full list before writing.
- Components declare which tokens and features they need. The CLI adds missing tokens and feature flags to the project.
- A registry index is a static JSON file. It can be self-hosted, so teams can publish private registries.

## 4. Catalogue and priorities

| Priority | Components                                                                                                                                                  |
|----------|-------------------------------------------------------------------------------------------------------------------------------------------------------------|
| P0       | Button, Input, Textarea, Label, Checkbox, Radio group, Switch, Select, Card, Badge, Alert, Dialog, Sheet (drawer side panel), Tabs, Tooltip, Popover, Toast, Skeleton, Spinner, Separator, Avatar, Progress, Form and Field (with validation integration), Table |
| P1       | Accordion, Collapsible, Dropdown menu, Context menu, Menubar, Navigation menu, Breadcrumb, Pagination, Command palette, Combobox, Multi select, Date picker, Slider, Stepper, Carousel, Scroll area, Data table with sorting and paging, Bottom navigation (mobile), Toolbar, Toggle group, Kbd, Chips, Empty state |
| P2       | Dropzone, Drag and drop, Chat bubble and message, Rich input prompt, Marquee, Shimmer, Image with blur placeholder, Phone input, OTP input, Figma export helper |

Each component must meet the quality bar in §8 before it leaves P-level "planned".

## 5. Component behavior and accessibility

- Follow WAI-ARIA Authoring Practices for keyboard and focus behavior (dialog focus trap, menu roving tabindex, combobox listbox).
- Each interactive component has keyboard tests and a screen reader role check through the accessibility tree in browser tests.
- Motion respects `prefers-reduced-motion`.
- Color contrast uses token pairs that meet WCAG 2.2 AA. The token build fails when a pair does not meet the ratio.
- Direction: all components support RTL through the `Direction` context (`DirectionProvider`), and logical CSS properties (`inline-start`, `padding-inline`) in styles.

## 6. Styling model

### 6.1 Design tokens (`penoos-ui-tokens`)

Tokens are the contract between design and code:

- Color (semantic: `background`, `foreground`, `primary`, `muted`, `destructive`, plus scale steps).
- Spacing, radius, typography, shadows, z-index, motion durations and easings, breakpoints.
- Themes: light, dark, and custom. A theme is a set of values. Switching themes changes CSS variables only, with no re-render.

Tokens are defined once in a TOML or JSON file and generated into:

- CSS custom properties (`tokens.css`) for web and PWA.
- A Rust module of constants for code that needs values (for native backends and charts).
- A Tailwind preset (`tailwind-preset.js`) when the Tailwind path is used.

### 6.2 Two styling paths

| Path         | How it works                                                                                             | When to use                                  |
|--------------|----------------------------------------------------------------------------------------------------------|----------------------------------------------|
| Pure CSS     | Components ship a `.css` file that uses tokens. The CLI bundles CSS with hashing. No Node dependency.    | Lowest dependency, native and offline builds |
| Tailwind     | Components use utility classes from `.tw.txt` presets. Tailwind CLI generates the CSS from class usage in Rust sources. | Teams already using Tailwind                 |

Both paths read the same tokens. A component's visual output must match between the two paths within a tested tolerance (screenshot comparison in CI for a shared set of components).

Native backends do not use CSS. They map tokens to native styles through the backend's style adapter.

### 6.3 Class handling in Rust

- Class names are typed where possible: `class!("btn", variant.class(), if disabled { "is-disabled" })`.
- A class-merge helper resolves conflicts (for example `p-2` and `p-4`) for Tailwind, following the last-wins rule, without a runtime dependency.
- Variants are enums, not strings: `ButtonVariant::{Default, Outline, Ghost, Destructive}`.

## 7. Theming and responsive styling

- Theme switch: a `ThemeProvider` with a signal. The choice is persisted through the storage layer.
- System preference: `prefers-color-scheme` is read through `penoos-ui-web-api::media`.
- Responsive props: `Stack` and `Grid` accept breakpoint maps, for example `cols = [1, 2 at md, 4 at lg]`. Rendered to classes or CSS container and media rules.
- Form factor adaptation: `Adaptive` component chooses a layout per form factor (mobile bottom sheet, desktop dialog). Same props, different presentation.

## 8. Component quality bar

A component is "done" when it has:

1. Typed props and documented defaults.
2. Both styling paths (pure CSS and Tailwind) or an explicit note saying one path is not supported.
3. Unit tests and at least one DOM or SSR snapshot test.
4. Keyboard and screen reader checks for interactive components.
5. A demo and a README with a props table and an accessibility section.
6. Dark mode and RTL checked in the visual test suite.
7. No `unsafe` code.
8. `penoos fmt --check` passes and `penoos lint` has no `deny` findings. Each `warn` finding is fixed or suppressed with a reason ([08](./08-tooling-cli-devtools.md) §3.1).

### 8.1 Implementation status (Phase 5)

`penoos-ui-components` (`crates/ui/penoos-ui-components`) has the complete P0 component code set: Button, Text field (Input, Label, help and error text), Textarea, Checkbox, Radio group, Switch, Select, Card, Badge, Alert, Dialog, Sheet, Tabs, Tooltip, Popover, Toast, Skeleton, Spinner, Progress, Separator, Avatar, Table, and Form/Field behavior. Against the quality bar:

1. Typed props: builders and enums for variants, with reactive props as signals. Done.
2. Styling paths: the pure CSS path is complete (`css/components.css`). The Tailwind path is **not supported yet**, and each registry entry's README will say so until the preset classes exist. No visual parity test is possible before that.
3. Tests: unit tests on the recording renderer, exact SSR snapshots, and five Chrome tests that read computed styles. Done.
4. Keyboard and screen reader: roles, names, descriptions, and live regions are tested by a small tree checker (`tests/a11y.rs`) over a page that uses every component, and the checker has its own negative tests. A real screen reader pass is a manual step.
5. Demo and README: the examples are in the tests. READMEs per registry entry are open.
6. Dark mode and RTL: the Chrome tests check the button colors in both themes, text contrast for every button variant in both themes (4.5:1), the focus ring, the 44 px control height, and the switch thumb direction under `dir="rtl"`. The stylesheet is also checked on the host for logical properties, token-only colors, reduced motion, and forced colors.
7. No `unsafe` code: the workspace forbids it.
8. `penoos fmt` and `penoos lint`: the CLI does not exist yet (Phase 6).

The ones that manage focus (Dialog, Sheet, Popover, Select, Tabs, Tooltip) now have a basic implementation, but focus trapping, scroll locking and a real focus return/escape layer remain first-class follow-up work.

The registry (`registry/`, crate `penoos-ui-registry`) implements §3: each component has a `component.toml`, and `registry/index.json` lists every file with a SHA-256 checksum. `cargo run -p penoos-ui-registry -- index` regenerates it and `-- check` verifies it. A test fails when the committed index is stale. Manifests are validated: names, versions, safe relative file paths, known tokens, known dependencies, and no cycles. In this stage a manifest points at the crate's source files, so there is one source of truth. The `penoos add` and `penoos update` commands that use the index come with the CLI (Phase 6).

## 9. Forms, validation, and help text

`Form`, `Field`, and `AutoForm` connect to `penoos-ui-validate` schemas ([04](./04-platform-and-web-apis.md) §3.8). Client and server produce the same error shape, so one renderer shows both.

### 9.1 Field model

Each `Field` has a label, an optional description, optional help text, a list of errors, and the `required` and `disabled` states.

- **Help text** is always visible under the description. It is linked to the control with `aria-describedby`. A help tooltip can be added, but the same text must also be in the page, so the information is not hover-only.
- **Help and labels** are translation keys ([22](./22-providers-i18n-and-access.md) §4).
- The control gets `aria-invalid="true"` when it has errors and `aria-required="true"` when it is required.

### 9.2 Nested error shape

Errors are addressed by path. The server returns a tree that mirrors the submitted data. Each node has an `errors` list, and child nodes sit under the same keys or indexes as the data.

```json
{
  "result": {
    "username": {
      "errors": [
        { "code": "br-112", "type": "required_rule", "field": "username", "message": "Username required" }
      ]
    },
    "products": [
      null, null, null,
      {
        "name": {
          "errors": [
            { "code": "br-115", "type": "pattern_rule", "field": "name", "message": "Product name pattern not true" }
          ]
        }
      }
    ]
  }
}
```

- **Shape in Rust.** `FieldErrors { errors: Vec<FieldError>, children: Children }`, where `Children` maps a `PathSegment::Key(String)` or `PathSegment::Index(usize)` to a child node. JSON uses objects for keys and arrays for indexes. Sparse arrays keep their indexes.
- **`FieldError`** has `code` (stable machine id, used as a translation key), `type` (rule kind, for example `required_rule` or `pattern_rule`), `field` (the leaf name), and `message` (the fallback text).
- **Lookup.** A `Field` reads its errors by full path, for example `products[3].name`. The path is built from the form's data path, not from display labels.
- **Lifecycle.** Server errors apply after a submit. They clear for a field when that field changes. Focus moves to the first invalid field in document order.
- **Same shape locally.** Local schema errors in `penoos-ui-validate` use this shape too, so `Field` and `AutoForm` need one code path.

### 9.3 Sync and async validation

- **Sync rules** (required, pattern, length, range) run on change or blur, as the form is configured.
- **Async rules** (for example, username taken) run through a `resource` ([05](./05-reactivity-router-state.md) §12, [21](./21-component-catalog.md) Input). They are debounced, the latest request wins, the field shows `aria-busy` while checking, and submit waits for pending async rules.
- **Server rules are authoritative.** The client only prevents avoidable round trips. Rules that can be shared are compiled from the same crate on both sides ([22](./22-providers-i18n-and-access.md) §8, OQ-ACL-02 applies the same idea).

### 9.4 AutoForm

`AutoForm` builds a form from a typed schema (a Rust struct with derive, or a `Schema` value).

| Schema type                 | Control                                           |
|-----------------------------|---------------------------------------------------|
| `String`                    | `Input` (`Textarea` for long text)                |
| `bool`                      | `Checkbox`, or `Switch` when set as a setting     |
| Enum with 4 or fewer values | `RadioButtonGroup`                                |
| Enum with more values       | `Select` (or `Combobox` when searchable)          |
| Number                      | `Input` with `inputmode` and a number format      |
| Date                        | `DatePicker` ([22](./22-providers-i18n-and-access.md) §4.4)  |
| Nested struct               | Section (`fieldset` with a legend)                |
| `Vec<T>`                    | Repeatable group, reorderable with §11            |

Each generated field can be replaced by a slot with the same path, so a custom control keeps the error and help wiring.

### 9.5 Help and description text

- `description` explains what to enter. `help` explains the rule or format (for example, "Use 8 to 20 letters or digits").
- Both are linked with `aria-describedby`, in the order description, help, error.

## 10. Icons and assets

### 10.1 Icon kinds

Penoos supports SVG icons (default) and icon fonts. A project picks the kind in its configuration, and both can be used in one project.

- **SVG** is the default. Icons are vector paths on a 24-unit grid, with stroke width and size from tokens. They can be colored with `currentColor`.
- **Icon font** is supported for teams that already use one. The font is bundled as an asset (woff2) and declared with `font-display: swap`. Each glyph is referenced by its codepoint inside an element with `aria-hidden="true"`, and the label is placed in text.

### 10.2 Source modes

The build can take SVG icons from three sources:

| Mode                     | How it works                                                                                                            | When to use                                      |
|--------------------------|-------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------|
| Inline (default)         | Path data is compiled into the bundle as typed icon components. There is no runtime fetch.                              | Single binary, offline and native builds         |
| External directory       | The build reads `*.svg` from a configured path (for example `assets/icons`) and inlines them, or emits one hashed sprite for external serving. | Designers deliver icon files to a folder         |
| Generated in place       | The CLI writes one `.rs` file per icon into the project (copy-in model, §3), so the user can edit it.                   | Teams that want to own and change each icon      |

Rules:

- An external file that is not valid SVG fails the build with the file path.
- Icon names are unique per set. Duplicates fail the build.
- Icon sets are optional packages. The default bundle has no icon set. The reference set is Lucide (ISC license), which rust/ui also uses.

### 10.3 Accessibility and direction

- Decorative icons get `aria-hidden="true"` and `focusable="false"`.
- Meaningful icons need a text label or an accessible name. An icon-only button needs an `aria-label` through its name, and the button still has a visible focus ring.
- Icons that imply direction (arrows, chevrons, back and forward) mirror under RTL when marked `mirror`. Brand logos and clocks do not mirror.

## 11. Drag and drop, reordering, and file drop

### 11.1 Reordering

- Pointer, touch, and keyboard all work. Keyboard: Space picks up, arrows move, Space drops, Escape cancels. Each step is announced.
- The list is keyed by stable ids. `onReorder` returns the new order, and the app decides how to save it.
- Saving uses an optimistic update. On a failed save the list rolls back and the server error is shown on the item (same error shape as §9.2).
- Under RTL, horizontal movement is mirrored. Auto-scroll runs near the edges of a scroll container.
- Reduced motion turns off the drop animation.
- Order is stored as a fractional index, so one move rewrites one item instead of renumbering the list. This is the decision for OQ-DND-01 (Accepted).

### 11.2 File drop

- `Dropzone` takes files from drag and drop or a file picker. The keyboard opens the picker.
- Each file is checked for type, size, and count. Rejected files are listed with a reason. The per-file errors use the same shape as §9.2 (for example `files[2].errors`).
- Upload progress comes from a `resource`. A failed upload stays in the list with a retry action.
- On mobile, drag is not available. The picker is the path, and reordering uses the drag handle with long press.

## 12. RTL, Intl, calendars, and Temporal

### 12.1 RTL

- `DirectionProvider` ([22](./22-providers-i18n-and-access.md) §5) sets `dir` on a subtree. The default follows the locale.
- Components use logical properties (`inline-start`, `padding-inline`). rust/ui does this with a copy-in transform that maps physical Tailwind classes (`ml-` to `ms-`, `left-` to `start-`, `text-left` to `text-start`). Penoos does the same in the copy-in CLI when RTL is enabled, and the crate components use logical properties from the start.
- Not mirrored: code, numbers, phone numbers, media controls, and charts.

### 12.2 Intl provider

- One provider formats numbers, currency, dates, relative time, lists, and plural rules. It uses the web `Intl` API on the web. Native and SSR use ICU4X behind the opt-in feature `i18n-icu` ([22](./22-providers-i18n-and-access.md) §8, OQ-I18N-01).
- `DatePicker`, `Table`, `Input Phone`, and `Bubble` take their formatting from this provider.

### 12.3 Calendars

- The default calendar is Gregorian. The week start and numerals come from the locale.
- Other calendars are selected through the Intl `calendar` option where the browser supports it (for example `persian`, `islamic`, `hebrew`, `buddhist`, `japanese`). The Jalali calendar ships as a bundled plug-in in 1.0 (OQ-I18N-02, Accepted).
- The calendar grid keeps the same keyboard model in every calendar.

### 12.4 Temporal

- Date and time arithmetic (add a month, compare with a time zone) uses `PlainDate`, `PlainDateTime`, and `ZonedDateTime` values in the component API, not `Date`.
- The Rust side uses `jiff` (OQ-TIME-01, accepted) behind the opt-in feature `time-jiff` of `penoos-ui-i18n`. Penoos-owned wrapper types hide the crate. Without the feature, only ISO 8601 parsing and formatting are available.
- The web build formats with `Intl` and does date arithmetic in Rust. No JS Temporal polyfill is bundled. Temporal-style names are the API model, not a runtime dependency.
- Components accept and return the same types, so a value does not change meaning when it crosses the wire. Dates on the wire are ISO 8601 strings.

## 13. Accessibility, pixel accuracy, and responsive behavior

These rules are critical for every component. They are checked in CI.

- **Accessibility.** Keyboard operation, roles and states from WAI-ARIA, visible focus, WCAG 2.2 AA contrast. Automated checks run on every component demo, and manual checks run for each P0 component ([15](./15-quality-security-accessibility.md)).
- **Pixel accuracy.** Visual snapshots at each breakpoint, in light and dark themes, in LTR and RTL. Snapshot diffs above the tolerance fail the build.
- **Responsive and mobile.** Mobile-first. Touch targets are at least 44×44 CSS px. Safe-area insets are honored. Hover-only behavior has a touch path. Tables and wide content scroll inside a focusable region.
- **Motion.** Reduced motion turns off decorative animation.

## 14. Open items

Register IDs: OQ-UI-01 and OQ-UI-02 in [20](./20-decisions-and-open-questions.md). New items: OQ-FORM-01, OQ-ICON-01, OQ-DND-01, OQ-RTL-01, and OQ-TIME-01 in [20](./20-decisions-and-open-questions.md).

## 15. Change log for this document

| Version | Date       | Change |
|---------|------------|--------|
| 0.3.9   | 2026-11-30 | Component behavior pass: every public component has a props struct or documented signature, keyboard and focus behavior following the WAI-ARIA Authoring Practices, `prevent_default` on widget-owned keys, and a page in `crates/ui/penoos-ui-components/docs/components/`. `display.rs` split into one file per component. Engineering principles added to AGENTS.md §3.0. |
| 0.3.8   | 2026-11-30 | Public component source split verified: no `extended.rs` or `catalog2.rs`; one public module and file per component name. |
| 0.3.7   | 2026-11-30 | P1/P2 catalogue breadth pass: 54 registry entries. Component implementations are one public component module per file; private implementation sources are not part of the public layout. |
| 0.3.6   | 2026-11-29 | P0 component completion pass: Textarea, Radio, Select, Avatar, Dialog, Sheet, Tabs, Tooltip, Popover, Toast and Table. |
| 0.3.5   | 2026-11-29 | Implementation status (§8.1) for the first P0 components and the registry. |
| 0.3.4   | 2026-11-29 | OQ-TIME-01 decided (register 20 v0.11.0): `jiff` behind opt-in feature `time-jiff`, Penoos-owned wrappers, no bundled JS Temporal polyfill. |
| 0.3.3   | 2026-11-29 | OQ-I18N-02 and OQ-DND-01 accepted (register 20 v0.10.0). The Jalali bundle and the fractional-index order are now decisions. |
| 0.3.2   | 2026-11-29 | Jalali calendar leaning (OQ-I18N-02) and fractional-index reordering leaning (OQ-DND-01) recorded, both Leaning, not Accepted. Removed a duplicated register sentence in §14. |
| 0.3.1   | 2026-11-28 | Previous revision. |
