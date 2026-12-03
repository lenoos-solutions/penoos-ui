#!/usr/bin/env bash
# Builds the todo example for the browser into dist/: the wasm bundle and the loader script.
# Usage: build.sh [--debug]
#   default   release build, stripped (small, no symbols)
#   --debug   dev build with DWARF kept, for debugging in the browser (see docs/guides/debugging.md)
# Needs: the wasm32-unknown-unknown target and wasm-bindgen-cli (see scripts/install-dev-tools.sh).
set -euo pipefail

mode="${1:-release}"
case "$mode" in
  release|--release) profile="release"; keep_debug="" ;;
  --debug|debug) profile="debug"; keep_debug="--keep-debug" ;;
  *) echo "usage: build.sh [--debug]" >&2; exit 2 ;;
esac

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
dist="$here/dist"

cd "$root"
if [ "$profile" = "release" ]; then
  cargo build -p penoos-ui-todo-ssr-hydrate --lib --target wasm32-unknown-unknown --release
else
  cargo build -p penoos-ui-todo-ssr-hydrate --lib --target wasm32-unknown-unknown
fi

rm -rf "$dist"
mkdir -p "$dist/pkg"
wasm-bindgen --target web --no-typescript $keep_debug --out-dir "$dist/pkg" \
    "target/wasm32-unknown-unknown/$profile/penoos_ui_todo_ssr_hydrate.wasm"
cp "$here/static/init.js" "$dist/init.js"
echo "built $dist"
