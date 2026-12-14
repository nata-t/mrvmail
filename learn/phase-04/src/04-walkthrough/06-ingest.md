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

## How it's tested

`crates/mrv-mailbox/tests/ingest.rs`, against a real store:

- Three messages land with their references, tags (`$label1` becomes
  "Important"), sender names, blobs and one thread each, and the folder counts
  three messages with two unread.
- Importing the same three again adds nothing and announces nothing.
- The same message twice in one batch is stored once.
- A commit announces exactly the new IDs and the changed folder.
- 2,500 messages, more than two chunks, all land.

`crates/mrv-mailbox/tests/ingest_headers_only.rs`: a header-only message with
UID 4242 and modseq 9000001 lands with no blob, `body_state` 1, its server
flags without the runtime-only New bit, `HasRe` from its subject, and its tag.
