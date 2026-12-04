# Overview

Phase 1 builds the skeleton every later phase hangs on, and proves the full
path from the UI to the database and back.

## What we built

- **A monorepo** with pinned tools: Rust 1.100.1, Node 26 and pnpm 12, and a
  `justfile` holding every developer command.
- **The Rust core** (`crates/`): `mrv-types`, `mrv-store` (one SQLite database
  with numbered migrations), `mrv-core` (the `Core` facade, configuration,
  events and logging), `mrv-testkit`, and the `mrv` command.
- **The desktop app** (`apps/desktop/`): Tauri 2 and React, with generated
  TypeScript bindings and a **Core status** card that shows what the Rust core
  reports about itself.
- **Quality gates** that enforce the project rules: size limits, feature
  boundaries, strict TypeScript, clippy, a pre-commit hook and CI.
- **These learning sites**, built from the real code.

## The demo in five steps

1. `MRV_DATA_DIR=./.devdata just dev`: the mrvmail window opens with the Core
   status card: version 0.1.0, the data folder, schema 1 and a size of a few KB.
2. `cargo run -p mrv-cli -- info --data-dir .devdata`: the same values in a
   terminal.
3. `just dev-web`, then open <http://localhost:1420>: the same card in a browser,
   with sample values.
4. Add a 250-line file under `apps/desktop/src/features/` and run `just lint`:
   it fails. Delete the file.
5. `just learn`, then open `learn/site/index.html` from the file manager: the
   hub, with a link to this site.

Screenshots of the window and the hub are added when the phase is finished.
