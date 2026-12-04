#!/usr/bin/env bash
# Checks reference screenshot names (plan/foundations/07-design-language.md,
# "Screenshot naming"): <surface-id>__<state>__<theme>__<nn>.<ext>, where
# surface-id is listed in plan/foundations/12-design-surfaces.md and theme is
# light or dark.
# Usage: check-ref-names.sh   (checks design/references/screenshots/)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

dir=design/references/screenshots
pattern='^([a-z0-9-]+)__[a-z0-9-]+__(light|dark)__[0-9]{2}\.(png|jpg|jpeg|webp|avif)$'
known_surfaces=$(grep -oE '^\| `[a-z0-9-]+`' plan/foundations/12-design-surfaces.md | tr -d '|` ')

problems=0
# ANCHOR: name_check
for path in "$dir"/*; do
  name=$(basename "$path")
  [ "$name" = .gitkeep ] && continue
  if [[ ! $name =~ $pattern ]]; then
    echo "$dir/$name: not <surface>__<state>__<theme>__<nn>.<ext>"
    problems=$((problems + 1))
  elif ! grep -qxF "${BASH_REMATCH[1]}" <<<"$known_surfaces"; then
    echo "$dir/$name: unknown surface '${BASH_REMATCH[1]}'"
    problems=$((problems + 1))
  fi
done
# ANCHOR_END: name_check

[ "$problems" -eq 0 ] && echo "reference names: ok" && exit 0
echo "$problems problem(s)"
exit 1
