# ADR-003 — Mixed dependency policy

| Field        | Value                                   |
|--------------|-----------------------------------------|
| Version      | 0.1.0                                   |
| Status       | Accepted                                |
| Date         | 2026-11-29                              |
| Decision ID  | D3                                      |
| Supersedes   | None                                    |

## Context

The framework promises the lowest dependency footprint for users. It also needs productive tooling for code generation, parsing, and CLI work. A strict zero-dependency rule everywhere would slow tooling. An ecosystem-first rule would add transitive dependencies to every user's runtime, which conflicts with the size and audit goals in [15](../15-quality-security-accessibility.md).

Source: [11](../11-recommendations-and-decisions.md) §2, D3; R3 in [11](../11-recommendations-and-decisions.md) §1.

## Decision

Use the **mixed policy (Option C)**:

- **Runtime crates have zero third-party dependencies.** This covers `penoos-ui-reactive`, the runtime, `penoos-ui-web-api`, the JSON core, and validation. Only `wasm-bindgen` and `web-sys` are allowed for the web backend, as the platform bindings.
- **Build-time and tooling crates may use mature crates** such as `syn`, `quote`, and `clap`, where they reduce effort in code generation and the CLI.
- **Opt-in runtime features may use well-known crates.** For example, `serde` backs JSON and server functions only when its feature is enabled. `jiff` backs `time-jiff` (see [20](../20-decisions-and-open-questions.md), OQ-TIME-01).
- **Enforcement:** `cargo deny` and a per-crate allowlist run in CI (R3). A crate that adds a dependency outside its allowlist fails the build.

## Alternatives considered

| Option | Result |
|--------|--------|
| A. Strict zero dependencies everywhere, including tooling | Rejected. It forces hand-written parsers and generators for tooling, which costs more than it saves. |
| B. Pragmatic: well-known crates allowed everywhere | Rejected. It puts transitive dependencies in every user's runtime and is harder to audit. |

## Consequences

- Positive: the shipped runtime stays small and easy to audit; tooling stays productive.
- Negative: two rules must be explained. The contributor guide must list which crates each layer may use.
- Follow-up: the per-crate allowlist is written in phase 0 with the workspace scaffold ([03](../03-workspace-and-scaffold.md)).

## Related

[03](../03-workspace-and-scaffold.md), [15](../15-quality-security-accessibility.md), [20](../20-decisions-and-open-questions.md) (D3).
