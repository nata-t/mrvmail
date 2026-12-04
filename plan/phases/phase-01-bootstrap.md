# Phase 1: Project bootstrap and core handshake

> Part A: Foundations · Previous: none · Next: [Phase 2](phase-02-design-language.md)

## Goal and visible result

**Goal:** Set up the monorepo, the toolchain, quality gates, CI and the
learning-site tooling. Prove the full path from React through Tauri to `mrv-core`
to SQLite and back.

**Visible result:**

1. Run `just dev`. The mrvmail window opens with a **Core status** card filled by
   the Rust core: core version, data folder, schema version and database size.
2. `mrv info` prints the same values in a terminal.
3. Open `learn/site/index.html` from the file manager to see the learning hub,
   which links to the Phase 1 site.

## Pre-phase checklist

- [x] Rust (rustup), Node LTS, pnpm and `just` are installed. Linux Tauri dependencies are installed (`webkit2gtk-4.1`, `libayatana-appindicator3`, `librsvg2`, and the rest from the Tauri prerequisites page).
- [x] `../thunderbird-desktop` exists (the Thunderbird checkout used as reference).
- [x] **User decision:** the project license. If Thunderbird code will be ported closely, MPL-2.0 is the simplest. Record the answer in `plan/decisions/0011-license.md`.
- [x] **User decision:** the app identifier, for example `app.mrvmail.desktop`. It is hard to change after the first release. Answered: `app.mrvmail.desktop`.
- [x] Read [01-rules-for-agents.md](../foundations/01-rules-for-agents.md), [02-architecture.md](../foundations/02-architecture.md), [03-repo-layout.md](../foundations/03-repo-layout.md), [04-tooling-and-ci.md](../foundations/04-tooling-and-ci.md) and [08-learning-sites.md](../foundations/08-learning-sites.md).
- [x] Read every file in "Thunderbird reference files" below.

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/db/panorama/src/DatabaseCore.cpp` | How the database is opened and created: `PRAGMA journal_mode=WAL`, `cache_size`, `PRAGMA optimize` on shutdown, creating the schema on first run | **Copy** the pragmas and the first-run creation flow |
| `TB/mailnews/db/panorama/docs/index.md` | Why one global database instead of per-folder files | **Copy** the reasoning into decision 0003 |
| `TB/mailnews/base/src/nsMailDirProvider.cpp` | Where Thunderbird keeps profile data, and how the directory is resolved | **Simplify**: use Tauri `app_data_dir` with an `MRV_DATA_DIR` override |
| `TB/docs/adr/` | Thunderbird's decision-record practice | **Copy** the habit into `plan/decisions/` |
| `TB/AGENTS.md` | How Thunderbird instructs coding agents | **Copy** the idea of a short root `AGENTS.md` that points to the real rules |
| `TB/eslint.config.mjs` | Lint rules Thunderbird enforces | **Simplify**: take ideas only; our rules are in 04-tooling-and-ci |
| `TB/mail/components/storybook/` | Component preview setup | **Skip** for now; it informs Phase 2's Design Preview |

**Thunderbird tests to port:** None.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `app-frame` | 1.3.7 | Use only the window background and outer padding. The full design arrives in Phase 2 |

Phase 1 UI is one status card made from shadcn's default `Card` plus our early
tokens. Matching it pixel for pixel happens in Phase 2.

## Data model changes

`crates/mrv-store/migrations/0101_app_meta.sql`:

```sql
CREATE TABLE app_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
```

The rows `created_at` and `core_version_at_create` are inserted on first open.

## Sub-phases and steps

### 1.1 Repository and toolchain

**Outcome:** An empty but well-formed monorepo with pinned tools and the
`just` command list.

- [x] **1.1.1 Initialize git and the base files.**
  - Run `git init` in `mrvmail/`.
  - Extend the existing `.gitignore` (it already ignores `COMMANDS.md`, the
    personal command cheat sheet, and `__pycache__/`; keep those lines). Add
    `target/`, `node_modules/`, `dist/`, `.devdata/`, `learn/site/`,
    `.env.local`, `bench/results/`, `*.log`.
  - Create `.editorconfig`: 2 spaces for TS/JSON/MD, 4 for Rust, LF line endings.
  - Create `README.md` with the project's one-line description and "See
    `plan/README.md`".
  - Create the `LICENSE` file with the MPL-2.0 text (decision 0011).

  **Check:** `git status` shows only these files.
- [x] **1.1.2 Create `AGENTS.md` and `CLAUDE.md`** at the root.
  - Already done when the plan was written; confirm both exist.
  - `AGENTS.md` points to `plan/foundations/01-rules-for-agents.md` and `plan/README.md`.

  **Check:** both files exist and their links resolve.
- [x] **1.1.3 Pin the Rust toolchain and set up the workspace.**
  - `rust-toolchain.toml`: current stable, components `rustfmt` and `clippy`.
  - Root `Cargo.toml`:
    - `[workspace] members = []`, `resolver = "3"`. Cargo rejects a member
      pattern that matches no crate, so each step adds its member when it
      creates it: `apps/desktop/src-tauri` (1.2.1), `crates/*` (1.3.1),
      `tools/check-file-sizes` (1.4.4)
    - `[workspace.package]` (edition, license, rust-version)
    - `[workspace.lints]` from 04-tooling-and-ci
  - `rustfmt.toml` (`edition` and `style_edition` 2024; `imports_granularity`
    is nightly-only, so it is left out).
  - `clippy.toml` with the thresholds.

  **Check:** `cargo metadata --no-deps` succeeds.
- [x] **1.1.4 Pin Node and pnpm.**
  - `.nvmrc` holds the LTS version.
  - Root `package.json`: `"private": true`, `"packageManager": "pnpm@<version>"`,
    and `engines`.
  - `pnpm-workspace.yaml` lists `apps/*` and `learn`.

  **Check:** `pnpm install` succeeds with no packages yet.
- [x] **1.1.5 Create the `justfile`.**
  - Recipes: `setup`, `dev`, `dev-web`, `test`, `test-rust`, `test-web`, `lint`,
    `sizes`, `bindings`, `learn`, `learn-phase`, `check-plan`, `ci`, as listed in
    04-tooling-and-ci.
  - Recipes whose tools don't exist yet print "added in step X" and exit 0.

  **Check:** `just --list` shows every recipe.
- [x] **1.1.6 Write decision records 0001–0008 in full** from the log in
  `plan/decisions/README.md`, plus 0011 (license).

  **Check:** `ls plan/decisions/` shows the files.
- [x] **1.1.7 First commit.** `chore: initialize repository and toolchain`.

### 1.2 Tauri and React app

**Outcome:** The desktop app runs and shows a placeholder screen, both in Tauri
and in the browser.

- [x] **1.2.1 Scaffold the app.**
  - Run `pnpm create tauri-app` with the React + TypeScript + pnpm template into
    `apps/desktop`.
  - In `apps/desktop/src-tauri/tauri.conf.json`, set `productName` to "mrvmail"
    and `identifier` to `app.mrvmail.desktop` (the user's choice).
  - Set the window title to "mrvmail", the size to 1280×800 and the minimum size
    to 900×600.

  **Check:** `just dev` opens the template window.
- [x] **1.2.2 Reshape `src/` to the standard layout.**
  - Delete the template components.
  - Create:
    - `src/main.tsx` (mount only)
    - `src/app/app.tsx`, `src/app/providers.tsx`, `src/app/index.ts`
    - empty `src/features/` and `src/shared/` (each with a `.gitkeep`)

  **Check:** the app renders "mrvmail" text.
- [x] **1.2.3 Turn on TypeScript strict mode and path aliases.**
  - `tsconfig.json`: `"strict": true`, `"noUncheckedIndexedAccess": true`,
    `"exactOptionalPropertyTypes": true`.
  - Alias `@/*` → `src/*` in both `tsconfig.json` and `vite.config.ts`.

  **Check:** `pnpm -C apps/desktop exec tsc --noEmit`.
- [x] **1.2.4 Install Tailwind and shadcn.**
  - Install Tailwind in the version shadcn's current docs target.
  - Run `pnpm dlx shadcn@latest init -t vite -b radix -p nova` in `apps/desktop`,
    with the theme CSS at `src/shared/design-system/theme.css`. Remove what the
    preset adds that the rules forbid: `lucide-react` (Notion Icons only) and the
    Geist font (the font is decided in 2.2.4).
  - Edit `components.json` so that `aliases.ui` = `@/shared/design-system/primitives`,
    `aliases.utils` = `@/shared/design-system/cn`, and
    `aliases.components` = `@/shared/design-system`.
  - Add only `card` and `button` for now: `pnpm dlx shadcn@latest add card button`.
  - Create `src/shared/design-system/index.ts` exporting `Card` and `Button`.

  **Check:** a `Card` renders in the app.
- [x] **1.2.5 Add browser mode.**
  - Add a `vite.config.ts` mode `web` that sets
    `import.meta.env.VITE_TRANSPORT = "mock"`.
  - Recipe `just dev-web` runs `pnpm -C apps/desktop vite --mode web`.

  **Check:** `just dev-web` serves the app at `http://localhost:1420`.
- [x] **1.2.6 Commit.** `feat(desktop): scaffold tauri react app`.

### 1.3 The `mrv-core` workspace and the first command

**Outcome:** React calls `core_info` through generated bindings. Rust opens
SQLite, runs migration `0101_app_meta.sql`, and returns `CoreInfo`.

- [x] **1.3.1 Create `crates/mrv-types`.**
  - `src/lib.rs` re-exports only.
  - `src/ids.rs`: newtypes `AccountId`, `FolderId`, `MessageId`, `ThreadId`,
    `JobId`, each `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize,
    Deserialize, specta::Type)] pub struct X(pub i64);`. Use a small
    `macro_rules! id_type` so each ID is one line.
  - `src/version.rs`: `pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");`.

  **Check:** `cargo nextest run -p mrv-types` (a test that IDs serialize as plain
  numbers).
- [x] **1.3.2 Create `crates/mrv-store` and open the database.**
  - `src/db/open.rs`: `pub fn open_database(path: &Path) -> Result<Connection, StoreError>`.
    It applies the pragmas from 06-data-model: WAL, `synchronous=NORMAL`,
    `foreign_keys=ON`, `cache_size=-200000`, `temp_store=MEMORY`.
  - Mark it with `// ANCHOR: open_database` for the learning site.
  - `src/error.rs`: `StoreError` (thiserror).
  - Dependencies: `rusqlite` (features `bundled`), `thiserror`.

  **Check:** a test opens a temp file and asserts `PRAGMA journal_mode` returns `wal`.
- [x] **1.3.3 Add migrations.**
  - `crates/mrv-store/migrations/0101_app_meta.sql` (DDL above).
  - `src/db/migrate.rs`: `pub fn migrate(conn: &mut Connection) -> Result<u32, StoreError>`
    uses `rusqlite_migration` with `include_str!` for each file, and returns the
    schema version.
  - `src/db/meta.rs`: `ensure_created_meta(conn, core_version)` inserts
    `created_at` and `core_version_at_create` if missing.
  - `src/store.rs`: `pub struct Store { path, conn: Mutex<Connection> }` with
    `Store::open(path)` (open, then migrate, then ensure meta),
    `schema_version()`, `file_size_bytes()` and `close()`, which runs
    `PRAGMA optimize`.

  The writer actor and read pool come in Phase 4.1. Leave
  `// TODO(phase-4.1.2): writer actor`.

  **Check:** tests that migration is idempotent and the version is 1.
- [x] **1.3.4 Create `crates/mrv-core`.**
  - `src/config.rs`: `CoreConfig { data_dir: PathBuf }`, with
    `CoreConfig::from_env_or(default: PathBuf)` that honors `MRV_DATA_DIR`.
  - `src/info.rs`: `#[derive(Serialize, specta::Type)] pub struct CoreInfo { version: String, data_dir: String, schema_version: u32, db_size_bytes: u64 }`.
  - `src/events.rs`: `pub enum CoreEvent { Started }` plus a `broadcast` channel
    wrapper `EventBus`.
  - `src/core.rs`: `Core::open(config)` creates `data_dir`, opens
    `mrvmail.sqlite` through `Store::open`, and emits `Started`. It also has
    `Core::info()` and `Core::shutdown()`.
  - `src/logging.rs`: `init_logging(data_dir)` writes rotating `logs/mrvmail.log`
    with `tracing-appender`, plus stderr in debug builds.

  **Check:** an integration test `crates/mrv-core/tests/open_core.rs` opens a
  temp data dir and checks `info()`.
- [x] **1.3.5 Create `crates/mrv-testkit` and `crates/mrv-cli`.**
  - `mrv-testkit/src/data_dir.rs`: `TempDataDir` (wraps `tempfile::TempDir`,
    with `.path()` and `.config()`). Make the 1.3.4 test use it.
  - `mrv-cli/src/main.rs`: a `clap` app named `mrv` with `--data-dir`.
  - `mrv-cli/src/commands/info.rs`: prints `CoreInfo` as aligned text, or as JSON
    with `--json`.

  **Check:** `cargo run -p mrv-cli -- info --data-dir .devdata` prints version 0.1.0 and schema 1.
- [x] **1.3.6 Wire Tauri to the core.**
  - `src-tauri/src/core_state.rs`: `CoreState(Arc<Core>)`. In the Tauri `setup`,
    open the core with `app_data_dir()` (or `MRV_DATA_DIR`) and `manage` it.
  - `src-tauri/src/features/app_info/commands.rs`: `#[tauri::command] #[specta::specta] fn core_info(state) -> CoreInfo`.
  - `src-tauri/src/bindings.rs`: builds the `tauri_specta::Builder` with the
    commands (`ErrorHandlingMode::Result`, so failures arrive as a typed
    `CommandError`). `lib.rs` uses it, and in debug builds exports TypeScript to
    `../src/shared/core-client/bindings.ts`. `main.rs` only dispatches.
  - Recipe `just bindings` runs a small `--export-bindings` mode of the binary,
    so bindings can be made without opening a window.

  **Check:** `just bindings` writes `bindings.ts` containing `coreInfo`.
- [x] **1.3.7 Build the core-client and the status card.**
  - `src/shared/core-client/transport.ts`: `interface Transport { coreInfo(): Promise<CoreInfo> }`.
    It grows by one method per command.
  - `tauri-transport.ts` calls the generated `commands.coreInfo()`.
  - `mock-transport.ts` returns values built from fixtures.
  - `create-transport.ts` chooses one based on `import.meta.env.VITE_TRANSPORT`.
  - `index.ts` exports the public surface.
  - Create `src/features/app-status/` in the standard feature layout:
    - `app-status.tsx` is a `Card` with four rows (label and value).
    - `use-core-info.ts` is a TanStack Query hook.
    - `app-status.queries.ts`, `app-status.fixtures.ts`, `app-status.test.tsx`, `index.ts`.
  - Render `<AppStatus/>` from `app/app.tsx`.

  **Design refs:** `app-frame` (background and padding only).

  **Check:** `just dev` shows real values; `just dev-web` shows fixture values.
- [x] **1.3.8 Commit.** `feat(core): open database and expose core_info to the ui`.

### 1.4 Quality gates

**Outcome:** The rules in 01-rules-for-agents are enforced by tools, not just
written down.

- [x] **1.4.1 Set up ESLint and Prettier** (`apps/desktop/eslint.config.js`).
  - `typescript-eslint` strict-type-checked, `react-hooks`, `jsx-a11y`.
  - `max-lines` 200 (300 for `*.test.*`), `max-lines-per-function` 40,
    `complexity` 10, `max-depth` 3, `max-params` 4. ESLint can't tell a
    component from a helper, so `.tsx` files get the 100-line component limit.
  - ESLint 9: `eslint-plugin-jsx-a11y` 6.10 doesn't support ESLint 10 yet.
  - Prettier config in `apps/desktop/.prettierrc`.

  **Check:** `just lint` passes on the current code, and fails on a temporary
  250-line file. Delete that file afterwards.
- [x] **1.4.2 Set up feature boundaries.**
  - Add `eslint-plugin-boundaries` with elements `app` (`src/app/**`),
    `feature` (`src/features/*`, captured by name) and `shared`
    (`src/shared/*`, captured by name).
  - Rules (the v7 `boundaries/dependencies` rule; `element-types` and
    `entry-point` are deprecated): features import other features only through
    `index.ts`; `shared` never imports `feature`. Test helpers live in
    `src/test/` (element `test-support`), so feature tests never import `app/`.
  - Add `no-restricted-imports` for `@/shared/(utils|components|hooks|lib)`.
  - Exclude only `src/shared/design-system/primitives/**` from `max-lines`
    (CLI-generated files), listed explicitly.

  **Check:** a temporary deep import from one feature into another fails lint.
- [x] **1.4.3 Set up the Rust lints.**
  - Add `[lints] workspace = true` to every crate.
  - Add `#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]`
    at each crate root.

  **Check:** `cargo clippy --workspace --all-targets -- -D warnings`.
- [x] **1.4.4 Build `tools/check-file-sizes`.**
  - `src/main.rs`: argument parsing.
  - `src/count.rs`: `count_code_lines(text, lang)` skips blank lines and `//`
    and `/* */` comments. A leading `#` is code in Rust and TypeScript (an
    attribute, a private field), so it is not skipped.
  - `src/walk.rs`: walks `apps/` and `crates/`, skipping `target`,
    `node_modules` and the allowlist.
  - `src/limits.rs`: 200 for source, 300 for files named `*_tests.rs`,
    `*.test.ts(x)` or under `tests/`.
  - Exits 1 with a list of offending files.
  - `allowlist.txt` lists `apps/desktop/src/shared/core-client/bindings.ts`.

  **Check:** `just sizes`, plus unit tests for `count_code_lines`.
