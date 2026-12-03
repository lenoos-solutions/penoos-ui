# 31 — CI/CD and Release

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.2      |
| Status       | Draft      |
| Last updated | 2026-12-04 |

This document is the developer and operations guide for continuous integration, the release pipeline, and publishing the crates to crates.io. It covers what GitHub, GitHub Actions, and Cargo need, the step-by-step setup, the daily developer flow, the release flow, flowcharts and sequence diagrams, and the runbook for operating the pipeline. The implementation is in [`.github/workflows/`](../../../.github/workflows/) and [`scripts/release/`](../../../scripts/release/).

## 1. Decisions

| Area | Decision | Why |
|------|----------|-----|
| Branch model | `develop` is the integration branch. `master` is the release branch. | Matches the request. Feature work goes to `develop` through pull requests. |
| Gate for `develop` | Lint and test on pull requests and pushes. | Fast feedback for daily work. |
| Gate for `master` | Prepare, lint, test, browser tests, build, and package on pull requests and pushes. | `master` is always releasable. |
| Release trigger | A tag matching `v*.*.*` on a commit that is on `master`. | The tag is the release decision. The pipeline refuses a tag that is off `master`. |
| Release steps | Verify the tag, run the full gate, publish the crates, create the GitHub release. | A release runs the same checks as `master`, then publishes. |
| Crates published | All 43 workspace crates that are not examples. | The request says "all crates". Examples are sample apps, so `publish = false`. |
| Publish order | Dependencies first, computed from `cargo metadata`. | crates.io rejects a crate whose dependencies are not yet published. |
| Publish safety | Environment `crates-io` with required reviewers. Versions already on crates.io are skipped. | A human approves each publish. A rerun resumes a partial publish. |
| Credentials | A crates.io API token in the `crates-io` environment secret `CARGO_REGISTRY_TOKEN`. | The first publish of a new crate name needs a token. Trusted publishing is listed in §12 as a later step. |
| Action versions | Pinned to commit SHAs, with the version in a comment. | A moved tag cannot change what runs. |
| Permissions | `contents: read` by default. `contents: write` only in the GitHub release job. | Least privilege. |

## 2. Overview

The pipeline has three entry points, all in `.github/workflows/`:

| File | Runs on | Purpose |
|------|---------|---------|
| `ci.yml` | Pull requests and pushes to `develop` and `master` | Routes each event to the right gate |
| `gate.yml` | Called by `ci.yml` and `release.yml` (reusable workflow) | The quality gate: `full: false` for develop, `full: true` for master and releases |
| `release.yml` | Tags matching `v*.*.*` | Verify, gate, publish, release |

Helper scripts in `scripts/release/`:

| Script | Purpose |
|--------|---------|
| `verify-tag.sh <tag>` | Checks the tag format, the workspace version, the master ancestry, and the changelog section |
| `publish_crates.py check` | Checks the crate metadata and the dependency graph, with no build and no network |
| `publish_crates.py order` | Prints the publish order |
| `publish_crates.py package` | Packages the 43 crates with `cargo package --no-verify` |
| `publish_crates.py publish` | Publishes in order, skips versions already on crates.io, waits for the index |
| `release-notes.sh <version>` | Prints the changelog section for the version, and fails when it is empty |

### 2.1 Branch routing

```mermaid
flowchart TD
    Event[Push or pull request] --> Target{Target branch or tag}
    Target -->|PR into develop, or push to develop| Dev[ci.yml: develop gate, full = false]
    Dev --> DL[lint]
    Dev --> DT[test]
    Dev --> DB[browser tests]
    Target -->|PR into master, or push to master| Mas[ci.yml: master gate, full = true]
    Mas --> MP[prepare]
    Mas --> ML[lint]
    Mas --> MT[test]
    Mas --> MB[browser tests]
    ML --> MBuild[build]
    MT --> MBuild
    ML --> MPkg[package]
    MT --> MPkg
    Target -->|Tag v*.*.*| Rel[release.yml]
    Rel --> V{verify-tag}
    V -->|fails| Stop[Stop: nothing is built or published]
    V -->|passes| G[gate, full = true]
    G -->|fails| Stop
    G -->|passes| Appr{Approval in crates-io environment}
    Appr -->|rejected| Stop
    Appr -->|approved| Pub[publish crates in dependency order]
    Pub --> GR[GitHub release with notes and crate files]
```

### 2.2 Release sequence

