# 24 — Build, Package, Deploy, and CI/CD

| Field        | Value      |
|--------------|------------|
| Version      | 0.1.1      |
| Status       | Draft      |
| Last updated | 2026-11-28 |

## 1. Goals

- One command per target: `penoos build`, `penoos package`, `penoos deploy`.
- Reproducible builds with pinned toolchains, lockfiles, and content hashes.
- Every artifact is signed, has an SBOM, and passes the same gates in CI on GitHub Actions and GitLab CI.
- Same container image runs in Docker and Kubernetes. Environment-specific values are injected at start, not baked in at build.
- Micro-frontend modules are built, verified, and released independently of the shell ([23](./23-modules-and-micro-frontends.md)).

## 2. Compile, bundle, and build outputs

### 2.1 Targets

| Target | Build | Output |
|--------|-------|--------|
| Web CSR | `cargo build --target wasm32-unknown-unknown`, `wasm-bindgen`, optional `wasm-opt` ([08](./08-tooling-cli-devtools.md) §5) | `dist/` static bundle |
| Web SSR | Native server binary that renders and serves the app | `server` binary |
| SSG | Pre-render routes from the route list ([06](./06-rendering-modes-and-targets.md)) | `dist/` with HTML per route |
| Module | Same as Web CSR, but output is a module directory | `dist-modules/<name>/` with `penoos-module.json` |
| Desktop (GTK, macOS, Windows) | Native release build per OS | Binary per platform |
| Android and iOS | Platform toolchains from [03](./03-workspace-and-scaffold.md) §5 | `.aab` or `.apk`, `.ipa` |

### 2.2 Build modes

- `dev`: source maps, hot reload enabled, no `wasm-opt`.
- `release`: `opt-level = "s"` or `"z"` by budget, LTO, `wasm-opt`, hashed file names, dev features compiled out. Hot reload in a release build is a compile error (see [15](./15-quality-security-accessibility.md) §3, A02).
- `profile`: release plus tracing and symbols, for the benchmark and profiling runs ([15](./15-quality-security-accessibility.md) §4.2).

### 2.3 Module build output

- Each module builds to `dist-modules/<name>/` with its entry, assets, and a generated `penoos-module.json` containing SRI hashes.
- The build fails if the module links a shell singleton (see [23](./23-modules-and-micro-frontends.md) §6).
- Module versions are independent of the shell version. The shell reads the module index, not the module's source tree.

### 2.4 Bundle output rules

- Assets are named with a content hash (`app.<hash>.wasm`). The HTML and the module index are not hashed.
- `build-manifest.json` lists files, hashes, sizes, and routes ([08](./08-tooling-cli-devtools.md) §5). The size budget check reads it ([15](./15-quality-security-accessibility.md) §4.1).
- Builds are byte-reproducible for the same inputs and toolchain. A CI job builds twice and compares hashes.

## 3. Packaging

| Package | Contents | Use |
|---------|----------|-----|
| Static web bundle (`.tar.gz`) | `dist/` plus `build-manifest.json` and a checksum file | Upload to any static host or CDN |
| Module archive (`.penoos-module`) | `dist-modules/<name>/` as a zip, signed | Publish to the module index |
| Container image (OCI) | Server binary, or static files behind a small server, non-root | Docker and Kubernetes (§5) |
| Standalone server binary | Server with embedded assets, one file per OS and arch | Run without a container |
| Offline HTML file | Single HTML file with inlined assets, for demos and offline review | Opened from disk. Module loading and service workers are not supported in this mode. |
| Desktop installer | `.dmg` (macOS), `.msi` (Windows), `.deb` and `.AppImage` (Linux) | Installed app. Code-signed and notarized where the OS requires it. |
| Mobile packages | `.aab` and `.apk` (Android), `.ipa` (iOS) | Store or sideload distribution |
| Crates | `penoos-ui-*` crates | Published to crates.io in dependency order |

Package naming: `penoos-<app>-<version>-<os>-<arch>`, for example `penoos-shop-1.4.0-linux-x86_64.tar.gz`.

## 4. Docker

### 4.1 Image strategy

- Multi-stage Dockerfile: a builder stage with the pinned Rust toolchain and `wasm-bindgen` CLI, then a runtime stage.
- Static web bundle runs in a minimal static file server image. The server binary runs in a `scratch` or distroless base image.
- Runs as a non-root user with a read-only root filesystem. Writable paths are a volume.
- Image is tagged with the version and the commit SHA. `latest` is not used in deployment manifests.

Illustrative Dockerfile (not final):

```text
# syntax=docker/dockerfile:1
FROM rust:1.xx-slim AS build                 # pinned in rust-toolchain.toml
WORKDIR /src
COPY . .
RUN penoos build --mode release --target server

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/penoos-server /app/server
COPY --from=build /src/dist /app/dist
USER nonroot
EXPOSE 8080
ENTRYPOINT ["/app/server"]
```

### 4.2 Runtime configuration

- Config is read at container start from environment variables and an optional mounted `config.json` (see [19](./19-theming-and-configuration.md) for configuration scopes).
- Values that differ per environment (API base URL, module index URL, feature flags, locale defaults) are never compiled into the bundle.
- Secrets come from the runtime (environment or secret mount), never from the image.

### 4.3 Health and operations

- `GET /healthz` (liveness) and `GET /readyz` (readiness, checks module index and API reachability).
- Logs go to stdout as structured JSON, without secrets or personal data ([15](./15-quality-security-accessibility.md) §3, A09).
- Graceful shutdown: stop accepting new connections, finish in-flight requests within 20 seconds.

## 5. Kubernetes

