# The writer actor and read pool

**In one sentence:** one thread owns the only connection that may write, runs
write jobs one at a time in the order they arrive, and answers each caller
through a one-shot channel.

**Where it lives:** `crates/mrv-store/src/writer/` · `crates/mrv-store/src/read_pool/` · decision 0015

## The idea

SQLite lets many connections read at once but only one write. If two
connections try to write, one of them gets `SQLITE_BUSY`, sometimes after it
has already done work. Thunderbird's Panorama avoids this by keeping a single
connection for the whole process, so its writes can never collide.

mrvmail keeps that rule for writes and relaxes it for reads:

- **Writes** go to one thread, `mrv-store-writer`, which owns the write
  connection. Anything that wants to write sends it a closure.
- **Reads** use a small pool of read-only connections (next section, step
  4.1.3). The database runs in WAL mode, so readers see the last committed
  state while a write is in progress.

An actor (a thread that owns some state and takes messages) turns "only one
writer" from a convention into something the code can't break: no other
part of the program holds a write connection.

## The code

Starting the writer moves the connection onto its thread. The thread drains a
bounded queue until every handle is gone:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/writer/actor.rs:spawn_writer}}
```

A caller sends a closure and waits for the answer. The queue holds 256 jobs;
when it's full, `write` waits for room, which slows a runaway producer instead
of letting memory grow:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/writer/handle.rs:write}}
```

Each job runs in `BEGIN IMMEDIATE`, which takes the write lock at the start.
A deferred transaction would start as a read and could fail when it tries to
write. `Err` drops the transaction, and dropping rolls it back:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/writer/actor.rs:run_in_transaction}}
```

### The read pool

Reads use four connections opened with `PRAGMA query_only=ON`, so a bug can't
turn a query into a write. A semaphore hands out one permit per connection, and
the closure runs on tokio's blocking pool, so a slow query never stalls an
async task:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/read_pool/pool.rs:read}}
```

Every connection also gets `COLLATE locale`, the collation Panorama's queries
name for subject and sender sorting. Thunderbird gets it from ICU through
mozStorage. Ours compares the NFC forms with case folded, then breaks ties on
the exact text so two different strings never compare equal. It works on
iterators, so sorting half a million subjects allocates nothing per
comparison. Language-aware ordering comes in Phase 31:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/read_pool/collation.rs:locale_collation}}
```

### Putting them together

`Store` now owns both halves. Opening migrates on the caller's thread first,
so the readers never see an old schema, then starts the readers and hands the
migrated connection to the writer:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/store.rs:store_open}}
```

Because reads and writes now go through async calls, the code above the store
became async too: `SettingsService::get` and `set`, `Core::info`, the Tauri
commands that call them, and `mrv info`, which now runs on a tokio runtime.

Closing drops the handles and waits for the writer thread, which finishes the
jobs already queued and runs `PRAGMA optimize` before it ends:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/store.rs:store_close}}
```

## How it's tested

`crates/mrv-store/src/writer/writer_tests.rs`:

- 1,000 tasks on eight runtime threads each read the last sequence number and
  insert the next. If two jobs ever overlapped, two would read the same number
  and one insert would fail. All 1,000 numbers come back exactly once.
- 300 jobs, more than the queue holds, run in the order they were queued.
- A job that returns `Err` leaves no rows behind.
- Dropping the last handle ends the thread.

`crates/mrv-store/src/read_pool/read_pool_tests.rs`:

- A write job inserts a row and then holds its transaction open. A read during
  that time answers at once and sees the last committed count; after the
  commit it sees the new row. This is WAL at work.
- A reader that tries to `INSERT` gets an error.
- With four reads busy, a fifth waits until one finishes.
- A read that panics still returns its connection: afterwards four reads can
  run at the same time.
