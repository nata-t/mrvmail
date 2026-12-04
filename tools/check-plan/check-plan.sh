#!/usr/bin/env bash
# Checks the plan's structure (plan/foundations/04-tooling-and-ci.md, "Plan checks"):
#   1. every phase file has every section of plan/foundations/11-phase-template.md;
#   2. every TB/... path exists in the Thunderbird checkout (../thunderbird-desktop,
#      or MRV_TB_DIR);
#   3. every surface ID a phase uses is listed in plan/foundations/12-design-surfaces.md;
#   4. every surface ID in design/references/catalog.md (section headings and
#      coverage rows) is listed there too.
# Usage: check-plan.sh [phase files...]   (default: all of plan/phases/)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tb_dir=${MRV_TB_DIR:-../thunderbird-desktop}
headings=(
  "## Goal and visible result" "## Pre-phase checklist" "## Thunderbird reference files"
  "## Notion Mail design reference" "## Data model changes" "## Sub-phases and steps"
  "## Learning site pages" "## How to test" "## Done criteria" "## Post-phase checklist"
)
known_surfaces=$(grep -oE '^\| `[a-z0-9-]+`' plan/foundations/12-design-surfaces.md | tr -d '|` ')

files=("$@")
[ ${#files[@]} -eq 0 ] && files=(plan/phases/*.md)
[ -d "$tb_dir" ] || { echo "Thunderbird checkout not found at $tb_dir (set MRV_TB_DIR)"; exit 1; }

problems=0
report() { echo "$1: $2"; problems=$((problems + 1)); }

check_headings() {
  for heading in "${headings[@]}"; do
    grep -qxF "$heading" "$1" || report "$1" "missing section '$heading'"
  done
}

check_tb_paths() {
  local ref rel base
  for ref in $(grep -oE 'TB/[A-Za-z0-9_./{},*-]+' "$1" | sort -u); do
    rel=${ref#TB/}
    rel=${rel%"${rel##*[!.,)]}"}   # drop trailing . , ) from the sentence
    base=${rel%%[*{]*}             # globs and {a,b} are checked up to the pattern
    [ -e "$tb_dir/$base" ] || report "$1" "Thunderbird path not found: $ref"
  done
}

# Surfaces come from the design reference table and from "**Design refs:**" lines.
used_surfaces() {
  awk '/^## /{in_section = ($0 == "## Notion Mail design reference")} in_section' "$1" |
    grep -oE '^\| `[a-z0-9-]+`' | tr -d '|` ' || true
  # Only what follows the marker: earlier code spans on the line are paths, not surfaces.
  grep -oE '\*\*Design refs:\*\*.*' "$1" | grep -oE '`[a-z0-9-]+`' | tr -d '`' || true
}

check_surfaces() {
  local surface
  for surface in $(used_surfaces "$1" | sort -u); do
    grep -qxF "$surface" <<<"$known_surfaces" || report "$1" "unknown design surface '$surface'"
  done
}

# Catalogue surfaces: "## <id>" headings after "# Surfaces", and coverage rows.
catalog_surfaces() {
  awk '/^# /{in_surfaces = ($0 == "# Surfaces")} in_surfaces && /^## /{print $2}' "$1"
  awk '/^## /{in_coverage = ($0 == "## Coverage")} in_coverage' "$1" |
    grep -oE '^\| `[a-z0-9-]+`' | tr -d '|` ' || true
}

check_catalog() {
  local surface
  [ -f "$1" ] || return 0
  for surface in $(catalog_surfaces "$1" | sort -u); do
    grep -qxF "$surface" <<<"$known_surfaces" || report "$1" "unknown design surface '$surface'"
  done
}

for file in "${files[@]}"; do
  check_headings "$file"
  check_tb_paths "$file"
  check_surfaces "$file"
done
check_catalog design/references/catalog.md

if [ "$problems" -gt 0 ]; then
  echo "$problems plan problem(s)"
  exit 1
fi
echo "${#files[@]} phase file(s) checked, no problems"
