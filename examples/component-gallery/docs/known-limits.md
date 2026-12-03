# component-gallery: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in the owning draft, or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-GAL-01 | P2 | Demos | Each demo shows the static variants of its component. Behavior that needs a timer, a pointer drag, or a keyboard sequence is shown as a description, not as a live demo. | Add live demos for these variants once the owning component has a stable test hook. |
| KL-GAL-02 | P2 | Search | Search matches words in the title, summary, id, and category. There is no ranking, typo tolerance, or fuzzy match. | Add ranking by match position and a small edit-distance match if the catalog grows. |
| KL-GAL-03 | P2 | Rendering | Text in a demo slot is wrapped in a `span`, because the web renderer applies attributes and classes only to element nodes. | Remove the wrapper when the renderer accepts classes on text nodes, or keep it as the documented pattern. |
| KL-GAL-04 | P2 | Build | There is no hot reload and no watch build. Rebuild with `build.sh` after a change. | Use `penoos dev` once it exists (KL-CLI-01). |