```mermaid
sequenceDiagram
    autonumber
    actor Dev as Maintainer
    participant GH as GitHub
    participant Run as Actions runner
    participant Env as Environment crates-io
    participant CIO as crates.io
    Dev->>GH: merge the release pull request into master
    Dev->>GH: push tag vX.Y.Z on the master commit
    GH->>Run: start release.yml
    Run->>Run: verify-tag.sh (format, version, ancestry, changelog)
    Run->>Run: gate: prepare, lint, test, browser, build, package
    Run->>GH: request the crates-io environment
    GH-->>Dev: approval requested
    Dev->>GH: approve
    GH->>Run: environment approved, secret released to the job
    loop each crate, dependencies first
        Run->>CIO: cargo publish -p crate (skipped if the version exists)
        Run->>CIO: poll the sparse index until the version is visible
    end
    Run->>GH: gh release create with notes, .crate files, SHA256SUMS
    GH-->>Dev: release published
```

### 2.3 Publish loop and recovery

```mermaid
flowchart TD
    Start[publish_crates.py publish] --> Next{Next crate in order?}
    Next -->|no| Done[Done: GitHub release job runs]
    Next -->|yes| Exists{Version on crates.io index?}
    Exists -->|yes| Skip[Skip: already published] --> Next
    Exists -->|no| Pub[cargo publish -p crate --locked]
    Pub -->|fails| Fail[Job fails. Fix the cause, then rerun the job]
    Pub -->|succeeds| Wait{Visible in index within 15 min?}
    Wait -->|no| Fail
    Wait -->|yes| Next
    Fail -->|rerun| Start
```

## 3. Requirements

### 3.1 GitHub

| Item | Requirement |
|------|-------------|
| Repository | `lenoos-solutions/penoos-ui` |
| Branches | `develop` (exists), `master` (**does not exist yet**, see §4.1) |
| Actions | Enabled for the repository. Workflow permissions default to read. |
| Owner access | Admin on the repository, to configure branch protection, rulesets, and environments |
| Environment | `crates-io`, with required reviewers and a tag deployment rule |
| Secret | `CARGO_REGISTRY_TOKEN` in the `crates-io` environment |
| Runner | `ubuntu-24.04` (GitHub-hosted). It includes Google Chrome and chromedriver, which the browser tests need. |

### 3.2 Cargo and the crates

| Item | Requirement | Where it is checked |
|------|-------------|---------------------|
| `publish` | `true` in `[workspace.package]`. Examples set `publish = false`. | `publish_crates.py check` |
| Metadata | Each published crate has `description`, `license`, and `repository`. | `publish_crates.py check` |
| Path dependencies | Each workspace path dependency has a `version`. The version must match the workspace version. | `publish_crates.py check` |
| Dependency graph | Publishable crates depend only on publishable crates, with no cycle. | `publish_crates.py check` |
| Lockfile | `Cargo.lock` is committed. CI builds with `--locked`. | `gate.yml` |
| Version | `[workspace.package] version` equals the tag without `v`. | `verify-tag.sh` |
| Changelog | `CHANGELOG.md` has a `## [X.Y.Z]` section for the tag. | `verify-tag.sh`, `release-notes.sh` |
| Name | The crate name is free on crates.io. The first publish claims it. | All 53 workspace names (43 publishable) were checked on 2026-12-04, and all were free. |

### 3.3 Tools in CI

| Tool | Version | Installed by |
|------|---------|--------------|
| Rust | The channel in `rust-toolchain.toml` (stable), with rustfmt, clippy, rust-src, and the wasm32 target | rustup, on first `cargo` use |
| cargo-deny | 0.22.2 | `cargo install --locked --version` in the lint job |
| wasm-bindgen-cli | The version in `Cargo.lock` (0.2.130) | `cargo install --locked --version` read from `Cargo.lock` |
| actionlint | 1.7.12 | Release binary, in the lint job |
| Python | 3 (on the runner) | The publish script uses the standard library only |

The versions are set in `gate.yml` (`env`) and must change together with `Cargo.lock`.

## 4. GitHub setup procedure

Run these steps once, as a repository admin. The `gh` commands need the GitHub CLI logged in with admin scope (`gh auth login`). Each step can also be done in the web UI at the path shown.

### 4.1 Create the `master` branch

The repository has `main` (the default branch) and `develop`. The request names `master`, so the release gate needs a `master` branch. Choose one:

