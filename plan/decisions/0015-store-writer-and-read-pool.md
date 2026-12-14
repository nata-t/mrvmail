# 0015: Store writer actor and read pool

- Status: Accepted
- Date: 2026-12-14
- Phase: 4.1

## Context
Every feature writes to one SQLite file (decision 0003): imports, sync, flag
changes, settings, the job queue. SQLite allows many readers but one writer.
When two connections both try to write, one gets `SQLITE_BUSY`; a deferred
transaction that starts as a read and then writes can fail that way halfway
through, after doing work.

Thunderbird's Panorama keeps one connection for the whole process
(`sConnection` in `TB/mailnews/db/panorama/src/DatabaseCore.cpp`), opened on
the main thread, and runs reads asynchronously on the storage thread. Every
write is serialized by construction, so it never sees `SQLITE_BUSY`.

Phases 1–3 used one connection behind a mutex. That serializes everything,
including reads, and blocks whichever async task holds the lock.

## Options
1. **One writer thread plus a read pool.** A dedicated thread owns the only
   write connection and runs jobs from a bounded queue, each in
   `BEGIN IMMEDIATE`. Four read-only connections serve queries; WAL lets them
   read while a write is in progress. Pros: no `SQLITE_BUSY` between our own
   writers, reads never wait for writes, async callers never block a runtime
   thread. Cons: closures must be `Send + 'static`; a long write delays later
   writes (batching keeps them short).
2. **A pool of read-write connections with a busy timeout.** Pros: simple
   calling code. Cons: writers still contend for the lock and retry; a
   deferred transaction can fail after doing work; ordering between writers
   isn't defined.
3. **Keep the mutex.** Pros: no change. Cons: reads queue behind writes, which
   breaks the live-view budgets (B3, B5) during an import.

## Decision
Option 1.
- `spawn_writer(conn)` moves the write connection to the `mrv-store-writer`
  thread. `WriterHandle::write(f)` queues `f` on a bounded `tokio` channel
  (256 jobs) and awaits its result through a `oneshot`. Jobs run in queue
  order, each in `BEGIN IMMEDIATE`; `Err` rolls back.
- The read pool (4.1.3) opens four connections with `PRAGMA query_only=ON`,
  gated by a semaphore, and runs closures in `spawn_blocking`.
- The thread exits when the last handle is dropped, after running the jobs
  already queued, and runs `PRAGMA optimize` first.

## Consequences
- Write closures can't borrow from the caller; they take owned data.
- Big imports must batch (1,000 messages per job, 4.4.4) so other writes,
  such as a flag change, wait at most one batch.
- A panic inside a job stops the writer thread; later writes fail with
  `StoreError::WriterGone`. Release builds abort on panic anyway.
- Revisit if a profile shows the single writer limits import speed (B7).
