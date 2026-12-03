---
name: semver-commit
description: Make a Conventional Commit with the correct type, scope, and SemVer effect for Penoos UI, and run the hooks before commit and push.
---

# Semver commit

Read [AGENTS.md](../../../AGENTS.md) §4 and §5 first.

## Steps

1. Review what changed: `git status` and `git diff --stat`. Keep unrelated changes out of the commit.
2. Pick the type from AGENTS.md §5. Use `feat` for new capability (MINOR), `fix` or `hotfix` for bugs (PATCH), and `docs`, `chore`, `test`, `refactor`, `ci`, or `build` when no release is needed.
3. Pick the scope: the crate (`penoos-ui-router`) or area (`architecture`, `agents`, `hooks`).
4. Write the subject in the imperative, lowercase, at most 255 characters, with no trailing period. Example: `docs(architecture): add project structure plan`.
5. Write the body when the reason is not obvious. Mention the ADR, doc, or open question ID. Mark a breaking change with `!` or a `BREAKING CHANGE:` footer.
6. Add the trailer: `Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>`.
7. Stage the files by name, then commit. The `pre-commit` and `commit-msg` hooks run. Fix the cause if a hook fails. Do not use `--no-verify`.
8. Before push, run the `pre-push` checks. Push to the current branch with `git push`.
9. Version until the first tag: keep the workspace version on `0.1.x` and bump only the PATCH number in the root `Cargo.toml` (`[workspace.package] version`) for each code commit. Do not bump MINOR or MAJOR before the tag, even for `feat` or a breaking change (AGENTS.md §5).

## Examples

- `feat(penoos-ui-router): add nested route guards`
- `fix(penoos-ui-reactive): stop effect re-run on equal value`
- `docs(architecture): record ADR-005 for router model`
- `chore(hooks): add commit-msg format check`
- `hotfix(penoos-ui-ssr): escape attribute values`
- `feat(penoos-ui-web-api)!: rename fetch error type`
