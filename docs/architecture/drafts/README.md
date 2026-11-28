# Penoos UI — Architecture Drafts

| Field        | Value                     |
|--------------|---------------------------|
| Status       | Draft (not yet accepted)  |
| Version      | 0.1.0                     |
| Last updated | 2026-11-28                |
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
| 05 | [Reactivity, router and state](./05-reactivity-router-state.md)      | Signals, effects, stores, routing, data loading              |
| 06 | [Rendering modes and targets](./06-rendering-modes-and-targets.md)   | CSR, SSR, SSG, hydration, PWA, native backends, responsive   |
| 07 | [UI components and styling](./07-ui-components-and-styling.md)       | Component system, copy-in registry, Tailwind and pure CSS    |
| 08 | [Tooling, CLI and hot reload](./08-tooling-cli-devtools.md)          | CLI, dev server, hot reload, macros, devtools                |
| 09 | [Extensibility, testing and docs](./09-extensibility-testing-docs.md) | Plugin model, test strategy, documentation standards        |
| 10 | [Roadmap](./10-roadmap.md)                                           | Phases, milestones, steps, exit criteria                     |
| 11 | [Recommendations and open decisions](./11-recommendations-and-decisions.md) | Best practices and four decisions to settle later     |

Also see [CHANGELOG.md](./CHANGELOG.md) for the draft history.

## Versioning rules for drafts

- Each document carries its own `Version` in the header table. Use semantic versioning per document:
  - **MAJOR**: a decision that changes the structure of the architecture (for example, replacing the reactive model).
  - **MINOR**: a new section, feature, or proposal.
  - **PATCH**: wording, diagrams, typo, or link fixes.
- Every change to any document adds an entry to [CHANGELOG.md](./CHANGELOG.md).
- When a proposal in [11-recommendations-and-decisions.md](./11-recommendations-and-decisions.md) is decided,
  its status changes to `Accepted`, the affected documents move to the next MAJOR version, and the decision
  is copied into an ADR under `docs/architecture/adr/` (to be created when the first ADR is accepted).

## Conventions

- "MUST", "SHOULD", and "MAY" follow RFC 2119.
- Priorities: **P0** = required for the first usable release, **P1** = required for a complete 1.0, **P2** = later.
- Diagrams use Mermaid so they render on GitHub.
