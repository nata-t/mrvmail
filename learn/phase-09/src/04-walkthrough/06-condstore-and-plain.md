# CONDSTORE and plain IMAP

**In one sentence:** servers without QRESYNC still sync correctly, with
`CHANGEDSINCE` when they have CONDSTORE and a chunked flag scan when they
have nothing, and expunges found the way Thunderbird finds them.

**Where it lives:** `crates/mrv-imap/src/messages/fetch_flags.rs` ·
`crates/mrv-sync/src/folder_sync/condstore_sync.rs` ·
`crates/mrv-sync/src/folder_sync/plain_sync.rs`

## The idea

Both paths come from `nsImapProtocol::ProcessMailboxUpdate`
(`TB/mailnews/imap/src/nsImapProtocol.cpp`). With CONDSTORE, Thunderbird
compares the folder's `HIGHESTMODSEQ` with the stored one; when it
differs it fetches `FLAGS (CHANGEDSINCE m)`. Without it, every known
message's flags are read again. New mail is whatever lies above the
highest known UID. Expunges are the hard part, because neither path is
told about them: Thunderbird counts the new UIDs and, when they don't
explain the change in `EXISTS`, refetches everything to find the holes.
We run `UID SEARCH ALL` instead, which gives the same answer in one reply.

The CONDSTORE path stops early when `HIGHESTMODSEQ`, `EXISTS` and
`UIDNEXT` all match what we stored, so an unchanged folder costs one
`SELECT`. The plain path always does the search and the flag scan; that
is the price of a server with no change tracking, and the adaptive size
keeps the scan's chunks matched to the connection.

Two Thunderbird rules carry over. A `SELECT` with no `[UIDNEXT]` keeps
the stored value (`UpdateImapMailboxInfo`); the UID search finds the new
mail regardless. A `BAD` to `CHANGEDSINCE` means the server's CONDSTORE
can't be trusted: the folder is marked `imap.condstore_broken` and the
strategy planner sends it down the plain path from then on.

## The code

**File:** `crates/mrv-imap/src/messages/fetch_flags.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/messages/fetch_flags.rs:fetch_flags}}
```

**File:** `crates/mrv-sync/src/folder_sync/condstore_sync.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/condstore_sync.rs:condstore_sync}}
```

**What it does:** the unchanged check, then flags since our MODSEQ, new
mail up to `UIDNEXT`, and the expunge test.
**Why it's written this way:** the position is recorded last, so a sync
that fails half-way replays its changes next time instead of losing them.

**File:** `crates/mrv-sync/src/folder_sync/plain_sync.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/plain_sync.rs:plain_sync}}
```

**What it does:** new mail from the `UIDNEXT` range and the UID search,
expunges from the search, then every known flag re-read in chunks.

## Try it

```bash
cargo nextest run -p mrv-imap fetch_flags
cargo nextest run -p mrv-sync condstore_sync
cargo nextest run -p mrv-sync plain_sync
```

The CONDSTORE tests run against `Profile::Dovecot` with `ENABLE` and
`CONDSTORE` mixed in; the plain tests against `Profile::Dovecot` as it is,
one of them with `Fault::OmitUidNext` armed.
