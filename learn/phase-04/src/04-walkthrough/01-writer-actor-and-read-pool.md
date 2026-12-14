# The writer actor and read pool

**In one sentence:** one thread owns the only connection that may write, runs
write jobs one at a time in the order they arrive, and answers each caller
through a one-shot channel.

**Where it lives:** `crates/mrv-store/src/writer/` · decision 0015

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

## How it's tested

`crates/mrv-store/src/writer/writer_tests.rs`:

- 1,000 tasks on eight runtime threads each read the last sequence number and
  insert the next. If two jobs ever overlapped, two would read the same number
  and one insert would fail. All 1,000 numbers come back exactly once.
- 300 jobs, more than the queue holds, run in the order they were queued.
- A job that returns `Err` leaves no rows behind.
- Dropping the last handle ends the thread.