| Resource | Purpose |
|----------|---------|
| Deployment | Runs the image. Rolling update with `maxUnavailable: 0`. Pod security context: non-root, read-only root filesystem, no privilege escalation, seccomp `RuntimeDefault`. |
| Service | Cluster-internal port 8080. |
| Ingress or Gateway | TLS termination, security headers (CSP, HSTS), and caching headers (§6). |
| ConfigMap and Secret | Runtime config (§4.2) and secrets. |
| HorizontalPodAutoscaler | Scales on CPU for SSR. Static bundles usually need no HPA. |
| PodDisruptionBudget | Keeps at least one pod available during node maintenance. |
| Probes | Liveness on `/healthz`, readiness on `/readyz`. |

- A Helm chart is the packaging format for the manifests. It is optional in 1.0. Plain manifests are generated by `penoos deploy --dry-run` for review. See OQ-DEP-02.
- Micro-frontend modules are static files. They are served from the shell's CDN or a bucket, not from a per-module Deployment.

## 6. Deploy and release

### 6.1 Environments

| Environment | Trigger | Gate |
|-------------|---------|------|
| Preview | Pull request | Build, unit, and component tests pass. Preview URL per PR. |
| Staging | Merge to main | Full test suite, E2E scenarios ([09](./09-extensibility-testing-docs.md) §2.5), security scans (§7). |
| Production | Release tag | Manual approval, canary (5 percent for 15 minutes), smoke tests, benchmark budget check. |

### 6.2 Cache and rollout rules

- Hashed assets: `Cache-Control: public, max-age=31536000, immutable`.
- `index.html`, `build-manifest.json`, and the module index: `Cache-Control: no-cache`. This is how a new release is picked up.
- Module versions are separate paths (`/modules/reports/2.3.1/`). A rollout changes the module index pointer, not the files. Rollback is an index change.
- A new shell and its modules are compatible through the `api` range (see [23](./23-modules-and-micro-frontends.md) §3), so a shell can be promoted before or after a module.

### 6.3 Promotion and rollback

- The same artifact is promoted from staging to production. It is not rebuilt.
- Rollback redeploys the previous image digest or moves the module index pointer back. Both are one command: `penoos deploy rollback <env>`.

## 7. CI/CD

Both pipelines run the same stages. The commands are the same, so the logic lives in the `penoos` CLI, and the CI files only call it.

| Stage | Commands and checks | Blocks |
|-------|---------------------|--------|
| Lint | `cargo fmt --check`, `cargo clippy -D warnings`, `penoos fmt --check`, `penoos lint --json` (view and component rules, [08](./08-tooling-cli-devtools.md) §3.1), dependency-rule script | Merge |
| Test | `cargo test`, `wasm-bindgen-test`, component tests, contract tests ([09](./09-extensibility-testing-docs.md) §2) | Merge |
| E2E | Playwright scenarios on the built example apps | Merge (staging) |
| Security | `cargo deny check`, `cargo audit`, SAST rules for DOM sinks, secret scan, container scan, SBOM generation ([15](./15-quality-security-accessibility.md) §3.2) | Merge (high and critical) |
| Benchmark | Micro and macro benchmarks ([15](./15-quality-security-accessibility.md) §4.3) | Merge (more than 5 percent, significant); release (more than 10 percent) |
| Build | Build all targets in release mode, two builds compared for reproducibility | Release |
| Package | Archives, module archives, images, installers | Release |
| Sign | Sign artifacts and images (cosign-style keyless signing), attach SBOM and provenance | Release |
| Deploy | Staging, then production with canary and approval (§6) | Release |

### 7.1 GitHub Actions

- One workflow per concern: `ci.yml` (lint, test, E2E, security), `bench.yml` (nightly and on release tags), `release.yml` (build, package, sign, deploy).
- Jobs use a pinned toolchain from `rust-toolchain.toml`, cache `target/` and the cargo registry, and run the security scan with `permissions: contents: read` by default.
- Deploy jobs use an environment with required reviewers. Credentials come from OIDC, not stored secrets.

### 7.2 GitLab CI

- `.gitlab-ci.yml` with the stages `lint`, `test`, `e2e`, `security`, `bench`, `build`, `package`, `sign`, `deploy`.
- The same container image runs each stage. Protected environments require approval for production.
- Container scanning and SAST use GitLab's built-in templates. The `penoos` CLI commands are the same as in GitHub Actions.

### 7.3 Release process

- Semver per artifact: shell, server, each module, each crate.
- The changelog is generated from the per-crate change log ([03](./03-workspace-and-scaffold.md) §5) and the release notes are attached to the tag.
- Every release publishes the SBOM, checksums, signatures, and provenance attestation.

## 8. Verification matrix

| Artifact | Checked by | Evidence kept |
|----------|-----------|---------------|
| Static bundle | Size budget, hash check, E2E smoke | `build-manifest.json`, test report |
| Module archive | `penoos module verify`, SRI check, singleton rule | Module manifest, verification log |
| Container image | Container scan, non-root check, read-only FS test | Scan report, image digest |
| Installers | Signature and notarization check, install and launch test on each OS | Signed installer, test log |
| Crates | `cargo-semver-checks`, `cargo deny`, publish dry run | Semver report |

## 9. Open items

Register IDs: OQ-DEP-01 and OQ-DEP-02 in [20](./20-decisions-and-open-questions.md).

- Whether the server binary ships as a 1.0 target or only the static bundle and a container image. OQ-DEP-01.
- Helm chart as the supported packaging format, or plain manifests generated by the CLI. OQ-DEP-02.

## 10. Change log for this document

- 0.1.1 (2026-11-28): lint stage runs `penoos fmt --check` and `penoos lint --json` for view and component templates (§7).
- 0.1.0 (2026-11-28): first draft. Targets and build modes, module output, packages, Docker and Kubernetes, deploy and rollback, CI/CD on GitHub Actions and GitLab CI, and verification matrix.
