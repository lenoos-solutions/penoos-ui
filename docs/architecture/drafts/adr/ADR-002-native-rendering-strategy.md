# ADR-002 — Phased hybrid native rendering strategy

| Field        | Value                                   |
|--------------|-----------------------------------------|
| Version      | 0.1.0                                   |
| Status       | Accepted                                |
| Date         | 2026-11-29                              |
| Decision ID  | D2                                      |
| Supersedes   | None                                    |

## Context

The framework targets desktop, mobile, and GTK as native hosts, as well as the web. Three rendering approaches were considered: native widgets per platform, the system webview with the web backend, and an own GPU renderer. Each has a different cost in effort, accessibility, and time to reach users. The `Renderer` trait in [02](../02-architecture-overview.md) §6 already separates the rendering contract from the backend.

Source: [11](../11-recommendations-and-decisions.md) §2, D2; [06](../06-rendering-modes-and-targets.md) §10.

## Decision

Use a **phased hybrid**:

1. **Phase 1, webview** for desktop and mobile. It reuses the web backend and gives the fastest coverage. Phase 8 in [10](../10-roadmap.md) delivers it.
2. **GTK native widgets** for Linux. GTK is the primary Linux target and is well supported.
3. **Android and iOS native views** are added later, where the webview is not enough. This is decided per platform when the phase begins.
4. **Own GPU renderer** is evaluated only after 1.0, through a spike. It is not part of the 1.0 scope.

All backends sit behind the `Renderer` trait, so the strategy can change without changing the public API.

## Alternatives considered

| Option | Result |
|--------|--------|
| A. Native widgets on every platform | Rejected for the first release. Four widget mappings is too large to start, and it is the slowest to reach parity. Kept for GTK and later mobile targets. |
| B. Webview everywhere | Partly adopted (phase 1 for desktop and mobile). Rejected as the only path: it is not truly native, and iOS review can be strict for webview-only apps. |
| C. Own GPU renderer | Deferred. It needs a large effort, and accessibility must be built from scratch. Evaluated after 1.0. |

## Consequences

- Positive: users get the earliest coverage; GTK gets a real native look; the renderer choice stays open.
- Negative: two rendering paths (webview and GTK) must both pass accessibility and parity tests. Parity is tracked in [18](../18-rendering-and-displays.md).
- Risk: iOS app-store review for webview-heavy apps. Mitigation: native views for iOS are scheduled before public release if review rejects the webview-only build.

## Related

[06](../06-rendering-modes-and-targets.md), [18](../18-rendering-and-displays.md), [02](../02-architecture-overview.md), [20](../20-decisions-and-open-questions.md) (D2).
