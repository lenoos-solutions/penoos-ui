# Penoos UI — Architecture Drafts

| Field        | Value                     |
|--------------|---------------------------|
| Status       | Draft (not yet accepted)  |
| Version      | 0.88.0     |
| Last updated | 2026-12-02                |
| Owner        | Architecture working group |

These documents describe a proposed high-level architecture for **Penoos UI**, a Rust-first UI framework
for web (CSR, SSR, SSG, PWA), and native targets (Android, iOS, GTK, desktop), with a copy-in component
system, a CLI with hot reload, and a pluggable, extensible core.

They are drafts. Nothing here is binding until a decision is recorded and the status changes to **Accepted**.

## Documents

| #  | Document                                                             | Purpose                                                     |
|----|----------------------------------------------------------------------|-------------------------------------------------------------|
| 01 | [Vision and scope](./01-vision-and-scope.md)                         | Goals, non-goals, requirements, personas, quality attributes |
| 02 | [Architecture overview](./02-architecture-overview.md)               | Layers, core model, dependency rules, extension points       |
| 03 | [Workspace and scaffold](./03-workspace-and-scaffold.md)             | Repository layout, crate map, feature flags, project template |
| 04 | [Platform and web APIs](./04-platform-and-web-apis.md)               | Low-level DOM, fetch, WebSocket, WebRTC, storage, JSON, validation |
| 05 | [Reactivity, router and state](./05-reactivity-router-state.md)      | Signals, watchers, props and binding, slots, directives, hooks, stores, router concepts, durable state |
| 06 | [Rendering modes and targets](./06-rendering-modes-and-targets.md)   | CSR, SSR, SSG, hydration, PWA, native backends, responsive   |
| 07 | [UI components and styling](./07-ui-components-and-styling.md)       | Component system, copy-in registry, Tailwind and pure CSS    |
| 08 | [Tooling, CLI and hot reload](./08-tooling-cli-devtools.md)          | CLI, dev server, hot reload, macros, devtools                |
| 09 | [Extensibility, testing and docs](./09-extensibility-testing-docs.md) | Plugin model, test strategy, documentation standards        |
| 10 | [Roadmap](./10-roadmap.md)                                           | Phases 0 to 15, milestones, steps, exit criteria             |
| 11 | [Recommendations and open decisions](./11-recommendations-and-decisions.md) | Best practices (R1 to R15) and four decisions to settle later |
| 12 | [Extended platform APIs](./12-web-apis-extended.md)                  | Canvas, cookie, SVG, location, navigation, speech, local AI, storage |
| 13 | [PDF subsystem](./13-pdf-subsystem.md)                               | PDF parsing, viewer modes, flip book, forms, signatures, security |
| 14 | [3D and model renderer](./14-model-3d-renderer.md)                   | Scene graph, cameras, glTF, animation, streaming, backends   |
| 15 | [Quality, security and accessibility](./15-quality-security-accessibility.md) | WCAG 2.2, OWASP Top 10:2025, performance, energy, safety |
| 16 | [Feature support matrix](./16-feature-support-matrix.md)             | Every feature, its priority, phase, and status               |
| 17 | [Component behavior](./17-component-behavior.md)                     | Behavior, keyboard and accessibility contracts, mockups (`mockups/`) |
| 18 | [Rendering and displays](./18-rendering-and-displays.md)             | WebGL, WebGPU, CPU rendering, parallelism, frame pacing, HiDPI, multi-monitor, screen sharing, shaders |
| 19 | [Theming and configuration](./19-theming-and-configuration.md)       | Dark, light, and system themes, design tokens, customization, configuration scopes |
| 20 | [Decisions and open questions](./20-decisions-and-open-questions.md) | Single register of D1 to D4, R1 to R15, and open questions (OQ-*) by epic and feature |
| 21 | [Component catalog](./21-component-catalog.md)                       | Title, description, preview, reactive hooks, and events for each component (`mockups/catalog/`) |
| 22 | [Providers, localization and access control](./22-providers-i18n-and-access.md) | Theme, locale, layout, and ACL providers, i18n and formatting, `can:` directive, route and action authorization |
| 23 | [Modules and micro-frontends](./23-modules-and-micro-frontends.md)   | Module manifest, lazy and runtime loading, composition, shared singletons, failure and recovery, module tests |
| 24 | [Build, package, deploy and CI/CD](./24-build-package-deploy-and-cicd.md) | Build outputs, packages, Docker, Kubernetes, release and rollback, GitHub and GitLab pipelines |
| 25 | [UI components catalog](./25-ui-components-catalog.md)               | Every component with name, description, behavior, variations, and mockup (`mockups/catalog/`) |
| 26 | [Web platform and Penoos API catalog](./26-web-platform-api-catalog.md) | About 60 browser APIs (input, media, storage, networking, PWA, files, a11y) and Penoos utilities (clickaway, shortcuts, undo and redo, thumbnails) with tiers and fallbacks |
| 27 | [UI directives and composables](./27-ui-directives-and-composables.md) | Gesture directives (ripple, touch pan, swipe, hold, repeat, scroll fire) and composables (timers, events, media query, transport, meta, drop zone) |
| 28 | [Rich editor and onscreen keyboard](./28-rich-editor-and-onscreen-keyboard.md) | Pluggable WYSIWYG rich editor and multi-language onscreen keyboard with accessibility and security rules |
| 29 | [Project structure plan](./29-project-structure-plan.md) | Agent-readable repository tree, layer rules, where to find tests and docs, and the migration from placeholder folders |
| 30 | [3D feature plan](./30-3d-feature-plan.md)                           | Three.js-equivalent feature catalog, 3D crate plan, stages, example crates, effort and LOC estimate |
| 31 | [CI/CD and release](./31-cicd-and-release.md)                        | GitHub setup, branch gates, tag releases, crates.io publishing, flowcharts, sequences, SRE runbook |

Also see [CHANGELOG.md](./CHANGELOG.md) for the draft history.

## Versioning rules for drafts

- Each document carries its own `Version` in the header table. Use semantic versioning per document:
  - **MAJOR**: a decision that changes the structure of the architecture (for example, replacing the reactive model).
  - **MINOR**: a new section, feature, or proposal.
  - **PATCH**: wording, diagrams, typo, or link fixes.
- Every change to any document adds an entry to [CHANGELOG.md](./CHANGELOG.md).
- When a proposal in [11-recommendations-and-decisions.md](./11-recommendations-and-decisions.md) is decided,
  its status changes to `Accepted`, the affected documents move to the next MAJOR version, and the decision
  is copied into an ADR under [adr/](./adr/) (ADR-001 to ADR-005 exist; the next number is ADR-006).

## Conventions

- "MUST", "SHOULD", and "MAY" follow RFC 2119.
- Priorities: **P0** = required for the first usable release, **P1** = required for a complete 1.0, **P2** = later.
- Diagrams use Mermaid so they render on GitHub.
