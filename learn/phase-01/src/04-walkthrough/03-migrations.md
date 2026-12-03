# Migrations

**In one sentence:** `migrate()` brings any mrvmail database up to the newest
schema, one numbered SQL file at a time.

**Where it lives:** `crates/mrv-store/migrations/` · `crates/mrv-store/src/db/migrate.rs`

## The idea

Panorama has no schema versioning: it builds its tables only when the file is
new. That works while a design is still in flux, but users keep their mail for
years, so every later phase must be able to change the schema of a database
that already exists.

We use `rusqlite_migration`. Each change is one SQL file named
`PPNN_<name>.sql`, where `PP` is the phase and `NN` counts up inside it, so
phases never collide and sorting by name gives the order they run in. SQLite's
own `PRAGMA user_version` records how many have been applied.

A committed migration is **never edited**. Somebody's database has already run
it; editing it would leave their schema different from everyone else's.

## The code

**File:** `crates/mrv-store/src/db/migrate.rs`

```rust
{{#include ../../../../crates/mrv-store/src/db/migrate.rs:migrations}}
```

**What it does:** lists every migration, embedded into the binary with
`include_str!`, so the app never looks for SQL files at runtime.

```rust
{{#include ../../../../crates/mrv-store/src/db/migrate.rs:migrate}}
```

**What it does:** applies whatever is missing and returns the new version.

**Why it's written this way:** each migration runs in a transaction, so a
failure rolls back cleanly. Running `migrate()` on an up-to-date file does
nothing, which is why `Store::open` can call it on every start.

## Try it

```bash
cargo nextest run -p mrv-store migrate
sqlite3 .devdata/mrvmail.sqlite 'PRAGMA user_version; SELECT * FROM app_meta'
```
