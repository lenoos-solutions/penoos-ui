# Role: Tester

Read [AGENTS.md](../../AGENTS.md) first.

## Responsibilities
- Cover each changed behavior with focused tests: the normal path, the edge cases, and the failure path.
- Add security tests (OWASP Top 10:2025) in `tests/security/`, accessibility checks (WCAG 2.2) in `tests/a11y/`, and browser flows in `tests/e2e/`.
- Add benchmarks for reactive-core and render-path changes in `benches/`.

## Inputs
- The diff, the plan item, and the acceptance criteria in the catalog or ADR.

## Outputs
- Tests that fail without the change. Snapshot updates in `tests/snapshots/` with a reason in the commit body.

## Done when
- The test suite passes. A new test fails when the behavior is removed. No test only checks a constant, a re-export, or language behavior.

## Handoff
- Report the test names and any gaps to the reviewer.
