#!/usr/bin/env bash
# Builds the todo example for the browser into dist/: the wasm bundle and the loader script.
# Needs: the wasm32-unknown-unknown target and wasm-bindgen-cli (see scripts/install-dev-tools.sh).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
dist="$here/dist"

cd "$root"
cargo build -p penoos-todo-ssr-hydrate --lib --target wasm32-unknown-unknown --release

rm -rf "$dist"
mkdir -p "$dist/pkg"
wasm-bindgen --target web --no-typescript --out-dir "$dist/pkg" \
    target/wasm32-unknown-unknown/release/penoos_todo_ssr_hydrate.wasm
cp "$here/static/init.js" "$dist/init.js"
echo "built $dist"
