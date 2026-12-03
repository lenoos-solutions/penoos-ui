#!/usr/bin/env bash
# Builds the component gallery for the browser into dist/: the wasm bundle, the loader script,
# the page, the stylesheets, and the sample images.
# Usage: build.sh [--debug]
#   default   release build, stripped (small, no symbols)
#   --debug   dev build with DWARF kept, for debugging in the browser
# Needs: the wasm32-unknown-unknown target and wasm-bindgen-cli at the version in Cargo.lock.
# Serve the result with: python3 -m http.server --directory dist 8081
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
  cargo build -p penoos-ui-component-gallery --lib --target wasm32-unknown-unknown --release
else
  cargo build -p penoos-ui-component-gallery --lib --target wasm32-unknown-unknown
fi

rm -rf "$dist"
mkdir -p "$dist/pkg" "$dist/styles" "$dist/images"
wasm-bindgen --target web --no-typescript $keep_debug --out-dir "$dist/pkg" \
    "target/wasm32-unknown-unknown/$profile/penoos_ui_component_gallery.wasm"

cp "$here/static/index.html" "$here/static/init.js" "$dist/"
cp "$here/static/gallery.css" "$dist/styles/"
cp "$here/static/images/sample.svg" "$dist/images/"
cp "crates/ui/penoos-ui-components/css/components.css" "$dist/styles/"
tokens_dir="$(mktemp -d)"
cargo run -q -p penoos-ui-cli --bin penoos -- tokens --out "$tokens_dir" >/dev/null
cp "$tokens_dir/tokens.css" "$dist/styles/"
rm -rf "$tokens_dir"
echo "built $dist"
