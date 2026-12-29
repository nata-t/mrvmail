# QRESYNC

**In one sentence:** with QRESYNC, one `SELECT` tells us every message
that vanished and every flag that changed since the last sync, and the
rest is three small transactions.

**Where it lives:** `crates/mrv-imap/src/qresync/` ·
`crates/mrv-sync/src/folder_sync/qresync_sync.rs` ·
`crates/mrv-sync/src/folder_sync/incremental.rs`

## The idea

Thunderbird has no QRESYNC, so this part follows RFC 7162 §3.2 directly.
The client `ENABLE`s QRESYNC after the login (the session setup from Phase
8 does), then opens the folder with
`SELECT INBOX (QRESYNC (<uidvalidity> <modseq> <known-uids>))`. The server
replies with the usual `EXISTS` and `[HIGHESTMODSEQ]`, plus
`* VANISHED (EARLIER) 2:3` for the UIDs expunged since our MODSEQ and a
`* n FETCH (UID 4 FLAGS (\Seen) MODSEQ (…))` for each message changed
since. Passing our known UIDs lets the server leave out expunges of
messages we never had.

Applying the answer is three steps, each its own writer transaction so a
failure half-way leaves a consistent folder: vanished UIDs lose their
location and a message in no folder is deleted; flag updates with a newer
MODSEQ replace the server-owned bits and the keywords; `FETCH` entries for
UIDs we don't have are new mail and go through the same header batches as
the initial sync. Only then are `HIGHESTMODSEQ` and `UIDNEXT` stored, so a
crash replays the same changes next time rather than losing them.

Two answers stop the sync early. A different UIDVALIDITY means every
stored UID is void; nothing is written and the caller runs the reset
(9.6). `[NOMODSEQ]` means this folder keeps no MODSEQ; it is marked
`imap.condstore_broken` and takes the plain path from then on.

## The code

**File:** `crates/mrv-imap/src/qresync/select_qresync.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/qresync/select_qresync.rs:select_qresync}}
```

**File:** `crates/mrv-imap/src/qresync/vanished.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/qresync/vanished.rs:parse_vanished}}
```

**What it does:** both forms of `VANISHED`, singles and ranges, into a
`UidSet`; the `EARLIER` marker tells a replay from a live expunge
(Phase 10 uses the live form).

**File:** `crates/mrv-sync/src/folder_sync/qresync_sync.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/qresync_sync.rs:qresync_sync}}
```

**File:** `crates/mrv-sync/src/folder_sync/incremental.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/incremental.rs:apply_vanished}}
```

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/incremental.rs:apply_flag_updates}}
```

**What it does:** the two write steps the CONDSTORE and plain paths reuse.
**Why it's written this way:** a message can live in several folders
(Gmail labels), so a vanished UID removes a location and only an orphan is
deleted; flags replace exactly `MessageFlags::IMAP_SYNCED`, so local bits
like `HasRe` survive.

**File:** `crates/mrv-store/src/repos/messages/sync_writes.rs`

```rust
{{#include ../../../../crates/mrv-store/src/repos/messages/sync_writes.rs:apply_server_flags}}
```

```rust
{{#include ../../../../crates/mrv-store/src/repos/messages/sync_writes.rs:delete_messages}}
```

## Try it

```bash
cargo nextest run -p mrv-imap qresync
cargo nextest run -p mrv-sync qresync
```
