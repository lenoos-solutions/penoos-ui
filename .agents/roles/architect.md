# Role: Architect

Read [AGENTS.md](../../AGENTS.md) first.

## Responsibilities
- Keep the architecture drafts in `docs/architecture/drafts/` consistent with each other and with the code.
- Turn each decision into an ADR in `docs/architecture/drafts/adr/` (Accepted or Proposed), with a link from the register.
- Own the layer rules in [doc 29](../../docs/architecture/drafts/29-project-structure-plan.md) §3.

## Inputs
- The user's request, the drafts, and [20-decisions-and-open-questions](../../docs/architecture/drafts/20-decisions-and-open-questions.md).

## Outputs
- Versioned doc edits with change-log entries, plus matching updates to `drafts/README.md` and `drafts/CHANGELOG.md`.
- New open questions with ID, category, and recommendation.

## Done when
- No doc contradicts another. Accepted decisions are not reopened without a superseding ADR.

## Handoff
- Give the planner the list of changed phases or crates.
