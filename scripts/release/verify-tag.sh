#!/usr/bin/env bash
# Checks a release tag before anything is built or published.
# Usage: scripts/release/verify-tag.sh <tag>
#   1. The tag is vMAJOR.MINOR.PATCH with an optional -prerelease part.
#   2. The workspace version in Cargo.toml is the tag without the v.
#   3. The tagged commit is on master.
#   4. CHANGELOG.md has a section for the version.
set -euo pipefail

tag="${1:?usage: verify-tag.sh <tag>}"
semver='^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z.-]+)?$'
if ! printf '%s\n' "$tag" | grep -Eq "$semver"; then
  echo "error: tag '$tag' is not vMAJOR.MINOR.PATCH with an optional -prerelease part" >&2
  exit 1
fi
version="${tag#v}"

cargo_version="$(awk -F'"' '/^\[workspace\.package\]/{f=1; next} /^\[/{f=0} f && /^version = /{print $2; exit}' Cargo.toml)"
if [ "$cargo_version" != "$version" ]; then
  echo "error: Cargo.toml [workspace.package] version is '$cargo_version', but the tag is '$version'" >&2
  exit 1
fi

if ! git ls-remote --exit-code --heads origin master >/dev/null 2>&1; then
  echo "error: branch 'master' does not exist on origin; the release gate needs it" >&2
  exit 1
fi
git fetch --no-tags --quiet origin "+refs/heads/master:refs/remotes/origin/master"
if ! git merge-base --is-ancestor HEAD origin/master; then
  echo "error: $tag points to a commit that is not on master" >&2
  exit 1
fi

if ! grep -Fq "## [$version]" CHANGELOG.md; then
  echo "error: CHANGELOG.md has no section '## [$version]'" >&2
  exit 1
fi

echo "ok: $tag is version $version, on master, with a changelog section"