- **Option A (used in this document):** create `master` from the commit that should be released first.

  ```sh
  git fetch origin
  git push origin origin/develop:refs/heads/master
  ```

- **Option B:** use `main` instead. Replace `master` with `main` in `ci.yml`, `release.yml`, `verify-tag.sh`, and this document. This is the less disruptive option if `main` is already the release line.

Until one of these is done, `verify-tag.sh` fails with `branch 'master' does not exist on origin`, and `ci.yml` runs only for `develop`.

### 4.2 Protect the branches

Settings → Rules → Rulesets → New branch ruleset. Create one ruleset for each branch.

| Setting | `develop` | `master` |
|---------|-----------|----------|
| Target branches | `develop` | `master` |
| Require a pull request before merging | On. Approvals: 1. | On. Approvals: 1. |
| Require status checks to pass | On. Require branches to be up to date. | On. Require branches to be up to date. |
| Required checks | `develop / lint`, `develop / test`, `develop / browser tests` | `master / prepare`, `master / lint`, `master / test`, `master / browser tests`, `master / build`, `master / package` |
| Block force pushes | On | On |
| Restrict deletions | On | On |

The check names are `<caller job> / <job name>`. The caller jobs are `develop` and `master` in `ci.yml`. A check name appears only after the workflow has run once, so run the workflow on a test pull request before you add the required checks.

CLI equivalent for `master` (adjust the JSON for `develop`):

```sh
gh api -X POST repos/lenoos-solutions/penoos-ui/rulesets --input - <<'JSON'
{
  "name": "protect master",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["refs/heads/master"], "exclude": [] } },
  "rules": [
    { "type": "pull_request", "parameters": { "required_approving_review_count": 1, "dismiss_stale_reviews_on_push": true, "require_last_push_approval": false, "required_review_thread_resolution": true } },
    { "type": "required_status_checks", "parameters": { "strict_required_status_checks_policy": true, "required_status_checks": [
      { "context": "master / prepare" }, { "context": "master / lint" }, { "context": "master / test" },
      { "context": "master / browser tests" }, { "context": "master / build" }, { "context": "master / package" } ] } },
    { "type": "non_fast_forward" },
    { "type": "deletion" }
  ]
}
JSON
```

### 4.3 Protect the release tags

Settings → Rules → Rulesets → New tag ruleset.

| Setting | Value |
|---------|-------|
| Target tags | `v*.*.*` |
| Restrict creations | On. Only maintainers may create a matching tag. |
| Restrict updates | On. A tag cannot move. |
| Restrict deletions | On. A published tag is never deleted. |

A tag that was created by mistake and has not been published may be deleted by an admin. Record the reason in the release notes or the issue tracker.

### 4.4 Create the `crates-io` environment

Settings → Environments → New environment → `crates-io`.

| Setting | Value |
|---------|-------|
| Required reviewers | At least one maintainer other than the person who tags the release |
| Prevent self-review | On |
| Deployment branches and tags | Selected tags: `v*.*.*`. No branches. |
| Environment secrets | `CARGO_REGISTRY_TOKEN` (see §5) |

```sh
gh api -X PUT repos/lenoos-solutions/penoos-ui/environments/crates-io --input - <<'JSON'
{
  "prevent_self_review": true,
  "deployment_branch_policy": { "protected_branches": false, "custom_branch_policies": true }
}
JSON
# Then, in the UI: add the tag rule v*.*.* to the environment, and add the reviewers.
```

### 4.5 Set the default workflow permissions

Settings → Actions → General.

| Setting | Value |
|---------|-------|
| Actions permissions | Allow all actions and reusable workflows, or allow the actions this repository uses (`actions/*`, and the reusable workflows in this repository) |
| Workflow permissions | Read repository contents and packages permissions |
| Allow GitHub Actions to create and approve pull requests | Off |

The workflows also set `permissions` explicitly, so this setting is a second layer.

## 5. crates.io and Cargo setup procedure

Run these steps once. The token and the account are owned by a person, so record who owns them (see §10.4).

1. **Account.** Sign in to crates.io with GitHub. Verify the email address on the account. crates.io requires a verified email to publish.
2. **Owners.** Create a GitHub team, for example `lenoos-solutions/penoos-maintainers`. Add it as an owner of each crate after the first publish, so that the release does not depend on one person.
3. **Token.** crates.io → Account Settings → API Tokens → New token.
   - Scopes: `publish-new` and `publish-update`.
   - Crate scope: `penoos-*`, if available. Otherwise, no crate restriction.
   - Expiry: 90 days or less. Rotate it (see §10.4).
