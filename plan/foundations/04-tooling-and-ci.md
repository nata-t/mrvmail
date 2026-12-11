# Tooling and CI

Versions: use the current stable release of each tool when Phase 1 starts. Pin
them in `rust-toolchain.toml`, `package.json` (`packageManager`, `engines`) and
the lockfiles, and record them in `plan/decisions/0002-toolchain-versions.md`.

## Toolchain

| Area | Choice | Why |
|---|---|---|
| Rust | stable, pinned in `rust-toolchain.toml` with `rustfmt`, `clippy` | |
| Node | current LTS, pinned in `.nvmrc` | |
| Package manager | `pnpm` workspaces | Fast; strict about dependencies |
| Task runner | `just` (`justfile` at the root) | One place for Rust and JS commands |
| Desktop shell | Tauri 2 | Small binaries, Rust backend |
| UI | React + TypeScript (strict) + Vite | |
| Styling | Tailwind CSS (the version shadcn targets) + CSS variables | Required by shadcn |
| Components | **shadcn/ui** (Radix primitives), heavily customized | User requirement |
| Server data | TanStack Query | Caching, invalidation by events |
| UI state | Zustand (feature-local stores) | Small and explicit |
| Lists | TanStack Virtual | Virtualized message lists |
| Editor | TipTap (ProseMirror) | Rich-text composer |
| Forms | react-hook-form + zod | |
| Command palette | `cmdk` (through the shadcn Command component) | |
| Toasts | `sonner` (through shadcn) | |
| IPC types | `specta` + `tauri-specta` | TypeScript types generated from Rust |
| Async Rust | `tokio` | |
| SQLite | `rusqlite` (feature `bundled`, FTS5 on) + `rusqlite_migration` | One known SQLite build everywhere |
| Logging | `tracing`, `tracing-subscriber`, `tracing-appender` | |
| Errors | `thiserror` (libraries), `anyhow` (binaries only) | |
| Learning sites | `mdbook` | Static output that opens from a folder; `{{#include}}` pulls in real code |

Each later phase adds its own crates, for example `mail-parser`, `mail-builder`,
`ammonia`, `lettre`, `keyring`, `oauth2`, `hickory-resolver` and `reqwest`. The
phase names them and records the choice.

## `justfile` commands (created in Phase 1.1, grown later)

| Command | What it does |
|---|---|
| `just setup` | Installs pnpm dependencies, fetches Rust crates, installs `mdbook` and `cargo-nextest` if missing |
| `just dev` | Runs the Tauri app in development mode |
| `just dev-web` | Runs the React app in the browser with `MockTransport` |
| `just test` | `cargo nextest run --workspace` + `pnpm -r test` |
| `just test-rust` / `just test-web` | One side only |
| `just e2e` | Playwright tests (browser mode), then `just e2e-visual` |
| `just e2e-visual` | Visual baselines in Playwright's Docker image, the same pixels on every machine (`--update-snapshots` rewrites them) |
| `just lint` | `cargo clippy -D warnings`, `cargo fmt --check`, `eslint`, `prettier --check`, `tsc --noEmit` |
| `just sizes` | `tools/check-file-sizes` (line limits from the rules) |
| `just bindings` | Regenerates `bindings.ts` from Rust (also runs in `just dev`) |
| `just learn` | Builds every learning site into `learn/site/` |
| `just learn-phase N` | Builds one phase site |
| `just bench` | Runs `mrv-bench` and writes the report |
| `just check-plan` | Checks plan structure and Thunderbird paths |
| `just design-refs N` | `design.py refs N`: the references to use for a phase (added in 2.1) |
| `just bindings-fresh` | `just bindings`, then fails if `bindings.ts` changed |
| `just ci` | Everything CI runs, in order, then `check-plan` (local only: CI has no Thunderbird checkout) |

**Recipes added by later phases.** Each phase's steps create these.

| Phase | Recipes |
|---|---|
| 4 | `e2e-desktop` (WebdriverIO + tauri-driver), `bench-prepare` |
| 6–8 | `dovecot-up`, `dovecot-down`, `check-env`, `smoke-live` |
| 27 | `fuzz`, `fuzz-report`, `audit` |
| 30 | `bench-ui`, `bench-report`, `flamegraph`, `dev-profile` |
| 32 | `bundle`, `flatpak`, `release-smoke`, `release-prepare` |
| 33 | `fake-nntp` |
| 34 | `plugin-pack` |
| 36, 38, 39 | `eval-summaries`, `eval-search`, `eval-chat` |

## Quality gates (Phase 1.4)

**TypeScript (`apps/desktop/eslint.config.js`)**

