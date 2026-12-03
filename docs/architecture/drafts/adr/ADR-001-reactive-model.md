# ADR-001 — Fine-grained reactive model

| Field        | Value                                   |
|--------------|-----------------------------------------|
| Version      | 0.1.0                                   |
| Status       | Accepted                                |
| Date         | 2026-11-29                              |
| Decision ID  | D1                                      |
| Supersedes   | None                                    |

## Context

The framework must be fast on the web (CSR, SSR hydration) and on native backends (GTK, Android, iOS, desktop). Two models are candidates: fine-grained signals that update only the bindings that depend on a changed value, and a virtual DOM that re-renders components and diffs trees. Goals G1 and G13 in [01](../01-vision-and-scope.md) require low update cost and a small wasm binary. Native backends have no shared DOM to diff against, so a diff step adds cost on every platform.

Source: [11](../11-recommendations-and-decisions.md) §2, D1.

## Decision

Use **fine-grained signals** with a view template and bindings, as in Leptos. State lives in signals. The view creates each binding once, and a signal write updates only the bindings that read it. No virtual DOM and no tree diffing sit on the update path. The reactive crate `penoos-ui-reactive` stays free of third-party dependencies (R1 in [11](../11-recommendations-and-decisions.md) §1).

## Alternatives considered

| Option | Result |
|--------|--------|
| B. Virtual DOM with component re-render and diffing | Rejected. Familiar to React and Vue users, but it adds diffing cost on every update and makes native backends harder to keep fast. |
| C. Hybrid: signals for state, VDOM for rendering | Rejected. Two models to maintain and explain, and more code in the core. |

## Consequences

- Positive: small wasm, no diffing on the hot path, one model for web and native backends.
- Negative: signal rules (ownership, `move` closures, tracking scope) are less familiar to React developers. The docs must include a "coming from React or Vue" guide and clear examples of tracked and untracked reads.
- Follow-up: the API shape for `useState`, `useMemo`, and `useEffect` equivalents is defined in [05](../05-reactivity-router-state.md) and [17](../17-component-behavior.md). Phase 1 proves the model with a benchmark (R6).

## Related

[05](../05-reactivity-router-state.md), [02](../02-architecture-overview.md), [20](../20-decisions-and-open-questions.md) (D1).
