# JWZ threading

**In one sentence:** batch threading builds one container per Message-ID,
links them along every `References` chain, keeps placeholders for messages we
don't have, and reads threads and parents off the resulting forest.

**Where it lives:** `crates/mrv-mailbox/src/threading/jwz/` ·
`crates/mrv-mailbox/src/threading/prefs.rs` · decision 0017

## The idea

Every reply names its ancestors in `References`, oldest first. The last one is
the message it answers. Threading is reconstructing the reply tree from those
lists, with three complications:

- **Missing messages.** You rarely have the whole conversation: a reply to a
  message you never received still belongs with its siblings.
- **Bad data.** Loops (`A` says it replies to `B`, `B` to `A`), messages that
  reference themselves, and two different messages with the same ID.
- **Order.** The same mailbox must thread the same way whether it arrives
  newest first, oldest first, or shuffled.

Jamie Zawinski's algorithm (JWZ), used by Netscape and so in Thunderbird's
ancestry, handles all three. This version is the batch one: it threads a whole
set at once. It's used to rebuild an account's threads, and as the reference
the incremental threader (next page) is tested against.

## Preferences

Thunderbird's three threading preferences and their defaults carry over:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/prefs.rs:threading_prefs}}
```

Strict threading is on by default, so subjects never join threads unless you
turn it off.

## Containers and placeholders

Each Message-ID gets a container. A container either holds a message or is a
placeholder for one that someone referenced. Linking never creates a loop:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/jwz/container.rs:link}}
```

For each message, the chain in its `References` is linked oldest to newest, but
only where a container has no parent yet. Then the last reference becomes the
message's own parent, because a message's own `References` are the best
evidence of what it replies to:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/jwz/build.rs:link_references}}
```

Take `C` replying to `B` replying to `A`, where `B` never arrived:

```text
A            A
└─ (B)   →   └─ C       C's parent is A, the nearest message we have
   └─ C
```

And two replies to a message we don't have:

```text
(A)
├─ B        B and C share a thread with a placeholder root;
└─ C        neither has a parent
```

## Reading off the result

A thread is everything under one top container. A message's parent is the
nearest container above it that holds a message. Neither changes when
placeholders are pruned, so they are read straight off the forest:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/jwz/build.rs:thread_batch}}
```

Pruning only decides which message is a thread's root. Placeholders with
nothing below them vanish, an empty container with one remaining child is
replaced by that child, and an empty root with several children stays empty,
which is `threads.root_message_id = NULL` in the database:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/jwz/prune.rs:effective_root}}
```

## Subject grouping

When strict threading is off, a thread whose top message had a reply prefix
joins the first thread with the same subject key, as Thunderbird's
`GetThreadForSubject` does:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/threading/jwz/subject_group.rs:group_by_subject}}
```

## How it's tested

`crates/mrv-mailbox/src/threading/jwz/jwz_tests.rs`:

- Two replies to a missing message share a thread with a placeholder root.
- A missing middle message: the reply's parent is the grandparent.
- One reply to a missing message becomes the thread's root.
- A reference loop is cut, and a self-reference is ignored.
- Two messages with the same ID stay separate; replies go to the first.
- Reversing or shuffling the input gives exactly the same threads and parents.
- Subject grouping happens only with strict threading off, and only for `Re:`
  subjects unless `without_re` is on.

`crates/mrv-mailbox/src/threading/prefs.rs` checks the defaults against
Thunderbird's and reads overrides from settings. A malformed value keeps its
default.
