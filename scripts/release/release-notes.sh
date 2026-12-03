#!/usr/bin/env bash
# Prints the CHANGELOG.md section for one version, for the GitHub release body.
# Usage: scripts/release/release-notes.sh <version> > notes.md
# Fails when the section is missing or empty, so a release never ships without notes.
set -euo pipefail

version="${1:?usage: release-notes.sh <version>}"
notes="$(awk -v heading="## [$version]" '
  index($0, heading) == 1 { found = 1; next }
  /^## \[/ { if (found) exit }
  found
' CHANGELOG.md)"

if [ -z "$(printf '%s' "$notes" | tr -d '[:space:]')" ]; then
  echo "error: CHANGELOG.md has no notes for version $version" >&2
  exit 1
fi
printf '%s\n' "$notes"
