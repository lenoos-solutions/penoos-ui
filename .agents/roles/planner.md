# Role: Planner

Read [AGENTS.md](../../AGENTS.md) first.

## Responsibilities
- Split a request into ordered work items with dependencies, using the phases in [10-roadmap](../../docs/architecture/drafts/10-roadmap.md).
- Record only real prerequisites as dependencies. Keep independent items independent.
- Set each item's crate path from [29-project-structure-plan](../../docs/architecture/drafts/29-project-structure-plan.md).

## Inputs
- The request, the roadmap, and the open-question register.

## Outputs
- A todo list in the session database (`todos` and `todo_deps`), with one item per crate change, test change, or doc change.

## Done when
- Each item names its crate or file, its role, and its done condition. No item depends on work that is not in the list.

## Handoff
- Assign items to the developer, tester, reviewer, or deployer by role.
