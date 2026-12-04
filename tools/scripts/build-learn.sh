#!/usr/bin/env bash
# Builds the learning sites into learn/site/ (plan/foundations/08-learning-sites.md).
# Usage: build-learn.sh          the hub, then every phase site
#        build-learn.sh 01       one phase site only (the hub is left as it is)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

# --dest-dir is relative to the current folder (the repo root), not to the book.
build_phase() {
  local book=$1
  mdbook build "$book" --dest-dir "learn/site/$(basename "$book")"
}

if [ $# -eq 1 ]; then
  book=$(printf 'learn/phase-%02d' "$((10#$1))")
  [ -d "$book" ] || { echo "no learning site at $book"; exit 1; }
  tools/scripts/check-learn-anchors.sh "$book"
  build_phase "$book"
  exit 0
fi

tools/scripts/check-learn-anchors.sh
# mdBook empties its output folder first, so the hub (learn/site/) goes before the phases.
mdbook build learn/hub
for book in learn/phase-*; do
  build_phase "$book"
done
