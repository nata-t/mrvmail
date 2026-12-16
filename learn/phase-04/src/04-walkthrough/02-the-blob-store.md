# The blob store

**In one sentence:** each raw message is compressed into its own file, named by
the blake3 hash of its bytes, and a write either lands completely or leaves
nothing behind.

**Where it lives:** `crates/mrv-store/src/blobs/` · decision 0003

## The idea

Thunderbird keeps a folder's messages in one mbox file and its index in a
separate `.msf` file. mrvmail splits the job the other way: SQLite holds every
header field (decision 0003), and each message body goes in its own file under
`blobs/`.

Naming a file by the hash of its contents gives three things for free:

- **Duplicates cost nothing.** The same message under three Gmail labels, or
  imported twice, hashes to one file.
- **Corruption is detectable.** Hash the bytes again and compare.
- **No naming conflicts.** Two writers never pick the same name for
  different content.

Files nest two levels deep by the first two bytes of the hash, so no folder
holds more than a few thousand files even with millions of messages:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/blobs/layout.rs:path_for}}
```

## Writing safely

A message may arrive in pieces (from an mbox reader, or later from IMAP). The
writer hashes and compresses each piece as it comes, into a temporary file:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/blobs/blob_writer.rs:blob_writer}}
```

Only `finish` makes the blob visible. It syncs the file to disk, then renames
it to its hash path; a rename within one file system is atomic, so readers see
either nothing or the complete file. If the hash path already exists, the same
bytes are already stored and the temporary file is deleted:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/blobs/blob_writer.rs:finish}}
```

Thunderbird's `MboxMsgOutputStream` follows the same rule for mbox files: it
remembers where the message started, and if the stream is closed without
`Finish()` it truncates the file back to that point. Ours gets rollback from
the temporary file: dropping a `BlobWriter` without finishing deletes it.

## Opening and reading

`BlobStore` wraps the folder. `Store::open` opens it as `blobs/` beside the
database file, so the data folder holds `mrvmail.sqlite` and `blobs/` side by
side. A write that never finished (the app was killed mid-import) leaves a
file in `tmp/`; it can't be referenced by any row, so opening deletes it:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/blobs/blob_store.rs:open_dir}}
```

Reading decompresses as it goes, so showing a 30 MB message with attachments
never needs the compressed and decompressed copies in memory at once. A hash
with no file is reported as `StoreError::BlobMissing` with the hash, not as a
bare "file not found".

## How it's tested

`crates/mrv-store/src/blobs/blob_writer_tests.rs`:

- A finished blob decompresses to exactly the input, its name is the blake3
  hash of that input, and `tmp/` is empty afterwards.
- A writer dropped halfway leaves no file in `tmp/` and no hash folder.
  Thunderbird has no test for its rollback, so this one is ours.
- Writing the same bytes twice keeps one file.
- Writing one byte at a time gives the same hash as one big write.

`crates/mrv-store/src/blobs/blob_store_tests.rs`:

- `put` then `get` (and streaming `open`) round-trips.
- The same bytes give one hash; different bytes give another.
- A leftover file and folder in `tmp/` are gone after reopening, and finished
  blobs are untouched.
- A 2 MB message streams through and compresses to under a tenth of its size.

## Making a batch durable at once

Syncing every blob, then its directory, costs two waits on the disk per
message. Importing 100,000 messages took 109 seconds on disk against 28 in
memory (`/tmp`, where syncing is free): most of import was waiting for the
disk.

Import doesn't need each blob durable on its own, only before its row
commits. So the batch path writes blobs without syncing, then makes the whole
batch durable with two `syncfs(2)` calls: one for the bytes, then the renames
to their hash paths, then one for the names:

```rust,ignore
{{#include ../../../../crates/mrv-store/src/blobs/batch.rs:settle}}
```

A blob still gets its name only after its bytes are on disk, so a crash can't
leave a truncated file under a real hash for a later import to trust. Ingest
prepares a chunk this way:

```rust,ignore
{{#include ../../../../crates/mrv-mailbox/src/ingest/prepare.rs:prepare_all}}
```

The same 100,000-message import then took 36 seconds on disk, instead of 109.
Single blobs (`BlobStore::put`) still sync on their own.

```rust,ignore
{{#include ../../../../crates/mrv-store/src/blobs/blob_store_tests.rs:settle_test}}
```
