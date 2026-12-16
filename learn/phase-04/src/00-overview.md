# Overview

Phase 4 replaces the demo mailbox with real, local mail. Messages come in from
an mbox, a folder of `.eml` files, a maildir or a copy of Thunderbird's Local
Folders; the core stores them, threads them, and serves the list in windows
of rows, so a folder of 200,000 messages opens and scrolls like one of 30.

## What we built

- **The store:** SQLite in WAL mode with one writer actor and a read pool,
  and a content-addressed blob store for raw messages (migrations 0401–0403).
- **Parsing:** headers decoded with Thunderbird's rules: encoded words,
  undeclared charsets, NFC, `References` and `Re:` handling.
- **Importers:** mbox (with `From ` line checks and `>From` unescaping), eml,
  maildir with its flags, and Thunderbird's Local Folders with `.sbd`
  subfolders and special folders.
- **Ingest:** parse on many threads, write blobs, commit rows in chunks, and
  announce `MessagesIngested`. Re-importing the same mail skips it.
- **Threading:** JWZ, batch and incremental, kept equal by a property test.
- **Live views:** filters, six sorts, threads, group headings and windows by
  position, rebuilt when new mail matches.
- **Jobs:** a durable queue that runs imports in the background, retries,
  resumes after a crash and reports progress to the import dialog.
- **The list:** a virtual list over the core's windows, with skeleton rows,
  open and closed threads, and date groups.
- **Budgets:** a generated 500,000-message corpus and the first baseline.

## The demo in five steps

1. Generate a corpus: `mrv corpus generate --messages 100000 --folders 1 --seed 42 --out .devdata/corpus100k`.
2. `just dev`, Ctrl+K, "Import mail", choose "Mbox file" and the generated
   `Inbox.mbox`. The dialog shows a progress bar while a job imports it.
3. Local Folders shows the Inbox with its counts. Open it: rows appear at
   once, and dragging the scrollbar to the middle fills in within a frame or
   two.
4. Open the sort menu and choose Subject, then Threaded, then "Group by sort"
   with Date. Press `*` to open every thread and `\` to close them.
5. Import the same file again: nothing is added, and every message is
   counted as skipped.

## Screenshots

The 100,000-message Inbox in the release app:

![The Inbox with 100000 messages: Local Folders in the sidebar, the message list with sender, subject and date, and the reader's empty state](images/list-100k.png)

Threaded, with every thread open (`*`): each thread row shows its count and
a toggle, and its messages are set in below it, oldest first:

![The same list threaded: thread rows with counts 4 and 10 and their messages indented below](images/threads.png)

Grouped by date, where 2026 ends and 2025 begins:

![The list grouped by date, showing the 2025 heading with its count of 10657 between January 2026 and December 2025 rows](images/date-groups.png)

The import dialog, from the Switch from Evernote page's option cards:

![The Import mail dialog with four source cards (Thunderbird folders, Mbox file, Maildir, Saved messages), a folder field and Start import](images/import-dialog.png)

## The budgets

On the standard 500,000-message corpus (100 folders, 200,000 in the Inbox),
on an i7-1265U laptop plugged in with the "performance" profile:

| Budget | Measure | Result | Limit |
|---|---|---|---|
| B1 | Cold start: page load to first rows | 373 ms | 600 ms |
| B2 | Warm start: page load to first rows | 360 ms | 400 ms |
| B3 | Open the 200k Inbox (first window) | 5.5 ms | 100 ms |
| B4 | Scroll the 200k Inbox | 60 fps, worst 22 ms | 60 fps, ≤ 32 ms |
| B4b | Scrolling on battery, "balanced" (100k corpus) | 57.7 fps median, worst 52 ms | ≥ 50 fps, ≤ 66 ms |
| B5 | Change sort or threading | 129 ms | 300 ms |
| B7 | Import 500,000 messages | 125.5 s | 300 s |

How each was measured, and what it took, is in
[Corpus and benchmarks](04-walkthrough/12-corpus-and-benchmarks.md).
