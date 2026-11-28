# 07 — UI Components and Styling

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. Component system overview

Penoos UI uses two complementary delivery models:

1. **Copy-in components (primary).** Like rust-ui for Dioxus, components are source files that the CLI copies into the user's project. The user owns the code, edits it freely, and is not blocked by a library upgrade.
2. **Crate components (secondary).** `penoos-ui-components` is a versioned crate for teams that prefer dependency management. It exposes the same components with the same props.

Both models use the same source of truth in the repository, so they cannot drift. The crate is generated from the copy-in source at release time.

rust-ui's [component catalogue](https://rust-ui.com/docs/components) (accordion, dialog, data table, combobox, toast, date picker, and others) is the reference scope for the P0/P1 component list below. The reference set is a **target list**, not a commitment to copy any specific implementation or design.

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
- System preference: `prefers-color-scheme` is read through `penoos-web-api::media`.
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

## 9. Forms and validation integration

- `Form` and `Field` components connect to `penoos-validate` schemas (see [04-platform-and-web-apis.md](./04-platform-and-web-apis.md) §3.8).
- Field errors appear next to the field, are announced through `aria-describedby`, and move focus to the first invalid field on submit.
- Server-side validation errors map to the same field names, so the UI shows them without custom code.

## 10. Icons and assets

- Icons come from a registry of SVG sets with a permissive license. The icon component inlines SVG at build time to avoid a runtime fetch.
- Each icon set is a separate, optional package to keep the default bundle small.

## 11. Open items

Register IDs: OQ-UI-01 and OQ-UI-02 in [20](./20-decisions-and-open-questions.md).

- Whether the Tailwind path should be the default for the component kit (decide with D4 in [11-recommendations-and-decisions.md](./11-recommendations-and-decisions.md)).
- Native component mapping: which components are required on native at 1.0 (for example data table is web-only at first).
