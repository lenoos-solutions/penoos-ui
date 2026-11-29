# 19 — Theming and Configuration

| Field        | Value      |
|--------------|------------|
| Version      | 0.2.2      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

This document designs the theme system and the configuration model of Penoos UI. It covers dark, light, and system themes, a token model with override layers, runtime switching, high-contrast and reduced-motion preferences, and how a theme reaches the web (CSS custom properties and Tailwind), native paint, and shader uniforms. The styling decision (D4) is in [11](./11-recommendations-and-decisions.md). Rendering that consumes themes is in [18](./18-rendering-and-displays.md). Decisions and open questions are in [20](./20-decisions-and-open-questions.md).

## 1. Goals

| Goal | Measure | Priority |
|------|---------|----------|
| Dark, light, and system themes | Switch with no reload; follows `prefers-color-scheme` when set to system | P0 |
| One token source for all targets | Web CSS, Tailwind, native paint, and shaders read the same tokens | P0 |
| Themable and configurable components | Every component reads tokens; no hard-coded colors in components | P0 |
| Accessible by default | Contrast checks for every built-in theme (WCAG 2.2 1.4.3 and 1.4.11, see [15](./15-quality-security-accessibility.md) §2); reduced-motion and high-contrast support | P0 |
| Safe customization | Users can override tokens; they cannot inject script or remote CSS unless allowed | P0 |
| Low cost | Theme switch touches only changed custom properties; no component re-render for unchanged tokens | P1 |

## 2. Theme modes

| Mode | Source | Behavior |
|------|--------|----------|
| `light` | Built-in or custom theme | Fixed |
| `dark` | Built-in or custom theme | Fixed |
| `system` | `prefers-color-scheme` on the web; OS appearance on native | Follows the OS and updates when it changes |
| `high-contrast` | `prefers-contrast: more` on the web; OS high-contrast setting on native | Overlays the active light or dark theme with higher-contrast tokens |

Rules:

- The user's choice is stored in the app's preferences storage (see [12](./12-web-apis-extended.md) §10). The default is `system`.
- A server-rendered page reads the stored choice from a cookie (see [12](./12-web-apis-extended.md) §4) so that SSR output has the right theme on first paint and no flash.
- `prefers-reduced-motion` turns off non-essential motion tokens (durations become 0 or a short fade). Page-flip and carousel motion follow this rule (see [13](./13-pdf-subsystem.md) §5).

## 3. Token model

Tokens are named values. The model has four layers, applied in order. A later layer overrides an earlier one.

| Layer | Owner | Example |
|-------|-------|---------|
| 1. Primitives | Framework | `blue-600 = #2563eb`, `space-4 = 1rem` |
| 2. Semantic tokens | Framework | `color.text.primary = {blue-900 in light, gray-50 in dark}` |
| 3. Theme | Framework or user | A named set of semantic values for `light`, `dark`, `high-contrast` |
| 4. Overrides | App | `penoos.toml` `[theme.overrides]` or a `ThemeProvider` prop |

Token groups:

| Group | Examples | Used by |
|-------|----------|---------|
| Color | `color.surface`, `color.text.primary`, `color.accent`, `color.focus-ring`, `color.danger` | All components |
| Typography | `font.family.sans`, `font.size.body`, `font.line-height.body` | All text |
| Space and size | `space.2`, `size.control.height` | Layout |
| Radius and border | `radius.control`, `border.width.focus` | Controls |
| Elevation | `shadow.popover`, `shadow.page` | Pop-ups, PDF page |
| Motion | `motion.duration.fast`, `motion.easing.standard` | Animations (reduced-motion aware) |
| Z and layering | `z.popover`, `z.modal` | Overlays |
| Shader | `shader.background`, `shader.accent` (exported as uniforms) | GPU surfaces |

Rules:

