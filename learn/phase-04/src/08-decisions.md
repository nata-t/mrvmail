# Decisions

The decisions this phase rests on (`plan/decisions/`):

| # | Decision |
|---|---|
| 0015 | One writer actor thread owns the only write connection; reads use a pool of read-only connections; SQLite in WAL mode |
| 0016 | Our own header parser following Thunderbird's `ParseRawMailHeaders` rules: `encoding_rs` for encoded words, then UTF-8, the declared charset, or a `chardetng` guess for raw 8-bit text, all NFC-normalized; `mail-parser` for dates now and the MIME tree in Phase 5 |
| 0017 | JWZ threading in Thunderbird's lookup order: batch for rebuilds, incremental during ingest, held equal by a property test |
| 0018 | Live views keep an ordered key list per open view and serve windows from it; amended in 4.9.5a to open date-sorted folder views from their first 200 keys |

Smaller choices are logged in `plan/PLAN-CHANGES.md`, for example:

- **B4 measured with a frame sampler.** WebKitGTK has no long-animation-frame
  API, so the perf page times the gaps between `requestAnimationFrame`
  callbacks.
- **B4b for battery.** On a power-saving profile the CPU idles at 400 MHz, so
  battery gets its own, softer target: a median of at least 50 frames a
  second and no frame over 66 ms.
- **B1 and B2 budget the app's part.** About 0.9 s passes before the page
  starts loading (Tauri and WebKitGTK starting), so the budgets start there;
  the time from process start is recorded beside them.
- **Blob durability in batches.** Import writes a chunk's blobs unsynced and
  syncs the file system twice per chunk, not each file and its folder.
- **A pinned join order.** The incremental-threading lookup uses `CROSS JOIN`,
  because with many IDs SQLite chose a plan that made import quadratic.
