# ADR-004 — Styling strategy and copy-in component delivery

| Field        | Value                                   |
|--------------|-----------------------------------------|
| Version      | 0.1.0                                   |
| Status       | Accepted                                |
| Date         | 2026-11-29                              |
| Decision ID  | D4                                      |
| Supersedes   | None                                    |

## Context

Teams use different styling tools. Some use Tailwind; others avoid utility CSS or do not want a Node build step. The framework must also style native backends, so styling cannot depend only on CSS. Component delivery has two choices: a versioned package dependency, or copy-in source that the user owns, as in rust-ui ([25](../25-ui-components-catalog.md)).

Source: [11](../11-recommendations-and-decisions.md) §2, D4; [19](../19-theming-and-configuration.md) §3.

## Decision

Use **Option C**:

- **Design tokens are the contract.** Colors, spacing, typography, radii, and motion are defined once as tokens and mapped to each backend. Native backends read the same tokens.
- **Two styling paths, both supported.** The **pure CSS path** is the default for new projects, so Node is never required. The **Tailwind path** is enabled by one flag in the CLI. Both are tested for visual parity (see [19](../19-theming-and-configuration.md)).
- **Copy-in delivery is the default.** The CLI copies component source into the user's project, as rust-ui does. Users own and edit the code. The CLI tracks checksums and never overwrites modified files without a diff (R11 in [11](../11-recommendations-and-decisions.md) §1).

## Alternatives considered

| Option | Result |
|--------|--------|
| A. Tailwind only | Rejected as the only path. It needs a build tool, is weaker for native backends, and excludes teams that avoid utility CSS. |
| B. Pure CSS only | Rejected as the only path. It is the lowest dependency, but it ignores teams that already use Tailwind. |

## Consequences

- Positive: no Node requirement by default; Tailwind users are supported; native and web share tokens.
- Negative: two paths must be tested and kept in visual parity. This adds CI cost.
- Follow-up: the parity test suite and golden tests for copy-in output (R8 in [11](../11-recommendations-and-decisions.md) §1) are part of phase 3.

## Related

[07](../07-ui-components-and-styling.md), [19](../19-theming-and-configuration.md), [25](../25-ui-components-catalog.md), [20](../20-decisions-and-open-questions.md) (D4).