- [x] **1.4.5 Add the pre-commit hook.**
  - `tools/scripts/pre-commit.sh` runs `just lint` and `just sizes` on staged files.
  - `just setup` installs it into `.git/hooks/pre-commit`.

  **Check:** committing a file that breaks a rule is refused.
- [x] **1.4.6 Set up Vitest and Playwright.**
  - `apps/desktop/vitest.config.ts` (jsdom, setup file `src/test/setup.ts` with
    Testing Library matchers). Created early, in 1.3.7, so the status card's test
    could run; confirm it here.
  - `apps/desktop/playwright.config.ts` runs browser mode (`vite --mode web`) on
    its own port, 4173, so it never reuses a running `just dev` server. Locally it
    uses the installed Google Chrome (`channel: "chrome"`); CI installs
    Playwright's Chromium.
  - First e2e test: `apps/desktop/e2e/app-status.spec.ts` checks that the card
    shows the fixture version.

  **Check:** `just test-web` and `just e2e` pass.
- [x] **1.4.7 Commit.** `chore: enforce lint, size limits and feature boundaries`.

### 1.5 CI

**Outcome:** Every push runs the same checks as `just ci`.

- [x] **1.5.1 Create `.github/actions/setup-linux-deps/action.yml`.** It installs
  the WebKitGTK and Tauri apt packages and caches them.

  **Check:** YAML lint passes (`pnpm dlx yaml-lint`).
