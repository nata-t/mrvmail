# The first header sync

**In one sentence:** a new folder's headers arrive newest first, in batches
sized by the connection's speed, through the same ingest path as an import,
and a sync cut short picks up where it stopped.

**Where it lives:** `crates/mrv-imap/src/messages/fetch_headers.rs` ·
`crates/mrv-imap/src/messages/select.rs` · `crates/mrv-sync/src/imap_backend/messages.rs` ·
`crates/mrv-sync/src/folder_sync/initial_sync.rs` · `crates/mrv-sync/src/folder_sync/snippets.rs`

## The idea

Thunderbird's `FolderHeaderDump` fetches one `UID FETCH` per group of UIDs,
asking for `RFC822.SIZE FLAGS` and `BODY.PEEK[HEADER.FIELDS (…)]` with its
`IMAP_ENV_AND_DB_HEADERS` list. We ask for `ENVELOPE` instead of the first
half of that list (the server has already parsed those fields) and keep the
second half, minus `Newsgroups` and `Received`, plus the two list headers
Views will need. `BODYSTRUCTURE` comes along so the list can show the
attachment icon before any body is downloaded.

The sync itself is three commands and a loop. `SELECT` gives UIDVALIDITY,
which is pinned in the sync state before anything else is written. `UID
SEARCH ALL` gives the server's UIDs; subtracting the UIDs already in
`message_locations` gives what is left to fetch. That difference is what
makes an interrupted sync resume: nothing is remembered about progress, the
database simply knows which messages it has. The batches run from the
highest UID down, so the newest mail is on screen first, and each batch is
one `IngestBatch`, so threading and the `MessagesIngested` event behave as
they do for an import.

## The code

**File:** `crates/mrv-imap/src/messages/fetch_headers.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/messages/fetch_headers.rs:header_fields}}
```

```rust
{{#include ../../../../crates/mrv-imap/src/messages/fetch_headers.rs:fetch_headers}}
```

**What it does:** one command per batch, returned as a stream so the caller
reads items as they are parsed. A `FETCH` for a message outside the batch,
which a server may send unsolicited, is dropped.
**Why it's written this way:** the fake server can answer `NO`, and the
stream ends with that error rather than with half a batch.

**File:** `crates/mrv-imap/src/messages/select.rs`

```rust
{{#include ../../../../crates/mrv-imap/src/messages/select.rs:select_mailbox}}
```

**What it does:** opens the mailbox the way the mode asks and reads the
codes. A missing `[UIDNEXT]` stays `None`, the rule from
`nsImapMailFolder::UpdateImapMailboxInfo`.

**File:** `crates/mrv-sync/src/imap_backend/messages.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/imap_backend/messages.rs:selected}}
```

**What it does:** every message call gets a pooled connection with the
folder selected; the pool prefers one that already is.
**Why it's written this way:** `FETCH` and `SEARCH` only mean something in
the selected mailbox, and a connection may come back from the pool with
another folder open.

**File:** `crates/mrv-sync/src/folder_sync/initial_sync.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/initial_sync.rs:initial_sync}}
```

**What it does:** the three commands and the loop described above; each
batch is timed and fed to the adaptive size, and a `SyncProgress` event
goes out per batch.
**Why it's written this way:** `uid_next` and `highest_modseq` are written
only at the end, so the incremental strategies start from a folder that is
known to be complete.

**File:** `crates/mrv-sync/src/folder_sync/snippets.rs`

```rust
{{#include ../../../../crates/mrv-sync/src/folder_sync/snippets.rs:fill_snippets}}
```

**What it does:** the list snippet for messages whose bodies aren't here
yet, from the first 2 KiB of each body plus its content headers (the
`kBodyStart` fetch), fifty messages per command.
**Why it's written this way:** the two pieces parse as a small message, so
the Phase 4 snippet code decodes quoted-printable and drops quotes and
signatures without a second implementation.

## Try it

```bash
cargo nextest run -p mrv-imap fetch_headers
cargo nextest run -p mrv-sync initial_sync
cargo nextest run -p mrv-sync snippets
```

The initial sync test loads 5,000 messages into the fake server and checks
that the first committed batch holds the highest UIDs; a second test cuts
the connection after one batch and resumes.
