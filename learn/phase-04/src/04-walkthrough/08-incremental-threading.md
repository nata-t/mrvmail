# Incremental threading

**In one sentence:** each new message is threaded the moment it's stored,
inside the same write transaction, by asking the database which threads it
connects to, in the order Thunderbird's `ThreadNewHdr` asks.

**Where it lives:** `crates/mrv-mailbox/src/threading/incremental/` · decision 0017

## The idea

Batch JWZ (previous page) needs every message at once. Ingest doesn't have
that: messages arrive a chunk at a time, for years. So each new message is
threaded against what's already in the database, and the database's indexes
(`messages_rfc_id`, `message_references_ref`, `messages_subject_key`) answer
the questions quickly.

Thunderbird's `nsMsgDatabase::ThreadNewHdr` sets the order of the questions:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/incremental/mod.rs:thread_message}}
```

## The parent

A message's parent is the nearest message it references that we actually have,
walking its `References` from the last (the direct parent) backwards. If the
direct parent is missing, the grandparent stands in:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/incremental/lookup.rs:nearest_present}}
```

## The thread

Thunderbird takes the first thread it finds. That depends on arrival order: a
reply to a missing message, then a second reply, then the missing message
itself can leave two threads that should be one. Here every thread the message
connects to is found in one query: threads of messages it references, and with
correct threading, threads of messages that share one of its IDs (siblings
under a missing parent) or reference it (replies that arrived first). The
oldest thread keeps the others:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/incremental/merge.rs:merge_threads}}
```

Two messages end up in the same thread exactly when their Message-ID sets (own
ID plus references) are linked by a chain of shared IDs. That's the same
grouping batch JWZ produces, whatever the order. The next steps prove it with
a property test.

### A query plan that went quadratic

The first import of the 100,000-message benchmark corpus slowed to 33
messages a second and kept slowing. Sampling the writer thread put every
sample inside this lookup. With a few IDs, SQLite read `message_references`
through its index. With dozens (a reply deep in a long thread carries up to 39
references) it switched plans: it walked every message of the account and
probed each one's references, so each new message cost more than the last.

`CROSS JOIN` tells SQLite to keep the tables in the written order, so the
index is always used:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/incremental/lookup.rs:connected_threads_sql}}
```

The same import then took 113 seconds instead of most of an hour, and still
produced exactly the planned threads. A test pins the plan for 1 to 39 IDs, so
a future SQLite can't quietly bring the scan back:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/incremental/lookup_tests.rs:plan_test}}
```

## Late parents

When a message arrives after its replies, correct threading gives those
replies their real parent. A reply is only adopted if this message is now its
*nearest* present ancestor, so a grandchild keeps its direct parent:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/incremental/reparent.rs:adopt_replies}}
```

## Subjects

With strict threading off, a `Re:` message that connects to nothing joins the
thread with the same subject key. That's the one rule that still depends on
order, in Thunderbird too. If a reply arrives before its original, the
original has no `Re:` and starts its own thread.

## Keeping thread rows current

The `threads` table caches what the message list shows for a collapsed
thread: how many messages, how many unread, the newest date, the root and its
subject. Recomputing those after every message would repeat work a thousand
times per chunk, so ingest collects the threads a chunk touched and refreshes
each once:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/stats.rs:refresh_threads}}
```

The root follows the batch rule: if exactly one message in the thread has no
parent, that's the root; if several have none, they hang under a message we
don't have, and the root is NULL:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/repos/threads/threads_repo.rs:update_thread_stats}}
```

## Proving order independence

Unit tests check each rule with hand-picked cases. The claim that matters,
"any arrival order gives the same threads as batch JWZ", needs more than
hand-picked cases, so a property test generates them. Each case is a random
reply forest (up to 23 messages, about 30% missing, some with trimmed
`References`), delivered in a random order:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/tests/prop_threading.rs:property}}
```

It runs 1,000 cases each time. To check that the test can fail, two
deliberate bugs were tried: skipping the late-parent adoption, and skipping
thread merging. Both were caught. The second only showed up once trimmed
chains were added, because with full chains every reply shares its root's ID
and no message ever links two separate threads.

## Wired into ingest

Each chunk loads the threading settings once, then threads every message right
after writing its row, and refreshes the threads it touched at the end:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/ingest/commit.rs:commit_chunk}}
```

## Rebuilding

Changing a threading setting (turning strict threading off, say) only affects
mail threaded afterwards. `mrv threads rebuild --account <id>` re-threads an
existing account from scratch with batch JWZ, in one transaction, so either
every thread is replaced or none is:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/rebuild.rs:rebuild_threads}}
```

On a real Thunderbird IMAP cache of 361 messages, threading during import gave
67 threads, 31 of them conversations of two or more, the largest 41 messages.
A full rebuild produced exactly the same grouping.

## How it's tested

`crates/mrv-mailbox/src/threading/incremental/incremental_tests.rs` has one
test per step:

- **The parent:** the nearest present reference gives parent and thread,
  skipping a missing middle message.
- **Shared missing references:** siblings under a missing parent share a
  thread, and only with correct threading.
- **Subjects:** a `Re:` subject joins only with strict threading off, and a
  subject without a prefix joins only with `without_re`.
- **Late parents:** a parent arriving late adopts its replies, and a closer
  parent arriving later still takes over.
- **New threads:** an unrelated message starts a thread.
- **Merging:** a message linking two threads merges them.
- **Duplicate IDs:** a second copy of a Message-ID neither connects nor adopts.

`crates/mrv-mailbox/tests/prop_threading.rs` is the property test above.

`crates/mrv-mailbox/tests/ingest_threads.rs` imports the threads fixture
(`mrv-testkit/fixtures/threads/`: fifteen messages in six conversations, replies
filed before their originals). It covers a missing root, siblings under a
missing parent, an `In-Reply-To`-only reply, a trimmed chain, two lookalike
subjects and a three-way merge. It checks the thread count and grouping in the
manifest, then rebuilds and checks again.

`crates/mrv-mailbox/src/threading/stats_tests.rs` threads a batch with late
parents, a merge and a missing root, refreshes the touched threads, and checks
every thread row against a recount worked out from scratch.
