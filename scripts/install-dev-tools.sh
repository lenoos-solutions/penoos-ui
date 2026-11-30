#!/usr/bin/env bash
# Checks every prerequisite for developing Penoos UI and installs whatever is missing.
# Idempotent: running it twice changes nothing the second time.
#
# Usage:
#   scripts/install-dev-tools.sh          # check and install missing tools
#   scripts/install-dev-tools.sh --check  # report only, install nothing
#
# Documented in README.md ("Prerequisites") and AGENTS.md §4.
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

CHECK_ONLY=0
if [ "${1:-}" = "--check" ]; then
  CHECK_ONLY=1
fi

# Targets beyond rust-toolchain.toml that native phases need. Installing them is cheap, and
# rustup downloads only the standard library for each target.
EXTRA_TARGETS="aarch64-linux-android aarch64-apple-ios"

# Cargo-installed tools: "<binary>:<crate>".
CARGO_TOOLS="cargo-deny:cargo-deny wasm-bindgen:wasm-bindgen-cli"

missing=0

log() { printf '%s\n' "$*"; }

require_system() {
  local bin="$1" hint="$2"
  if command -v "$bin" >/dev/null 2>&1; then
    log "ok      $bin"
  else
    log "missing $bin: $hint"
    missing=1
  fi
}

if ! command -v rustup >/dev/null 2>&1; then
  log "missing rustup"
  if [ "$CHECK_ONLY" -eq 1 ]; then
    missing=1
  else
    log "installing rustup (stable toolchain, default profile)"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
    # shellcheck source=/dev/null
    . "$HOME/.cargo/env"
  fi
else
  log "ok      rustup"
fi

require_system git "install git from your package manager"
require_system curl "install curl from your package manager"
require_system cc "install a C toolchain (for example build-essential on Debian or Ubuntu, Xcode CLT on macOS)"
require_system chromedriver "install a chromedriver matching your Chrome major version and put it on PATH (used by browser tests)"

if command -v rustup >/dev/null 2>&1; then
  installed_targets=$(rustup target list --installed)
  for target in wasm32-unknown-unknown $EXTRA_TARGETS; do
    if printf '%s\n' "$installed_targets" | grep -qx "$target"; then
      log "ok      target $target"
    else
      log "missing target $target"
      if [ "$CHECK_ONLY" -eq 0 ]; then
        rustup target add "$target"
      else
        missing=1
      fi
    fi
  done

  for component in rustfmt clippy rust-src; do
    if rustup component list --installed | grep -q "^$component"; then
      log "ok      component $component"
    else
      log "missing component $component"
      if [ "$CHECK_ONLY" -eq 0 ]; then
        rustup component add "$component"
      else
        missing=1
      fi
    fi
  done
fi

for entry in $CARGO_TOOLS; do
  bin="${entry%%:*}"
  crate="${entry#*:}"
  if command -v "$bin" >/dev/null 2>&1; then
    log "ok      $bin"
  elif [ "$CHECK_ONLY" -eq 0 ]; then
    log "installing $crate (cargo install --locked)"
    cargo install --locked "$crate"
  else
    log "missing $bin (cargo install --locked $crate)"
    missing=1
  fi
done

if [ "$CHECK_ONLY" -eq 0 ]; then
  scripts/install-hooks.sh
  log "done: all prerequisites are installed"
elif [ "$missing" -ne 0 ]; then
  log "some prerequisites are missing; run scripts/install-dev-tools.sh to install them"
  exit 1
else
  log "all prerequisites are present"
fi
