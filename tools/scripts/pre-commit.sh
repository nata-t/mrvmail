#!/usr/bin/env bash
# Runs the fast quality gates on what is about to be committed.
# `just setup` links this into .git/hooks/pre-commit. Skip once with --no-verify.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

staged=$(git diff --cached --name-only --diff-filter=ACMR)
[ -z "$staged" ] && exit 0

# Git hooks don't load the shell profile; use the Node version in .nvmrc if nvm is there.
if [ -s "$HOME/.nvm/nvm.sh" ]; then
  # shellcheck source=/dev/null
  . "$HOME/.nvm/nvm.sh" && nvm use --silent >/dev/null || true
fi

if grep -qE '\.rs$|(^|/)Cargo\.(toml|lock)$|(^|/)clippy\.toml$' <<<"$staged"; then
  echo "pre-commit: cargo fmt and clippy"
  cargo fmt --all --check
  cargo clippy --workspace --all-targets --quiet -- -D warnings
fi

web=$(grep -E '^apps/desktop/[^/].*\.(ts|tsx|js)$' <<<"$staged" | grep -v '^apps/desktop/src-tauri/' | sed 's|^apps/desktop/||' || true)
if [ -n "$web" ]; then
  echo "pre-commit: eslint, prettier and tsc"
  # shellcheck disable=SC2086 # one argument per file
  (cd apps/desktop && pnpm exec eslint --max-warnings 0 $web && pnpm exec prettier --check $web && pnpm typecheck)
fi

echo "pre-commit: file sizes"
just sizes
