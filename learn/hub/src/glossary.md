# Glossary

Terms from every phase, merged here when a phase is finished. Each phase site
has its own glossary page too.

## Phase 1

**Anchor**: a `// ANCHOR: name` … `// ANCHOR_END: name` pair in source code that
a learning-site page pulls in with mdBook's `#include` directive, naming the
file and the anchor.

**Bindings**: `bindings.ts`, the TypeScript generated from the Rust commands by
tauri-specta. Never edited by hand.

**Core**: the `mrv-core` facade. The one entry point for everything mail; it
knows nothing about Tauri.

**CoreEvent**: a notice from the core that something changed. Phase 1 has
`Started`.

**Data folder**: where the database, blobs and logs live. Tauri's app data
folder, or `MRV_DATA_DIR`.

**Feature**: a folder under `apps/desktop/src/features/` in the standard layout.
Other code reaches it only through its `index.ts`.

**Migration**: a numbered SQL file (`PPNN_<name>.sql`) that moves the schema
forward. Never edited once committed.

**Panorama**: Thunderbird's new single-database design, the model for ours.

**Transport**: the interface the UI uses to reach the core. `TauriTransport`
in the app, `MockTransport` in the browser and in tests.

**WAL**: SQLite's write-ahead log mode, which lets readers and the writer work
at the same time.