4. **Secret.** Store the token in the environment, not in the repository.

   ```sh
   gh secret set CARGO_REGISTRY_TOKEN --env crates-io --repo lenoos-solutions/penoos-ui
   # paste the token when prompted
   ```

5. **Local check before the first release.** Run these from a clean checkout of `master`, with the same toolchain as CI:

   ```sh
   python3 scripts/release/publish_crates.py check
   python3 scripts/release/publish_crates.py order
   python3 scripts/release/publish_crates.py package
   ```

6. **Cargo metadata rules** (enforced by `check`): see §3.2.
7. **Owners after the first publish.** Add the team, then check it:

   ```sh
   cargo owner --add github:lenoos-solutions:penoos-maintainers penoos-view
   cargo owner --list penoos-view
   ```

   Repeat for each crate, or script the loop over `publish_crates.py order`.

## 6. Developer procedure

### 6.1 Day-to-day change

1. Branch from `develop`: `git switch develop && git pull && git switch -c feat/short-name`.
2. Commit with Conventional Commits, as [AGENTS.md](../../../AGENTS.md) §5 requires.
3. Open a pull request into `develop`. The required checks are `develop / lint`, `develop / test`, and `develop / browser tests`.
4. Fix any failure in the same branch. The run restarts when you push.
5. Merge when the checks pass and a reviewer approves.

### 6.2 Release

1. **Prepare the version and the changelog on `develop`.**
   - Set `[workspace.package] version` in `Cargo.toml` to the new version (for example `1.0.1`).
   - Run `cargo check --workspace` (without `--locked`) to update `Cargo.lock`, then `cargo check --workspace --locked` to confirm, and commit both files.
   - In `CHANGELOG.md`, rename `## [Unreleased]` to `## [1.0.1] - YYYY-MM-DD` and add an empty `## [Unreleased]` above it.
2. **Run the gate locally.** These are the same checks as `master`:

   ```sh
   cargo fmt --all -- --check
   cargo clippy --workspace --lib --bins --tests --examples --locked -- -D warnings
   RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
   cargo deny check
   cargo test --workspace --lib --bins --tests --examples --locked
   python3 scripts/release/publish_crates.py check
   ```

3. **Open a release pull request** from `develop` into `master`. The required checks are the six `master /` checks. Merge after they pass and a reviewer approves.
4. **Tag the merge commit on `master`.** The tag must be annotated and must point at a commit on `master`.

   ```sh
   git switch master && git pull
   git tag -a v1.0.1 -m "Penoos UI 1.0.1"
   git push origin v1.0.1
   ```

5. **Approve the release.** The `release` run waits at the `crates-io` environment. A reviewer other than the tagger approves it in the Actions run.
6. **Check the result.** The run ends with the GitHub release, which lists the crates and links each one on crates.io. Check that each crate page shows the new version.
7. **Bring `master` back into `develop`.** Open a pull request from `master` to `develop`, so that the changelog and version match on both branches.

### 6.3 Hotfix

A hotfix is a fix on `master` for a released version.

1. Branch from `master`, with the fix and a test, and update `CHANGELOG.md` under `[Unreleased]`.
2. Open a pull request into `master`. The full gate runs.
3. Bump the PATCH version, then follow §6.2 steps 1 to 7.
4. Merge `master` into `develop` afterwards, so that the fix is not lost.

## 7. Versioning and tags

- Tags are `vMAJOR.MINOR.PATCH`, with an optional prerelease part: `v1.0.1`, `v1.0.1-rc.1`.
- The tag must equal `[workspace.package] version` with `v` in front. `verify-tag.sh` checks this.
- A prerelease tag (one with a `-` part) publishes the crates and creates a GitHub prerelease.
- A version that is published is never reused. A mistake is fixed by a new version (see §10.3).
- [AGENTS.md](../../../AGENTS.md) §5 describes the version rule. The first release tag is the owner's decision. The pipeline accepts any version, as long as the tag matches the workspace version.

## 8. Release notes

The GitHub release body is made from two parts:

1. The changelog section for the version, from `CHANGELOG.md`, extracted by `release-notes.sh`. The release fails when the section is empty.
2. A list of the published crates, with a link to each crate on crates.io, from the publish job.

