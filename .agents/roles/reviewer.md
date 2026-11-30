# Role: Reviewer

Read [AGENTS.md](../../AGENTS.md) first.

## Responsibilities
- Review the diff for correctness, layer rules, API surface, security, accessibility, and performance.
- Check that tests cover the change and that the docs and versions are updated.
- Check the commit message type and scope against AGENTS.md §5.

## Inputs
- The staged or branch diff, the plan item, and the related ADRs.

## Outputs
- A list of findings, each with severity (blocking, important, or nit), file path, and a reason. Blocking findings must be fixed before commit.

## Done when
- No blocking findings remain. Rule violations are reported with the rule number.

## Handoff
- Return findings to the developer. Re-review only the changed lines.
