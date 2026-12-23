#!/usr/bin/env bash
# Lists every variable in .env.example and whether .env.local sets it.
# Prints names only, never values.
# Usage: check-env.sh   (exit 1 if any variable is missing)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

names=$(grep -oE '^[A-Z][A-Z0-9_]*=' .env.example | tr -d '=')
missing=0
# ANCHOR: check_env
for name in $names; do
  value=""
  if [ -f .env.local ]; then
    value=$(grep -E "^${name}=" .env.local | tail -n 1 | cut -d= -f2- || true)
  fi
  if [ -n "$value" ]; then
    echo "set      $name"
  else
    echo "missing  $name"
    missing=1
  fi
done
# ANCHOR_END: check_env
[ -f .env.local ] || echo "(.env.local does not exist; copy .env.example)"
exit "$missing"
