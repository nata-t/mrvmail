# Ingest

**In one sentence:** ingest turns raw messages into database rows in two
halves: parsing and blob writing run in parallel, then one write transaction
per thousand messages stores the rows.

**Where it lives:** `crates/mrv-mailbox/src/ingest/` · `crates/mrv-core/src/events.rs`

## The idea

Every way mail arrives (import now, IMAP sync, POP3 and Exchange later) ends in
the same place: messages that need to become rows in `messages`,
`message_locations`, `message_references`, `threads` and `tags`. Ingest is
that shared path, so every source gets the same parsing, deduplication and
events.

The work splits naturally:

- **Preparing** a message (parsing headers, hashing and compressing the bytes)
  is CPU work with no shared state, so it runs on all cores with rayon.
- **Committing** touches the database, which has exactly one writer
  (decision 0015), so it happens in batches on the writer thread.

## Preparing

`prepare_message` reads the headers with `mrv-mime`, writes the raw bytes to
the blob store, and works out the fields the list needs: the subject key and
`HasRe`, flags from Thunderbird's status headers plus any the source knew (a
maildir name's `:2,S`), tag keys, and the date with its fallbacks:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/ingest/prepare.rs:prepare_message}}
```

The blob is written here, before any row exists. If the app dies between the
two, the blob is an orphan that nothing points at; the garbage collector in
Phase 18 removes orphans older than a day, the same grace period git uses.

### Headers first

Servers describe messages before they send them: IMAP sync fetches headers
for thousands of messages and bodies only on demand. `from_headers` builds the
same `PreparedMessage` from parsed headers, server flags and keywords, with no
blob. It commits with `body_state = 1` and a NULL `blob_hash`, and its location
carries the server's UID and modseq:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/ingest/prepare.rs:from_headers}}
```

Both entry points share one builder, so a message gets the same subject key,
flags and date rules however it arrived. Runtime-only flags such as New are
dropped on the way in.

## Committing

`IngestBatch` collects prepared messages and where each goes, then commits them
a thousand at a time. A thousand rows per transaction keeps commits cheap, and
it means a flag change queued behind an import waits for one chunk, not the
whole import:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/ingest/ingest_batch.rs:commit}}
```

Inside each transaction, a message whose blob is already in the target folder
is skipped. That makes importing the same mailbox twice add nothing, and the
check also sees rows written earlier in the same chunk, so a file that holds
one message twice keeps one copy:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/ingest/commit.rs:commit_chunk}}
```

For now each message gets its own thread. Real threading arrives in 4.5, and
the line that creates the thread carries a `TODO(phase-4.5.6)` marking the spot.

Tags come from `X-Mozilla-Keys`. Thunderbird's five built-in keys get their
English names; any other keyword becomes a tag named after itself:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/repos/tags/tags_repo.rs:default_tags}}
```

## Events

When a batch lands, the rest of the app needs to know: the indexing pipeline
(Phase 15) and AI features start from `MessagesIngested`, and the sidebar
refreshes on `FolderCountsChanged`. But `CoreEvent` lives in `mrv-core`, which
sits above `mrv-mailbox`, so the mailbox can't name it. It reports through a
small trait instead:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/events.rs:mailbox_events}}
```

and the core's event bus implements it:

```rust,ignore
{{#include ../../../../crates/mrv-core/src/events.rs:mailbox_events_for_bus}}
```

`MessagesIngested` stays inside the core. After a large import it can list a
hundred thousand IDs, and the UI never receives big lists. The webview hears
`FolderCountsChanged` and refetches what it shows.

## The import driver

`import` ties the readers to ingest. It plans the folders a source becomes
(one for an mbox, `.eml` folder or maildir; the whole tree for Local Folders),
creates them under Local Folders (reusing any that exist), then runs two halves
at once: a blocking thread reads and prepares messages a chunk at a time, and
the async side commits each chunk as it arrives. A channel that holds two
chunks keeps reading just ahead of writing without filling memory:

```rust,ignore
{{#include ../../../../crates/mrv-import/src/importer/driver.rs:import}}
```

Progress is measured in bytes of source files, which is known before reading
starts, unlike the number of messages in an mbox. Cancelling stops between
chunks; whatever was committed stays, and running the import again skips it.

On a real 400 MB Thunderbird IMAP cache (three folders, 362 messages), the
import took a little over a second, and running it again added nothing. One
message turned out to be a byte-for-byte duplicate inside the same mbox and
was stored once. Messages in Sent and Drafts came in unread: those files carry
no `X-Mozilla-Status` header, because Thunderbird keeps an IMAP folder's flags
in its `.msf` summary. Reading `.msf` files is part of the full profile import
in Phase 29.

## From the terminal

`mrv import <path> --kind mbox|eml|maildir|tb-local` runs the same driver, with
a byte-based progress bar on stderr and a one-line summary on stdout. Ctrl+C
cancels after the current chunk:

```rust,ignore
{{#include ../../../../crates/mrv-cli/src/commands/import.rs:import_command}}
```

The command may run while the desktop app has the same data folder open. Two
things make that safe: every connection sets `busy_timeout`, so a second
process waits for the other's write instead of failing, and opening the blob
store only clears `tmp/` files older than an hour, so it never deletes a blob
the other process is writing at that moment.

## How it's tested

`crates/mrv-mailbox/tests/ingest.rs`, against a real store:

- Three messages land with their references, tags (`$label1` becomes
  "Important"), sender names, blobs and one thread each, and the folder counts
  three messages with two unread.
- Importing the same three again adds nothing and announces nothing.
- The same message twice in one batch is stored once.
- A commit announces exactly the new IDs and the changed folder.
- 2,500 messages, more than two chunks, all land.

`crates/mrv-import/tests/importer.rs` imports each source kind: an mbox named
`Inbox` (which gets the Inbox flag), the `.eml` and maildir fixtures (maildir
flags give two read, two unread), and a Local Folders tree with a subfolder and
an empty Trash. It also covers re-import, a cancelled import, progress ending
at the total size, and a file that isn't an mbox.

`crates/mrv-cli/tests/import.rs` runs the real `mrv` binary on a generated
1,000-message mbox: the first run prints `imported 1000, skipped 0 (1 folder)`,
the second `imported 0, skipped 1000 (1 folder)`, and a missing path fails
with a message instead of importing nothing.

`crates/mrv-mailbox/tests/ingest_headers_only.rs`: a header-only message with
UID 4242 and modseq 9000001 lands with no blob, `body_state` 1, its server
flags without the runtime-only New bit, `HasRe` from its subject, and its tag.