Each run also writes the crate list to the job summary.

## 9. Operations (SRE)

### 9.1 Service levels (targets, to measure after the first month)

| Measure | Target |
|---------|--------|
| Develop gate, pull request to result | p95 under 25 minutes |
| Master gate, pull request to result | p95 under 60 minutes |
| Release, tag to GitHub release | p95 under 3 hours. The publish job runs 43 crates in sequence, and waits for each to appear in the index. |
| Release success rate | At least 95% of tags release on the first run. Failures are recorded with the cause. |

### 9.2 Signals

- Workflow runs in the Actions tab. Failed runs notify the people who watch the repository. Set notifications for workflow failures in your profile.
- The job summary of the publish job lists the crates published in that run.
- The crates.io page of each crate shows the version and the download count.

### 9.3 Runbook

| Situation | Action |
|-----------|--------|
| Gate failed on a pull request | Read the first failing step. Reproduce it with the command in §6.2 step 2. Push the fix. |
| `verify tag` failed: version mismatch | The tag does not match `Cargo.toml`. Delete the tag if it was not published (`git push --delete origin vX.Y.Z`, then `git tag -d`). Fix `Cargo.toml`, then tag again. |
| `verify tag` failed: not on master | The tag is on a commit that is not in `master`. Delete the unpublished tag, merge the commit into `master`, and tag again. |
| `verify tag` failed: no changelog section | Rename `[Unreleased]` in `CHANGELOG.md` as §6.2 step 1 says. Delete the unpublished tag, commit, merge, and tag again. |
| Publish failed part way | Read the failing crate in the log. Fix the cause (for example, a missing description or a rate limit). Rerun the `publish crates` job. Versions already on crates.io are skipped. |
| Publish waited too long for the index | Crates.io indexing can be slow. Rerun the job after a few minutes. The published crates are skipped. |
| `CARGO_REGISTRY_TOKEN` rejected | The token expired or lost its scope. Create a new token (§5 step 3), then update the environment secret. Rerun the job. |
| A published version is broken | Yank it: `cargo yank --version X.Y.Z -p crate`. Yanking stops new projects from using it, but existing lockfiles still work. Publish a fixed version. Never reuse the number. |
| A wrong version was published | Yank the wrong version, publish the fix as the next PATCH version, and say so in the release notes. |
| GitHub release failed but crates published | Rerun the `GitHub release` job. If the release exists, delete it in the UI first (the tag stays). |
| Reviewer unavailable for approval | Ask another maintainer with access to the `crates-io` environment. Do not add yourself as a reviewer to approve your own tag. |

### 9.4 Rollback

crates.io does not allow a version to be deleted. The rollback is a yank plus a forward fix (§9.3). Do not move or delete a published tag.

## 10. Security

### 10.1 Supply chain

- Every third-party action is pinned to a commit SHA. The comment on each line gives the version.
- The gate runs `cargo deny check` for licenses, advisories, and sources.
- `Cargo.lock` is committed, and CI builds with `--locked`.
- The `crates-io` secret is available only to the publish job, after approval, and only for tags `v*.*.*`.

### 10.2 Least privilege

- Each workflow sets `permissions: contents: read`.
- The GitHub release job is the only job with `contents: write`.
- `actions/checkout` does not persist credentials, except where the job needs them.

### 10.3 Trust boundaries

- A pull request from a fork runs the `ci.yml` jobs with read-only permissions and no secrets. The gate uses no secrets.
- A tag can be created only by maintainers (§4.3).
- Approval by a second person gates the publish (§4.4).

### 10.4 Credentials

- The crates.io token is owned by a named person. Keep a second owner of the crates, so that a departure does not block releases.
- Rotate the token every 90 days, or at once when a maintainer leaves or a secret may have leaked.
- Trusted publishing (OIDC from GitHub to crates.io) removes the long-lived token. It can be used once each crate exists, and it is recorded as KL-CI-05.

## 11. Local equivalents

| CI job | Local command |
|--------|---------------|
| prepare | `python3 scripts/release/publish_crates.py check` |
| lint | `cargo fmt --all -- --check`, `cargo clippy --workspace --lib --bins --tests --examples --locked -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked`, `cargo deny check` |
| test | `cargo test --workspace --lib --bins --tests --examples --locked` |
| browser tests | `cargo test -p <package> --locked --target wasm32-unknown-unknown --test browser` for each package with `tests/browser.rs` |
| build | `cargo build --workspace --release --locked`, then `./examples/todo-ssr-hydrate/build.sh` |
| package | `python3 scripts/release/publish_crates.py package` |
| verify tag | `bash scripts/release/verify-tag.sh vX.Y.Z` |
| release notes | `bash scripts/release/release-notes.sh X.Y.Z` |

