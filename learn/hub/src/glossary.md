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

## Phase 2

**Accepted difference**: a way a built part knowingly differs from its
reference, with the reason, recorded per surface in `catalog.md`.

**Baseline**: a stored screenshot the visual tests compare against. Rewritten
only on purpose, with `just e2e-visual --update-snapshots`.

**Bridge**: `shadcn-bridge.css`, which maps shadcn's variable names
(`--primary`, `--muted-foreground`, …) onto our role tokens.

**Density**: `data-density` (compact, normal, relaxed), which changes row
heights and spacing tokens, as Thunderbird's UI density does.

**design-ref line**: the first line of every UI `.tsx`, naming the surfaces and
references it was built from. Lint fails without it.

**Difference mode**: the overlay mode that blends the reference with the live
UI so matching pixels turn black and differences glow.

**Forced state**: hover or focus held on with `.force-hover` or `.force-focus`,
so the preview and the baselines can show them without a pointer.

**Missing reference**: a surface or state with no capture to compare with. The
nearest reference is used and the gap is marked `missing-reference`.

**Moment**: a named situation an illustration is drawn for (`inbox-zero`,
`sync-error`, …), mapped to a Club drawing in `illustration-uses.ts`.

**Primitive token**: a raw value sampled from a reference
(`--stone-600: #706f6c`). Components never use these directly.

**Role token**: a value with a meaning (`--text-muted`), defined for light and
dark from primitive tokens. Components use only these.

**Surface**: a named piece of the UI (`list-header`, `inbox-row`, …), listed in
`12-design-surfaces.md`. References, catalogue entries and `design-ref` lines
all name surfaces.

**Usage map**: `design/references/usage-map.md`, rows U1 to U22 saying which
library entries serve which surfaces, and what to take from each.
