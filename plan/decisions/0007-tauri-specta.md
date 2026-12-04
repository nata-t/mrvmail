# 0007: tauri-specta for generated IPC types

- Status: Accepted
- Date: 2026-12-03
- Phase: plan

## Context
The React UI calls Rust commands through Tauri's IPC. Hand-written TypeScript
types for those commands drift from the Rust types.

## Options
1. Hand-written types: no tooling, but drift is only caught at runtime.
2. `ts-rs`: generates types, but not the command functions.
3. `specta` with `tauri-specta`: generates both the types and typed command
   functions from `#[specta::specta]` commands.

## Decision
`specta` and `tauri-specta`. They write
`apps/desktop/src/shared/core-client/bindings.ts`, which is generated and never
edited by hand. `just bindings` regenerates it without opening a window
(step 1.3.6).

## Consequences
- `tauri-specta` 2 is still a release candidate: it is pinned to `=2.0.0-rc.29`,
  which requires `specta =2.0.0-rc.28`. Upgrades are deliberate and re-run
  `just bindings`.
- The CI job `bindings-fresh` runs `just bindings` and fails on any diff.
- Rust types crossing IPC derive `specta::Type`.
- `core-client` hides the bindings behind a `Transport` interface, so the mock
  transport and tests don't depend on Tauri.
