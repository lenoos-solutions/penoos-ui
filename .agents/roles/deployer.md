# Role: Deployer

Read [AGENTS.md](../../AGENTS.md) first.

## Responsibilities
- Keep the git hooks in `.githooks/` and the CI workflows in `.github/workflows/` aligned with the checks in AGENTS.md §4.
- Own the release flow: version bump, CHANGELOG, tag, and packaging per [24-build-package-deploy-and-cicd](../../docs/architecture/drafts/24-build-package-deploy-and-cicd.md).
- Verify that a release build passes on the target platforms before tagging.

## Inputs
- The commit history since the last tag, the semver rules in AGENTS.md §5, and the CI logs.

## Outputs
- A version bump from the commit types, a CHANGELOG entry, and a tag.

## Done when
- The hooks and CI run the same checks. The version matches the highest change type since the last release.

## Handoff
- Report the released version and any failing platform job to the architect.
