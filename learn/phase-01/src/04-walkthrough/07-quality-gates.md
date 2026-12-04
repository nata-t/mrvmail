# Quality gates

**In one sentence:** the project rules are checked by tools, so breaking one
fails the build instead of waiting for a reviewer.

**Where it lives:** `apps/desktop/eslint.config.js` · `clippy.toml` ·
`tools/check-file-sizes/` · `tools/scripts/pre-commit.sh` · `.github/workflows/ci.yml`

## The idea

The rules ask for small files (200 lines), small functions (40 lines,
components 100), few parameters and shallow nesting. They also forbid dumping
folders and reaching into another feature's files. Each is enforced twice:
quickly before every commit, and fully in `just ci` and CI.

- **ESLint** carries the TypeScript limits and the import boundaries: a feature
  may import another feature only through its `index.ts`, and `shared/` never
  imports a feature.
- **Clippy** carries the Rust limits, with pedantic lints on and `unwrap()`
  denied outside tests.
- **`check-file-sizes`** counts real code lines in both languages, so a file
  can't hide behind blank lines.
- **The pre-commit hook** runs the checks for whatever is staged.

## The code

**File:** `clippy.toml`

```toml
{{#include ../../../../clippy.toml}}
```

**What it does:** sets the function length, argument count and complexity
limits clippy enforces.

**File:** `tools/check-file-sizes/src/count.rs`

```rust
{{#include ../../../../tools/check-file-sizes/src/count.rs:count_code_lines}}
```

**What it does:** counts lines that hold code.

**Why it's written this way:** blank lines and comments don't count against
the limit, so nobody is pushed to delete a useful comment. A leading `#`
counts as code, because in Rust it starts an attribute.

## Try it

```bash
just lint && just sizes
```

Then add a 250-line file under `apps/desktop/src/features/` and run them again.