- Components use only semantic tokens. A component must not reference a primitive. This lets a theme change without touching components.
- Token names are kebab-case or dot-separated in configuration and become CSS custom properties with a `--penoos-` prefix (for example `--penoos-color-text-primary`).
- Tailwind (D4 in [11](./11-recommendations-and-decisions.md)) reads the same tokens. The Tailwind preset maps each semantic token to a utility name, so a class such as `bg-surface` resolves to `var(--penoos-color-surface)`.
- Native paint resolves tokens to values at theme-apply time and stores them in a table indexed by token id, not by string, for speed.

## 4. Theme definition

A theme is a Rust value and a TOML file with the same shape. The compile-time form is checked by the macro (see [08](./08-tooling-cli-devtools.md) §3). The TOML form is read by the CLI and the runtime.

```toml
[theme]
name = "brand"
extends = "penoos-default"   # built-in base

[theme.light.color]
accent = "#0b6e4f"
surface = "#ffffff"

[theme.dark.color]
accent = "#5ed3a8"
surface = "#0f1412"

[theme.high-contrast.color]
focus-ring = "#ffff00"
```

Rules:

- A theme must define `light` and `dark`. `high-contrast` is optional; when absent, the built-in high-contrast variant is used.
- Every color pair used for text on a surface must pass the contrast check at build time (4.5:1 for normal text, 3:1 for large text and UI components). A theme that fails the check fails `penoos build` unless the app sets `theme.allow-contrast-warnings = true`, which the runtime reports in the devtools.
- A theme is validated against the token schema. Unknown tokens are errors, so typos are caught at build time.

### 4.1 Implementation status (Phase 5 step 1)

`penoos-ui-tokens` (`crates/ui/penoos-ui-tokens`, no dependencies) implements the token pipeline:

- A reader for the TOML subset a theme needs (tables, dotted and quoted keys, scalars, one-line arrays). Every error has a line number, and unsupported syntax is an error.
- `Theme::builtin()` is `penoos-default` with 24 mode-dependent and 22 mode-independent tokens. `Theme::from_toml` extends it. Unknown bases, tables, and tokens are errors, color tokens must be opaque hex, and every value is checked for CSS safety (no `;`, braces, comments, `url(`, `expression(`, `@`, or `!important`).
- Layers: `base`, `light`, `dark`, and a high-contrast overlay per base mode. `[theme.high-contrast.color]` applies to both, and `[theme.high-contrast.light.*]` and `[theme.high-contrast.dark.*]` target one. This differs a little from the single overlay in the example above, because one overlay cannot give a focus ring that has 3:1 contrast on both a white and a black surface.
- `check_contrast` checks nine pairs (text, secondary text, text on accent, danger, success, warning, focus ring, border) in light, dark, and both overlays, and lists every failing pair with its context and ratio. A theme that fails is an error in the CLI unless `allow-contrast-warnings` is set (OQ-THM-02).
- Output from one resolved set: `to_css` (`:root` and `[data-theme]`, `prefers-color-scheme`, `prefers-contrast`, `prefers-reduced-motion`, `forced-colors`), `to_rust_constants` (one constant per custom property name), and `to_tailwind_preset` (utility names mapped to the same variables). A test checks that every variable in the Tailwind preset is defined in the CSS.

Not yet: the `penoos.toml` runtime section, environment overrides, the `Theme` as a compile-time Rust value, and persistence of the user's choice (it needs the storage layer in the provider).

## 5. Runtime switching

- `ThemeProvider` holds the active mode and the active theme as signals (see [05](./05-reactivity-router-state.md)). Switching the mode updates only the signal. Components that read a token subscribe to that token, so unrelated components do not re-render. The handle that components read (`use_theme`) is defined in [22](./22-providers-i18n-and-access.md) §3.
- On the web the theme writes custom properties on the root element in one batch. Native applies the table in one batch between frames (see [18](./18-rendering-and-displays.md) §5).
- Transitions between themes use a short fade on the root opacity or color properties, and are skipped under reduced motion.
- A theme change is an event that can be observed (for example to update a chart color). It is not a navigation event and does not reset the route.

