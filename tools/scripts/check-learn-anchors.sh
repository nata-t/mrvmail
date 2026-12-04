#!/usr/bin/env bash
# Fails if a learning-site page includes a file or an anchor that doesn't exist.
# mdBook would otherwise render an empty code block without complaint.
# Usage: check-learn-anchors.sh [book folder ...]   (default: every book in learn/)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

books=("$@")
[ ${#books[@]} -eq 0 ] && books=(learn/hub learn/phase-*)

problems=0
while IFS= read -r -d '' page; do
  dir=$(dirname "$page")
  # Each match looks like {{#include ../../path/to/file.rs:anchor_name}}
  while IFS= read -r include; do
    target=${include#\{\{#include }
    target=${target%\}\}}
    file=${target%%:*}
    anchor=""
    [[ $target == *:* ]] && anchor=${target#*:}
    if [ ! -f "$dir/$file" ]; then
      echo "$page: included file not found: $file"
      problems=$((problems + 1))
    elif [ -n "$anchor" ] && ! grep -q "ANCHOR: $anchor\b" "$dir/$file"; then
      echo "$page: anchor '$anchor' not found in $file"
      problems=$((problems + 1))
    fi
  done < <(grep -oE '\{\{#include [^}]+\}\}' "$page" || true)
done < <(find "${books[@]}" -name '*.md' -path '*/src/*' -print0)

if [ "$problems" -gt 0 ]; then
  echo "$problems broken include(s)"
  exit 1
fi
