# Opening the database

**In one sentence:** `open_database` opens (or creates) `mrvmail.sqlite` and sets
the pragmas every mrvmail connection relies on.

**Where it lives:** `crates/mrv-store/src/db/open.rs`

## The idea

mrvmail keeps all mail metadata in one SQLite file, the same choice Thunderbird
made for its new Panorama database (decision 0003). How that file is opened
matters more than it looks: the journal mode decides whether readers block the
writer, and the cache size decides how much of the index stays in memory.

Panorama's `DatabaseCore.cpp` sets WAL mode when it creates the file, sets a
200 MB page cache on every open, and runs `PRAGMA optimize` before closing. We
copy all three, and add the settings from `06-data-model`: foreign keys on,
`synchronous=NORMAL` (safe with WAL, much faster than `FULL`) and temp tables in
memory.

## The code

**File:** `crates/mrv-store/src/db/open.rs`

```rust
{{#include ../../../../crates/mrv-store/src/db/open.rs:open_database}}
```

**What it does:** opens the file, switches it to WAL, then applies the
per-connection pragmas in one batch.

**Why it's written this way:** WAL is stored in the file, so Panorama only sets
it at creation. We set it on every open: it costs nothing, and it repairs a file
that was created by another tool. We also *check* the answer, because SQLite
quietly keeps its old journal mode when WAL isn't possible (some network file
systems). That becomes `StoreError::WalUnavailable` instead of a slow,
blocking database nobody notices.

## Try it

```bash
cargo nextest run -p mrv-store db::open
sqlite3 .devdata/mrvmail.sqlite 'PRAGMA journal_mode'
```

The second command prints `wal` after you have run `mrv info` once.