- `typescript-eslint` strict type-checked preset.
- `max-lines`: 200, skipping blank lines and comments. Test files get 300.
- `max-lines-per-function`: 40. A separate rule caps component bodies at 100.
- `complexity`: 10, `max-depth`: 3, `max-params`: 4.
- `eslint-plugin-boundaries` with element types `app`, `feature`, `shared`,
  enforcing the rules in [03-repo-layout.md](03-repo-layout.md#import-boundaries-lint-enforced-from-phase-14).
- `no-restricted-imports` blocks deep imports into another feature and the
  forbidden `shared/utils|components|hooks|lib` paths.
- `react-hooks`, `jsx-a11y` (recommended).
- Design rules (custom rules in `apps/desktop/eslint-rules/`, Phase 2.3.4–2.3.5):
  - `no-raw-design-values` blocks hex colors and arbitrary Tailwind values in
    features;
  - `require-design-ref` requires the `// design-ref:` provenance line in UI
    `.tsx` files;
  - `no-restricted-imports` blocks third-party icon packages (`lucide-react`,
    `react-icons`, …) outside `shared/design-system/icons/`.
- `check_work.py` and the edit hook enforce the same design rules, plus the
  "signs of unreferenced UI" list, before lint exists.
- Prettier for formatting.

**Rust (`clippy.toml` + workspace lints in `Cargo.toml`)**

- `clippy.toml`:
  `too-many-lines-threshold = 40`,
  `too-many-arguments-threshold = 4`,
  `cognitive-complexity-threshold = 10`.
- `[workspace.lints.clippy]`:
  `too_many_lines = "deny"`, `cognitive_complexity = "deny"`, `unwrap_used = "deny"`,
  `expect_used = "deny"`, `pedantic = { level = "warn", priority = -1 }`.
  Tests are allowed `unwrap_used` through `#[cfg_attr(test, allow(...))]` at the
  crate root.
- `rustfmt` with defaults (`style_edition = "2024"`). `imports_granularity` is
  nightly-only, so it is not used.

**File sizes (`tools/check-file-sizes`)**

- A small Rust binary.
- It walks `apps/` and `crates/` and counts non-blank, non-comment lines.
- Limits: 200 for source files and 300 for test files.
- It reads an explicit skip list from `tools/check-file-sizes/allowlist.txt`
  (generated files only).

**Plan checks (`tools/check-plan`)**

- Every `plan/phases/*.md` contains every section of the phase template.
- Every `TB/...` path in the plan exists in `../thunderbird-desktop`.
- Every design surface ID used in a phase exists in
  [12-design-surfaces.md](12-design-surfaces.md).

## CI (GitHub Actions, `.github/workflows/ci.yml`)

Runs on every push and PR. Until a remote exists, `just ci` runs the same steps
locally.

| Job | Runs on | Steps |
|---|---|---|
| `lint` | ubuntu-latest | install, `just lint`, `just sizes` |
| `rust-tests` | ubuntu-latest | `cargo nextest run --workspace`, upload JUnit |
| `web-tests` | ubuntu-latest | `pnpm -r test`, `just e2e` (Playwright, browser mode), upload traces on failure |
| `integration` | ubuntu-latest + services | Docker Dovecot, Stalwart and GreenMail; `cargo nextest run --profile integration` (added in phase 8) |
| `bindings-fresh` | ubuntu-latest | `just bindings`, then `git diff --exit-code` |
| `learn` | ubuntu-latest | `just learn`, upload `learn/site` as an artifact |
| `bench` | ubuntu-latest (nightly schedule) | `just bench`, compare with the stored baseline, fail on >10% regression (added in phase 30) |
| `audit` | ubuntu-latest (weekly) | `cargo deny check` (`deny.toml`), `pnpm audit` (added in phase 27, `.github/workflows/audit.yml`) |
| `fuzz` | ubuntu-latest (nightly) | `cargo-fuzz` on a nightly toolchain, 5 minutes per target. Crashing inputs are replayed as regression tests on stable (phase 27, `.github/workflows/fuzz.yml`) |
| `eval` | inside `rust-tests` | `just eval-search` and the frozen-retrieval part of `eval-chat`, using frozen vectors, plus `eval-summaries --provider fake` (phases 36–39) |

Linux build dependencies for Tauri (WebKitGTK and friends) are installed in a
reusable step `./.github/actions/setup-linux-deps`.

## Local development data

- `MRV_DATA_DIR=./.devdata just dev` keeps development data inside the repo
  (`.devdata/` is gitignored).
- `mrv-cli` commands take `--data-dir` too.
- `.env.local` (gitignored) holds OAuth client IDs for development and the
  credentials of test accounts. `.env.example` lists the variable names.