## 6. Configuration model

| Scope | Where | Examples | Changed at |
|-------|-------|----------|------------|
| Build | `penoos.toml` `[build]` | Targets, features, host kind (see [18](./18-rendering-and-displays.md) §3) | Build time |
| Runtime defaults | `penoos.toml` `[runtime]` | Default theme, render backend order, frame rate cap, PWA settings | Build time, overridable at start |
| User preferences | Storage (see [12](./12-web-apis-extended.md) §10) | Theme mode, text size, reduced motion override | Run time |
| Component props | Code | Variant, size, color role | Render time |

Rules:

- Configuration is typed. The schema is generated from Rust types, so the CLI can validate `penoos.toml` and print the path of a bad key.
- Environment variables override `[runtime]` values with the `PENOOS_` prefix, for CI and deployment.
- User preferences never change build configuration. They are stored per origin or per app.
- The config file never holds secrets. Secret values are read by server functions (see [05](./05-reactivity-router-state.md)) from the environment and are not exposed to the client bundle.

## 7. Customization safety

- Custom CSS is accepted only as token values. Free-form CSS, remote stylesheets, and `url()` values in themes are rejected by the validator. This keeps theme loading free of script injection and data exfiltration paths (see [15](./15-quality-security-accessibility.md) §3).
- Custom fonts are loaded from the app's own assets, and the font list is checked against an allow list by default.
- Shader uniforms from themes are numbers and colors only. Theme data cannot carry shader source.

## 8. Accessibility and preferences

| Preference | Source | Effect |
|------------|--------|--------|
| Color scheme | `prefers-color-scheme`, OS | Selects light or dark under `system` |
| Contrast | `prefers-contrast`, OS | Selects `high-contrast` overlay |
| Reduced motion | `prefers-reduced-motion`, OS | Motion tokens set to 0 or fade |
| Text size | User setting; browser zoom | Typography tokens scale; layouts must reflow at 400% zoom (WCAG 1.4.10) |
| Forced colors | `forced-colors` media query | Components use system colors; focus indicators stay visible |

Testing:

- Every built-in theme has a contrast test in CI.
- Each preference has a browser test that switches the media query and checks the computed token values.

## 9. Phasing

| Stage | Scope | Roadmap phase |
|-------|-------|---------------|
| A | Token model, light and dark built-in themes, CSS custom properties, system mode | 3–4 (with components) |
| B | Tailwind preset, high-contrast and reduced-motion, contrast build check | 5–7 |
| C | Native paint theme table, shader uniforms from tokens | 8–9 |
| D | Custom theme packages, theme devtools panel | 10 |

## 10. Open questions

Each question is tracked in [20](./20-decisions-and-open-questions.md):

- OQ-THM-01: Whether custom theme packages are allowed to ship their own font files in 1.0 or only reference system and app fonts.
- OQ-THM-02: Whether the contrast check is a hard build failure by default or a warning in 1.0. Decision: hard failure, with text at 4.5:1 (WCAG 1.4.3) and non-text at 3:1 (WCAG 1.4.11). An override needs a reason and is logged.
- OQ-THM-03: Whether the theme table on native is generated per window or shared across windows.

## 11. Change log for this document

- 0.2.2 (2026-11-29): implementation status (§4.1).
- 0.2.1 (2026-11-29): OQ-THM-02 accepted: hard failure at 4.5:1 for text and 3:1 for non-text, with a logged override (register 20 v0.10.0).
- 0.2.0 (2026-11-29): OQ-THM-02 leaning recorded in §10 (hard failure at 4.5:1 and 3:1, logged override). Leaning, not Accepted.
- 0.1.1 (2026-11-28): runtime switching points to the `use_theme` handle in [22](./22-providers-i18n-and-access.md) §3.
- 0.1.0 (2026-11-28): first draft covering theme modes, token layers, theme definition, runtime switching, configuration scopes, customization safety, and accessibility preferences.
