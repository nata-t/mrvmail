# UIDVALIDITY

**In one sentence:** when a folder's UIDVALIDITY changes, every stored
UID is void, so the folder's local copy is dropped in one transaction and
fetched again.

**Where it lives:** `crates/mrv-sync/src/folder_sync/uidvalidity_reset.rs`

## The idea

A UID is only meaningful together with the folder's UIDVALIDITY
(RFC 9051 §2.3.1.1). A server that recreates a mailbox, restores a backup
or migrates to new storage hands out a new validity, and from then on
UID 7 may be a different message, or no message. Every strategy checks the
validity first and returns `uid_validity_changed` without writing anything.

Thunderbird's `HandleUidInvalidation` (`TB/mailnews/imap/src/nsImapMailFolder.cpp`)
backs up the folder's summary database, creates a fresh one, and clears
the stored MODSEQ and high-water UID; the next update refetches the
headers. Ours does the same with rows: every `message_locations` row of the
folder goes, a message left with no folder is deleted (its blob stays for
garbage collection, since the same bytes will likely come back), the sync
state keeps only the new validity, and the counts are recomputed. Because
it is one transaction, a crash in the middle leaves the old copy whole,
and the next sync simply sees the changed validity again.

Why not keep the rows and renumber them? Nothing says the server kept the
same messages, and matching by `Message-ID` is what threading already
does: the initial sync that follows creates new rows, and the Phase 4
threading puts them back into the same threads. The test checks exactly
that: four messages in two threads, renumbered on the server, come back
as four messages in two threads with no duplicates.

## The code

**File:** `crates/mrv-sync/src/folder_sync/uidvalidity_reset.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/uidvalidity_reset.rs:reset_folder}}
```

**What it does:** the four writes in one transaction, then the two events.
**Why it's written this way:** the `TODO(phase-11.7.3)` marks where pending
offline operations against the old UIDs must be dropped or remapped once
Phase 11 adds them.

## Try it

```bash
cargo nextest run -p mrv-sync uidvalidity_reset
```