- [x] **1.5.2 Create `.github/workflows/ci.yml`** with jobs `lint`,
  `rust-tests`, `web-tests`, `bindings-fresh` and `learn` (from
  04-tooling-and-ci). Cache cargo and pnpm.

  **Check:** `act -j lint` if `act` is installed; otherwise review by eye.
  Pushing needs the user's approval.
- [x] **1.5.3 Make `just ci` run the same steps in the same order** locally:
  `lint sizes test-rust test-web e2e bindings-fresh learn check-plan`. `check-plan`
  runs only locally, because CI has no Thunderbird checkout.

  **Check:** `just ci` passes.
- [x] **1.5.4 Commit.** `ci: add lint, test, bindings and learn jobs`.

### 1.6 Learning-site tooling and the hub

**Outcome:** `just learn` builds the hub and the Phase 1 site into
`learn/site/`, and both open from the file system.

- [x] **1.6.1 Install mdBook.**
  - `just setup` runs `cargo install mdbook --locked` if missing.
  - Record the version in decision 0005.

  **Check:** `mdbook --version`.
- [x] **1.6.2 Create the shared theme `learn/theme/`.**
  - Start from mdBook's default theme: run `mdbook init --theme` in a temp folder
    and copy only the files we change (`index.hbs`, `highlight.js`); mdBook
    falls back to its own copy of everything else.
  - Edit `index.hbs` to add an "All phases" link (`{{path_to_root}}../index.html`)
    in the menu bar.
  - Add the File/What/Why styles in `head.hbs` (mdBook's `additional-css` copies
    files relative to each book, so a shared stylesheet can't live there).
  - mdBook's bundled highlight.js 10.1.1 already covers typescript, rust, sql,
    toml, bash, json and css; register `tsx` as a TypeScript alias at its end.

  **Check:** a sample page highlights TSX.
- [x] **1.6.3 Create the hub `learn/hub/`.**
  - `book.toml`: title "mrvmail — learning hub", `theme = "../theme"`,
    `build-dir = "../site"`.
  - Pages from 08-learning-sites: `index.md`, `phases.md`, `architecture.md`,
    `how-to-run.md`, `glossary.md`.

  **Check:** `mdbook build learn/hub` creates `learn/site/index.html`.
- [x] **1.6.4 Add the build scripts.**
  - `tools/scripts/build-learn.sh` builds the hub, then each `learn/phase-*`,
    with `--dest-dir learn/site/phase-NN` (relative to the repo root: mdBook
    0.5 resolves it from the current folder, not the book).
  - `tools/scripts/check-learn-anchors.sh` finds every `{{#include path:anchor}}`
    and fails if `ANCHOR: anchor` is missing from that file.
  - Wire both into `just learn` and `just learn-phase N`.

  **Check:** a broken anchor makes `just learn` fail.
- [x] **1.6.5 Build `tools/check-plan`.**
  - `tools/check-plan/check-plan.sh` checks three things:
    1. every `plan/phases/*.md` has all headings from
       [11-phase-template.md](../foundations/11-phase-template.md);
    2. every `TB/...` path exists under `../thunderbird-desktop`;
    3. every backticked surface ID in a "Notion Mail design reference" table is
       in 12-design-surfaces.md.
  - Wire it to `just check-plan`.

  **Check:** `just check-plan` passes on the plan as written.
- [x] **1.6.6 Write the Phase 1 learning site `learn/phase-01/`** with the pages
  listed below.
  - Add the anchors `open_database`, `migrate`, `core_open`, `core_info_command`,
    `transport_interface` and `use_core_info` in the code.

  **Check:** `just learn-phase 01` passes the anchor check. Open
  `learn/site/phase-01/index.html` from the file manager.
- [x] **1.6.7 Commit.** `docs(learn): add learning-site tooling, hub and phase 1 site`.

## Learning site pages

Site: `learn/phase-01/`. Walkthrough topics:

1. `04-walkthrough/01-monorepo-layout.md`: the folder tree, the feature standard and the promotion rule, with a small `features/app-status/` as the example.
2. `04-walkthrough/02-opening-the-database.md`: `open_database` and the pragmas, compared with Panorama's `DatabaseCore.cpp`.
3. `04-walkthrough/03-migrations.md`: `migrate()`, why migrations are never edited, and `user_version`.
4. `04-walkthrough/04-the-core-facade.md`: `Core::open`, `CoreConfig`, `CoreEvent`, and why the core knows nothing about Tauri.
5. `04-walkthrough/05-tauri-commands-and-bindings.md`: the `core_info` command, `tauri-specta` and the generated `bindings.ts`.
6. `04-walkthrough/06-core-client-and-transports.md`: the `Transport` interface, the Tauri and mock implementations, and browser mode.
7. `04-walkthrough/07-quality-gates.md`: ESLint size and boundary rules, clippy thresholds and `check-file-sizes`.
8. `04-walkthrough/08-how-these-sites-work.md`: mdBook, anchors and the hub.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| ID serialization | `crates/mrv-types/src/ids.rs` (`mod tests`) | IDs serialize as plain numbers |
| WAL and pragmas | `crates/mrv-store/src/db/open.rs` | Pragmas are applied |
| Migrations | `crates/mrv-store/src/db/migrate.rs` | Idempotent; version 1 |
| Core opens | `crates/mrv-core/tests/open_core.rs` | Data dir created; `info()` values |
| Line counting | `tools/check-file-sizes/src/count.rs` | Blank and comment lines skipped |
| Status card | `apps/desktop/src/features/app-status/app-status.test.tsx` | Renders the four values from MockTransport |
| E2E status | `apps/desktop/e2e/app-status.spec.ts` | Browser mode shows the card |

Command: `just ci`

**Manual checks**

1. `just dev` → a window titled "mrvmail" with the Core status card. The version is 0.1.0, the data folder is under `~/.local/share/`, the schema is 1, and the size is a few KB.
2. `MRV_DATA_DIR=./.devdata just dev` → the data folder shows `.devdata`, and `.devdata/mrvmail.sqlite` exists.
3. `cargo run -p mrv-cli -- info --data-dir .devdata --json` → JSON with the same values.
4. `just dev-web` and open `http://localhost:1420` → the same card with fixture values.
5. `just learn`, then double-click `learn/site/index.html` → the hub opens. Click Phase 1 → the walkthrough pages show highlighted Rust and TSX code with file paths.
6. Add a 250-line file under `src/features/` and run `just lint` → it fails. Delete the file.

## Done criteria

- [x] The visible result works as described, checked by hand.
- [x] Every step above is ticked.
- [x] `just ci` passes (lint, sizes, tests, bindings fresh, learn).
- [x] `just check-plan` passes.
- [x] Decision records 0001–0008 and 0011 exist.
- [x] The learning site `learn/phase-01/` builds with `just learn-phase 01`, all 8 walkthrough pages exist, and all includes resolve.
- [x] The hub lists Phase 1.

## Post-phase checklist

- [x] Remove template leftovers (Tauri and Vite logos, sample CSS) and stray `TODO`s. The only TODO left should be `TODO(phase-4.1.2)`. Tauri's default app icons in `src-tauri/icons/` stay: the window and bundle need an icon until Phase 32 adds `design/brand/icon.svg`.
- [x] Record any decisions in `plan/decisions/` and plan changes in `plan/PLAN-CHANGES.md`.
- [x] No catalogue updates are needed (no real UI yet). Note that in `06-design.md`.
- [x] Take screenshots of the window and the hub into `learn/phase-01/src/images/` and fill `00-overview.md`.
- [x] Build the learning site (`just learn`), add the Phase 1 row to `learn/hub/src/phases.md`, and merge the glossary.
- [x] Mark Phase 1 done in `plan/README.md`.
- [x] Commit: `docs(plan): complete phase 1`.
- [x] Demo to the user: the window, `mrv info`, the hub, and the lint failing on an oversized file.