The pre-commit and pre-push hooks run most of these checks. See [development guide](../../guides/development.md).

## 12. Known limits

Each limit has an ID, a priority, and the next step, as [AGENTS.md](../../../AGENTS.md) §3.5 requires. The priorities are defined in [doc 13](./13-pdf-subsystem.md) §14.

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-CI-01 | P0 | Branches | The `master` branch does not exist. The release gate and the `master` checks cannot run until it exists (§4.1). | Choose option A or B in §4.1, create the branch, then run the `ci.yml` workflow once on a test pull request. |
| KL-CI-02 | P1 | Verification | The develop path has run on GitHub: the first `ci.yml` run on `develop` (run 47209915073) passed lint, test, and browser tests on `ubuntu-24.04`, and skipped the master jobs. Its Node 20 warning led to the Node 24 action versions now pinned. Not yet verified on GitHub: the master gate (prepare, build, package), the release path, the crates-io approval, and the required check names in §4.2. | Open a pull request into `master` after KL-CI-01. Then publish a prerelease tag `vX.Y.Z-rc.1` on `master` with a version nobody has used, and record the result here. |
| KL-CI-03 | P1 | Browser tests | The browser job passed on the GitHub runner (run 47209915073), so the runner image provides Chrome and chromedriver. The image changes over time, and a change can break the job without any change in this repository. | Pin the runner image when it is available as a fixed label, and check the Chrome and chromedriver versions in the job log. Add a step that installs a matching chromedriver if the image lacks one. |
| KL-CI-04 | P1 | Publishing | The publish job is sequential, and each crate waits for the index. 43 crates can take about an hour, more if the index is slow. | Measure the first release. If it is too slow, publish independent crates in parallel. Compute the layers from the dependency graph in `publish_crates.py order`. |
| KL-CI-05 | P1 | Credentials | Publishing uses a long-lived API token. | Set up trusted publishing for each crate after its first publish, and remove the token (§10.4). |
| KL-CI-06 | P1 | Ownership | Crate ownership is manual (§5 step 7). | Add the team as owner of every crate after the first release, and check it in the release checklist. |
| KL-CI-07 | P2 | Packaging | The package job uses `--no-verify`. The full build check comes from `cargo publish` in the publish job, which runs after approval. | Add a `cargo package` verification job for the leaf crates, so a broken package is found before approval. |
| KL-CI-08 | P2 | Supply chain | No SBOM and no build provenance attestation. | Generate an SBOM (CycloneDX) and attest the `.crate` files with `actions/attest-build-provenance`, after the first release. |
| KL-CI-09 | P2 | Dependencies | Action SHAs and tool versions are updated by hand. | Add Dependabot for `github-actions`, and a check that `ACTIONLINT_VERSION` and `CARGO_DENY_VERSION` match the release notes. |
| KL-CI-10 | P2 | Platforms | CI runs on Linux only. macOS and Windows are not built or tested by CI. | Add a macOS and a Windows job to `gate.yml` for the native crates, once the native backends have tests that run there. |
| KL-CI-11 | P2 | Metrics | The SLO targets in §9.1 are estimates. | Measure the first month of runs and replace the estimates. |
| KL-CI-12 | P2 | Dependencies | `Cargo.lock` pins `pin-project-lite` 0.2.18, which crates.io has yanked. Every package and publish run prints a yank warning. It does not block the release. | Run `cargo update -p pin-project-lite`, check the tests, and record the change in the changelog. |

Last reviewed: 2026-12-04.

## 13. Change log for this document

- 0.1.2 (2026-12-04): local package run of the 43 crates verified (checksums OK). KL-CI-12 added for the yanked `pin-project-lite` in the lockfile.
- 0.1.1 (2026-12-04): first run results recorded (KL-CI-02, KL-CI-03). Action pins moved to Node 24 versions after the Node 20 deprecation warning on the first run.
- 0.1.0 (2026-12-04): first version. Branch routing, release sequence, publish loop, GitHub and crates.io setup, developer and release procedures, runbook, and known limits KL-CI-01 to KL-CI-11.
