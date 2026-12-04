# The core facade

**In one sentence:** `Core` is the single entry point to everything mail, and it
knows nothing about Tauri.

**Where it lives:** `crates/mrv-core/src/` (`core.rs`, `config.rs`, `events.rs`, `info.rs`)

## The idea

The desktop app, the `mrv` command and the tests all drive the same `Core`. That
is what "headless" means here: if a feature works in `mrv`, it works in the app,
and it can be tested without opening a window.

`CoreConfig` says where the core lives. It honors `MRV_DATA_DIR`, so
development data can stay inside the repo (`MRV_DATA_DIR=./.devdata just dev`).

`CoreEvent` is how the core announces change. Phase 1 has only `Started`; each
later phase adds the variants it needs, and the app forwards them to the UI.
Events announce; the database holds the truth. A listener that misses an event
can always re-read.

## The code

**File:** `crates/mrv-core/src/core.rs`

```rust
{{#include ../../../../crates/mrv-core/src/core.rs:core_open}}
```

**What it does:** creates the data folder, opens and migrates the database, and
announces `Started`.

**Why it's written this way:** the folder is made private (mode `0700`), the
way Thunderbird's `nsMailDirProvider.cpp` creates mail folders, because mail is
private. That includes a folder that already exists: the webview engine
creates Tauri's app data folder (mode `0775`) before the core sees it, so the
core tightens it and logs that it did. Logs go in `logs/` inside it with the
same protection.

## Try it

```bash
cargo run -p mrv-cli -- info --data-dir .devdata
cargo nextest run -p mrv-core
```
