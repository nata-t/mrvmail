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
