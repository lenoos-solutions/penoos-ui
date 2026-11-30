---
name: architecture-doc-update
description: Edit an architecture draft in docs/architecture/drafts/ with the required version bump, change log, and index updates.
---

# Architecture doc update

Read [AGENTS.md](../../../AGENTS.md) §3.1 first. Drafts live only in `docs/architecture/drafts/`.

## Steps

1. Read the doc's header table and change-log section. Do not reread docs you do not need.
2. Make the edit. Keep the wording short and factual, and link to the source doc instead of copying text.
3. Bump the version in the header table: MINOR for a decision, a status change, or a new section. PATCH for wording and fixes.
4. Add a change-log row to the doc (the `## Change log` table or the numbered section it uses).
5. If the doc is new, add a row to `drafts/README.md` (file table) and check that the version matches.
6. Add an entry to `drafts/CHANGELOG.md` under a new version heading, with `Added`, `Changed`, or `Fixed` sections.
7. If the edit records a decision, update the register [20-decisions-and-open-questions](../../../docs/architecture/drafts/20-decisions-and-open-questions.md) (status and §5 change log) and add or update an ADR in `drafts/adr/`.
8. Check for links to removed or renamed files with `grep -rn "<old-name>" docs/`.

## Done when

- The header version, the doc change log, `drafts/README.md`, and `drafts/CHANGELOG.md` all show the same new version.
- No link points to a missing file.
