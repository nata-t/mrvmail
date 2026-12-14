# 0017: Threading: JWZ in Thunderbird's lookup order

- Status: Accepted
- Date: 2026-12-14
- Phase: 4.5

## Context
A conversation view needs every message filed under the right thread, and
filed the same way whatever order the messages arrive in: an import reads an
mbox top to bottom, IMAP sync fetches newest first, and a reply often lands
before the message it answers.

Thunderbird's message database threads in `nsMsgDatabase::ThreadNewHdr`
(`TB/mailnews/db/msgdb/src/nsMsgDatabase.cpp`), one message at a time: the
nearest reference that resolves gives the parent; without strict threading, a
matching subject (only `Re:` subjects unless `mail.thread_without_re`); with
correct threading, a thread that already references this message; otherwise a
new thread. Its defaults (`TB/mailnews/mailnews.js`) are strict on, correct
on, without-Re off. Panorama's newer `Thread.cpp` takes a shortcut that only
uses the last reference. Jamie Zawinski's algorithm (JWZ) is the well-known
batch version: one container per Message-ID, placeholders for missing
parents, then pruning.

## Options
1. **Panorama's shortcut.** Pros: simple. Cons: a missing middle message
   splits a thread; order-dependent.
2. **Incremental only, as `ThreadNewHdr`.** Pros: cheap per message, matches
   Thunderbird. Cons: no reference to check it against; order bugs hide.
3. **Batch JWZ plus incremental threading in `ThreadNewHdr`'s order, with a
   property test that both give the same threads for any arrival order.**
   Pros: Thunderbird's behavior and lookup order, placeholders for missing
   parents (siblings stay together), a full rebuild after a preference change,
   and a test that catches order bugs. Cons: two implementations to keep in
   step; the property test is what keeps them honest.

## Decision
Option 3.
- `ThreadingPrefs { strict, correct, without_re, localized_re }`, read from
  the `threading.*` settings with Thunderbird's defaults.
- Batch JWZ (`threading/jwz/`) builds containers, links each References chain
  without loops, drops a self-reference, and prunes. An empty root with
  several children stays as the thread root (`threads.root_message_id` NULL).
  Subject grouping runs only when not strict.
- Incremental threading (`threading/incremental/`) runs inside the ingest
  transaction in `ThreadNewHdr`'s order, and merges threads when a message
  joins two.
- `crates/mrv-mailbox/tests/prop_threading.rs` asserts that incremental
  threading in random orders equals batch JWZ on the same messages, over
  1,000 generated reply forests with missing messages. Incremental threading
  merges every thread a message connects (Thunderbird stops at the first), so
  the grouping can't depend on order.
- `mrv threads rebuild --account <id>` reruns batch JWZ after a preference
  change.

## Consequences
- `messages.thread_parent_id` and the indexes in migration 0402 serve both
  paths.
- Subject threading is off by default, so most users never see a wrong
  subject match; turning it on applies to new mail and to a rebuild.
- Revisit if the property test ever needs to exclude a case: that would mean
  the two implementations disagree on purpose, which must be written down here.
- Two cases are excluded, both written in the test:
  - **Subject grouping** (strict threading off) depends on arrival order, as in
    Thunderbird: a `Re:` reply that arrives before its original finds no
    thread with its subject, and the original has no `Re:` to look one up.
  - **Parents under trimmed `References`.** Thread grouping still matches.
    But batch JWZ learns a missing message's parent from other messages'
    chains, while a message threaded on arrival only has its own references.
    So with trimmed chains, a reply may get no parent incrementally where
    batch would give it a grandparent.
