# Phase 4: Local store and mailbox import

> Part B: Local mail engine · Previous: [Phase 3](phase-03-app-shell.md) · Next: [Phase 5](phase-05-message-reader.md)

## Goal and visible result

**Goal:** Build the local mail engine:

- the SQLite store with a writer actor and a read pool, and the blob store;
- header parsing, importers for mbox, eml, maildir and Thunderbird "Local Folders";
- JWZ threading and live views that hand the UI windows of rows;
- a durable job queue;
- the benchmark corpus and the first budget numbers.

**Visible result:**

1. Run `mrv corpus generate --messages 100000 --folders 1 --seed 42 --out .devdata/corpus100k`.
2. Run `just dev`. Open the palette and choose "Import mail…". Pick the generated mbox. A dialog shows a progress bar.
3. When it finishes, "Local Folders" in the sidebar shows the imported folder with its counts.
4. Open it. Scrolling 100,000 rows is smooth. Switching to "Subject" sort, to threads, or to date groups ("Today", "Yesterday", "Last 7 days", years) answers at once.

`mrv import` does the same from a terminal. `bench/baseline.json` holds the
first numbers for B1–B5 and B7.

## Pre-phase checklist

- [x] Phase 3 is marked done in `plan/README.md`.
- [x] At least 20 GB of free disk for the 500k corpus, its import and the benchmarks (`.devdata/` is gitignored). **Checked 2026-12-14:** 82 GB free.
- [x] **User action (optional):** point the agent at a real mbox file or a copy of a Thunderbird `Mail/Local Folders` directory to try. Real mail is never committed and never copied into fixtures. **Done 2026-12-14:** copies of a Local Folders directory (empty) and an IMAP offline store (387 MB: `INBOX`, `INBOX.sbd/Drafts`, `INBOX.sbd/Sent`) are in `.devdata/tb-local/`.
- [x] **User decision:** confirm that `subject_key` strips only reply prefixes (`Re:`, `Re[2]:`, localized forms) as Thunderbird does, not `Fwd:`. 06-data-model's comment says "Re:/Fwd:"; this phase follows Thunderbird and logs the change. **Answered 2026-12-14:** reply prefixes only.
- [x] Read every file in "Thunderbird reference files" below.
- [x] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`. **Done per surface as each was built:** every UI file names its references (`check_work.py` clean), and the catalogue records `date-group-header`, `import-wizard`, the thread toggle (`missing-reference`) and `folder-tree`.
- [x] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 4` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).
  **Done with the Figma budget rationed (user's choice):** Figma was read only where `catalog.md`, `figma-values.md` and `figma-export/` had nothing: "Switch from Evernote" for the import dialog (3 calls, 2026-12-14). The list surfaces came from the screenshots and the values already exported.

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/db/panorama/src/DatabaseCore.cpp` | `CreateNewDatabase`, the one shared connection, SQL functions registered with `CreateFunction` (`date_group`, `address_format`) | **Copy** the single-writer reasoning; compute date groups in Rust instead of SQL |
| `TB/mailnews/db/panorama/src/LiveView.cpp` | `SelectMessages` (column list, `GROUP BY threadId` with `MAX(date)`, the `flags & Read` and `~flags & Marked` sort tricks), `CountMessages`, `SelectMessagesInGroup`, `Matches` | **Copy** the SQL shapes. **Simplify**: keep an ordered key list and serve windows, instead of selecting everything |
| `TB/mailnews/db/panorama/src/LiveViewFilters.cpp`, `LiveViewFilters.h` | `SingleFolderFilter`, `MultiFolderFilter`, `TaggedMessagesFilter`, `UnreadMessagesFilter`, `FlaggedMessagesFilter`, `DateRangeFilter`, `ConversationFilter` | **Copy** the filter set; **Skip** `VirtualFolderFilter` until Phase 12 |
| `TB/mailnews/db/panorama/public/nsILiveView.idl` | `SortColumn`, `Grouping`, `DATE_GROUP_*` constants | **Copy** |
| `TB/mailnews/db/panorama/src/DatabaseUtils.cpp` | `GroupedByDateFunction::OnFunctionCall`: future (30-minute grace), today, yesterday, 7 days, 14 days, then year | **Copy** |
| `TB/mailnews/db/panorama/content/LiveViewDataAdapter.mjs` | How the UI asks for rows and groups | **Simplify**: window by offset and limit |
| `TB/mailnews/db/msgdb/src/nsMsgDatabase.cpp` | `ThreadNewHdr`: references from the last to the first, the "reply to itself" guard, subject threading only without strict threading and with `HasRe`, then `GetThreadForMessageId` (correct threading), then a new thread | **Copy** the order inside JWZ |
| `TB/mailnews/mailnews.js` | `mail.strict_threading` (true), `mail.correct_threading` (true), `mail.thread_without_re` (false) | **Copy** the defaults |
| `TB/mailnews/mime/src/MsgSubjectUtils.cpp` | `StripSubjectReplyPrefixes`, `ReplyPrefixLength` (`Re[2]:`, `Re(3):`, localized prefixes, whitespace and `\v`) | **Copy** |
| `TB/mailnews/base/src/MailHeaderParsing.cpp` | `ParseRawMailHeaders`: From before Sender, multiple To/Cc/Bcc joined, recipients fallback, In-Reply-To fallback, first Received date, `X-Mozilla-Status`/`Status`, `X-Mozilla-Keys` | **Copy** which fields go to the database |
| `TB/mailnews/base/src/MboxMsgInputStream.cpp` | `MboxParser`: missing first `From ` line is an error, `IsReallyReallyFromLine` (a `From ` line followed by two header lines), `>From` unescaping, the dropped blank line before a separator | **Copy** |
| `TB/mailnews/base/src/MboxMsgOutputStream.cpp` | `Finish()` commits; `Close()` without `Finish()` rolls back | **Copy** for blob writes |
| `TB/mailnews/local/src/nsMsgBrkMBoxStore.cpp` | `DiscoverChildFolders`: children in `<name>.sbd/` | **Copy** for Local Folders import |
| `TB/mailnews/local/src/nsMsgLocalStoreUtils.cpp` | `nsShouldIgnoreFile` (`.msf`, `.sbd`, `msgFilterRules.dat`, `popstate.dat`, feed files, dotfiles) | **Copy** |
| `TB/mailnews/local/src/nsLocalMailFolder.cpp` | `kDefaultFolders`: Inbox, Sent, Drafts, Templates, Trash, Unsent Messages, Junk, Archives and their flags | **Copy** |
| `TB/mailnews/local/src/nsMsgMaildirStore.cpp` | `cur/` and `tmp/` handling | **Simplify**: read `cur/` and `new/` only |
| `TB/mailnews/base/public/nsMsgMessageFlags.idl`, `nsMsgFolderFlags.idl` | Bit values, `RuntimeOnly` | **Copy** the values |
| `TB/mail/base/content/widgets/tree-view.mjs` | Fixed `ROW_HEIGHT`, a tolerance buffer filled while idle | **Copy** the idea |
| `TB/mailnews/db/panorama/src/Thread.cpp` | Panorama's threading shortcut | **Skip**; we use full JWZ |

**Thunderbird tests to port:**

- `TB/mailnews/db/panorama/test/xpcshell/test_liveViewSQL.js` (every clause) and `test_liveView.js` (`testInitWith*`, `testSort`, `testEmojiCharacters`).
- `TB/mailnews/db/panorama/test/xpcshell/test_messageIngestion.js` (`testSender`, `testRecipients`, `testSubject`).
- `TB/mailnews/db/msgdb/test/unit/test_references_parsing.js` and `test_subject.js`.
- `TB/mailnews/base/test/gtest/TestStripSubjectReplyPrefixes.cpp`.
- `TB/mailnews/base/test/gtest/TestMsgMboxRead.cpp` (all six tests, with the buffer sizes 1, 3 and 4096) using cases from `MboxTestData.cpp`. Thunderbird has no test for `MboxMsgOutputStream::Close()` rolling back (`TestMsgMboxWrite.cpp` `BadMessages` only round-trips headerless messages), so 4.2.2 writes its own.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `inbox-list`, `inbox-row` | 4.8.2–4.8.4 | Virtual rows, skeleton rows while a page loads, thread rows |
| `date-group-header` | 4.8.4 | Today, Yesterday, Last 7 days, Last 14 days, years, Future |
| `list-header` | 4.8.4 | Adds "Group by sort" |
| `folder-tree`, `sidebar-item` | 4.8.5 | Nested Local Folders with counts |
| `dialog`, `import-wizard` | 4.7.5 | Import dialog: source choice, progress, done, error (migration flow from usage row U13) |
| `toast` | 4.7.5 | "Imported N messages" |
| `loading-state`, `error-state`, `empty-state` | 4.7.5, 4.8.3 | Page loading, import failed, empty folder |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 4` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U13** migration flow (Switch from Evernote); **U15** grouped lists (Careers); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/0401_mail_core.sql`: the "Phase 4: local mail"
block of [06-data-model.md](../foundations/06-data-model.md), copied byte for
byte: `accounts`, `folders`, `folder_properties`, `messages`,
`message_locations` (and `message_locations_uid`), `message_references`,
`threads`, `message_properties`, `attachments`, `tags`, `message_tags`, `jobs`,
and the indexes `messages_thread`, `messages_date`, `messages_rfc_id`,
`message_locations_message`, `jobs_claim`.

`crates/mrv-store/migrations/0402_threading.sql` (new; report it for 06-data-model):

```sql
-- JWZ keeps a parent per message, like Panorama's threadParent column.
ALTER TABLE messages ADD COLUMN thread_parent_id INTEGER REFERENCES messages(id) ON DELETE SET NULL;
CREATE INDEX messages_thread_parent ON messages(thread_parent_id);
-- "Which messages reference this Message-ID?" (correct threading, placeholder siblings)
CREATE INDEX message_references_ref ON message_references(ref_rfc_id);
-- Subject threading when mail.strict_threading is off
CREATE INDEX messages_subject_key ON messages(account_id, subject_key);
```

`crates/mrv-store/migrations/0403_import_indexes.sql` (added in 4.1.5):

```sql
CREATE INDEX messages_blob_hash ON messages(blob_hash) WHERE blob_hash IS NOT NULL;
CREATE UNIQUE INDEX folders_top_level_name ON folders(account_id, name) WHERE parent_id IS NULL;
```

Settings keys read (scope `app`): `threading.strict`, `threading.correct`,
`threading.without_re`, `threading.localized_re`.

## Sub-phases and steps

### 4.1 SQLite store and migrations

**Outcome:** All writes go through one writer actor; reads use a pool of four
connections; repositories exist per domain.

- [x] **4.1.1 Add migrations 0401 and 0402.** Register both in `src/db/migrate.rs`.
  **Check:** `crates/mrv-store/tests/schema.rs` snapshots `sqlite_master` with insta.
- [x] **4.1.2 Build the writer actor.** This moves `TODO(phase-4.1.2)` to `TODO(phase-4.1.6)`, where the store switches over.
  - `crates/mrv-store/src/writer/actor.rs`: a dedicated thread owns the only write connection. It receives `WriteJob` boxes from a bounded `tokio::sync::mpsc` channel (256) and runs each one in a `BEGIN IMMEDIATE` transaction.
  - `writer/handle.rs`: `WriterHandle::write(f) -> Result<T, StoreError>` replies through a `oneshot`.
  - Write `plan/decisions/0015-store-writer-and-read-pool.md` (Panorama's one-connection reasoning; avoids `SQLITE_BUSY`).

  **Check:** a test runs 1,000 concurrent writes and asserts they all land in order.
- [x] **4.1.3 Build the read pool.**
  - `crates/mrv-store/src/read_pool/pool.rs`: four connections with `PRAGMA query_only=ON`. A `tokio::sync::Semaphore` gates them, and `ReadPool::read(f)` runs `f` in `spawn_blocking`.
  - `read_pool/collation.rs` registers the `locale` collation on every connection: NFC, then case-folded comparison. Panorama uses ICU (`COLLATE locale`); revisit in 31.4.

  **Check:** WAL lets reads proceed during a long write (test).
- [x] **4.1.4 Add flag types and the account and folder repositories.**
  - `crates/mrv-types/src/flags/message_flags.rs` and `folder_flags.rs`: `bitflags` with the values from the two `.idl` files, plus `MessageFlags::RUNTIME_ONLY`.
  - `crates/mrv-store/src/repos/accounts/`: `insert_account`, `find_local_account`.
  - `repos/folders/`: `insert_folder`, `folder_tree(account_id)`, `set_folder_counts`.

  **Check:** `cargo nextest run -p mrv-store repos::folders`.
- [x] **4.1.5 Add the message and thread repositories.**
  - `repos/messages/`: `insert_message`, `insert_location`, `insert_references`, `message_ids_in_folder_with_blob`.
  - `repos/threads/`: `insert_thread`, `update_thread_stats`, `delete_thread`.

  **Check:** repository tests with a temp store from `mrv-testkit::TempDataDir`.
- [x] **4.1.6 Rewire the store.** `Store { writer, readers }` replaces the
  mutex; 4.2.3 adds `blobs`. The settings repository from 3.1.1 uses the writer
  and the pool, so `SettingsService::get`/`set`, `Core::info` and
  `Core::optimize` become async, as do the Tauri commands that call them and
  `mrv info` (on a tokio runtime).
  **Check:** `cargo nextest run --workspace`.
- [x] **4.1.7 Commit.** `feat(store): writer actor, read pool and mail schema`.

### 4.2 Blob store

**Outcome:** Raw messages are stored once, compressed, named by content hash,
and a failed write leaves nothing behind.

- [x] **4.2.1 Lay out blobs.** `crates/mrv-store/src/blobs/blob_hash.rs`:
  `BlobHash([u8; 32])` with hex `Display` and `FromStr`. `blobs/layout.rs`:
  `path_for(root, hash)` → `blobs/ab/cd/<hex>.eml.zst`. **Check:** unit tests.
- [x] **4.2.2 Write blobs safely.** `blobs/blob_writer.rs`: `BlobWriter`
  streams bytes into a blake3 hasher and a zstd level-3 encoder writing
  `blobs/tmp/<random>`.
  - `finish()` flushes and fsyncs, then renames the file to its hash path. If that path already exists, it deletes the temp file instead (dedupe).
  - Dropping the writer without `finish()` deletes the temp file, the same as `MboxMsgOutputStream::Close()` rolling back.

  **Check:** a test drops a half-written writer and finds no file (our own test; Thunderbird has none for rollback).
- [x] **4.2.3 Read and sweep.** `blobs/blob_store.rs`: `put(&[u8]) -> BlobHash`,
  `open(hash) -> impl Read`, `get(hash) -> Vec<u8>`, `exists(hash)`. On open, the
  store empties `blobs/tmp/`. `Store` gains its `blobs` field here. **Check:** round-trip test and a same-bytes
  dedupe test.
- [x] **4.2.4 Commit.** `feat(store): content-addressed blob store`.

### 4.3 MIME header parsing

**Outcome:** `mrv-mime` turns raw header bytes into the fields the database
stores, decoded and normalized the way Thunderbird does.

- [x] **4.3.1 Create `crates/mrv-mime` and parse header fields.**
  - Write `plan/decisions/0016-mime-and-charset-libraries.md`: `mail-parser`, `encoding_rs`, `chardetng` (the detector behind Thunderbird's `MIME_detect_charset`) and `unicode-normalization`.
  - `src/headers/parse.rs`: `parse_headers(raw: &[u8]) -> ParsedHeaders`, following `ParseRawMailHeaders`:
    - From wins over Sender. Multiple To, Cc and Bcc headers are joined with commas.
    - Recipients fall back from To to Cc, then to the first newsgroup.
    - Use the first Message-ID. References, or In-Reply-To's first ID if References is missing.
    - `Priority` and `X-Priority` mean the same thing.
    - The date comes from Date, then from the first Received header, then from import time.
    - The charset comes from Content-Type. `multipart/mixed` sets `HAS_ATTACHMENT_HINT`.

  **Check:** unit tests per rule.
- [x] **4.3.2 Decode and normalize.** `headers/decode.rs`: RFC 2047 words through
  `mail-parser`. Raw 8-bit bytes are UTF-8 when valid, else the Content-Type
  charset, else the `chardetng` guess. Every string is NFC-normalized.
  **Check:** `crates/mrv-mime/tests/message_ingestion.rs` ports `testSender`,
  `testRecipients` and `testSubject`, including the decomposed-characters case.
- [x] **4.3.3 Read Thunderbird's status headers.** `headers/mozilla_status.rs`:
  `X-Mozilla-Status` (4 hex digits, minus `RUNTIME_ONLY`), `X-Mozilla-Status2`
  (8 hex digits), Berkeley `Status:` (`R`/`O` read, `N`/`U` unread) and
  `X-Mozilla-Keys` → tag keys. **Check:** unit tests.
- [x] **4.3.4 Parse message IDs.** `headers/message_ids.rs`:
  `parse_identification_fields(&str) -> Vec<String>`. **Check:** every case
  from `test_references_parsing.js` as a table test.
- [x] **4.3.5 Strip reply prefixes.** `src/subject/strip_re.rs`:
  `strip_reply_prefixes(subject, localized: &[String]) -> (String, bool)` ports
  `StripSubjectReplyPrefixes` and `ReplyPrefixLength`. A `true` result sets
  `MessageFlags::HAS_RE`. `subject_key` is the stripped subject.
  `threading.localized_re` holds the localized prefixes (`mailnews.localizedRe`): comma-separated, matched case-sensitively, empty by default as in en-US. The built-in `Re` matches in any case.
  **Check:** the tables from `TestStripSubjectReplyPrefixes.cpp` and
  `test_subject.js`.
- [x] **4.3.6 Commit.** `feat(mime): header parsing and decoding`.

### 4.4 Importers (mbox, eml, maildir)

**Outcome:** `mrv import` reads all four source kinds into a "Local Folders"
account and emits `CoreEvent::MessagesIngested`.

- [x] **4.4.1 Read mbox.** `crates/mrv-import/src/mbox/` with:
  - `from_line.rs`: `is_from_line`, plus `is_really_from_line`, which needs the `From ` line followed by two header-like lines;
  - `unescape.rs`: removes one `>` from lines matching `^>+From `;
  - `reader.rs`: `MboxReader<R: BufRead>` yields `MboxMessage { envelope_sender, envelope_date, offset, raw }`. A file that doesn't start with `From ` is `ImportError::MboxMalformed`. The blank line before a separator is dropped.

  **Check:** `crates/mrv-import/tests/mbox_read.rs` ports `TestMsgMboxRead.cpp`, each case read with `BufReader` capacities 1, 3 and 4096.
- [x] **4.4.2 Read eml and maildir.** `eml/reader.rs` takes one `.eml` file or a
  directory (sorted by name). `maildir/reader.rs` reads `cur/` and `new/`, and
  maps the `:2,` info letters `S`→Read, `R`→Replied, `F`→Marked, `P`→Forwarded.
  **Check:** fixture tests in `crates/mrv-testkit/fixtures/maildir/`.
- [x] **4.4.3 Walk Thunderbird Local Folders.** `tb_local_folders/walk.rs`:
  every file is an mbox folder, and children live in `<name>.sbd/`. Skip names
  that `nsShouldIgnoreFile` skips, and every `.msf`. Names from
  `kDefaultFolders` get their folder flags. Returns `Vec<ImportFolder { path,
  name, parent, flags }>`. **Check:** a fixture tree with `Inbox`, `Inbox.sbd/Work`
  and `Trash.msf` gives two folders with the right flags.
- [x] **4.4.4 Ingest in `mrv-mailbox`.** Create `crates/mrv-mailbox`.
  - `src/ingest/prepare.rs`: `prepare_message(raw) -> PreparedMessage` (headers, blob hash, compressed bytes). It runs on a `rayon` pool.
  - `ingest/ingest_batch.rs`: `IngestBatch::commit(&WriterHandle) -> Vec<MessageId>` writes up to 1,000 messages per transaction:
    - `messages`, `message_locations`, `message_references`;
    - tags upserted from `X-Mozilla-Keys`;
    - folder counts.
  - A blob already in the same folder is skipped, so importing twice adds nothing.
  - Each message gets its own thread for now (`TODO(phase-4.5.6)`).
  - After commit, emit `CoreEvent::MessagesIngested { ids }` (the AI hook from 09-ai-readiness) and `FolderCountsChanged`.

  **Check:** `crates/mrv-mailbox/tests/ingest.rs` (counts, idempotent re-import, event emitted).
- [x] **4.4.4a Accept header-only input and server locations.** Later backends
  (Phases 9, 19, 21, 33) get headers before bodies. In `src/ingest/prepare.rs` add
  `PreparedMessage::from_headers(HeaderOnlyMessage, &PrepareContext) -> PreparedMessage` (the context gives the localized reply prefixes and the receive time), where
  `HeaderOnlyMessage { headers: ParsedHeaders, flags: MessageFlags, keywords: Vec<String>, size: u64 }`;
  the result has no blob, so commit writes `body_state = 1` and `blob_hash = NULL`.
  `IngestBatch::push(PreparedMessage, LocationInput { folder, remote_uid: Option<u32>, modseq: Option<u64> })`
  adds one message; local import passes `None` for both. These are the only ingest
  entry points; there is no separate `ingest_batch` function. **Check:** `cargo nextest run -p mrv-mailbox ingest_headers_only`.
- [x] **4.4.5 Add the import driver.** `mrv-import/src/importer/`:
  `import(mailbox: &MailboxService, source: &ImportSource, sink: &dyn ProgressSink, cancel: &CancelToken)
  -> Result<ImportReport, ImportError>`. `ImportSource` is `Mbox`, `Eml`,
  `Maildir` or `TbLocalFolders`. It creates folders under
  `MailboxService::ensure_local_account()`. **Check:** an integration test
  imports each fixture kind.
- [x] **4.4.6 Add the CLI command.** `crates/mrv-cli/src/commands/import.rs`:
  `mrv import <path> --kind mbox|eml|maildir|tb-local [--data-dir]` with an
  `indicatif` progress bar and a summary. **Check:** importing a 1,000-message
  fixture prints `imported 1000, skipped 0` (followed by the folder count).
- [x] **4.4.7 Commit.** `feat(import): mbox, eml, maildir and local folders import`.

### 4.5 Threading (JWZ)

**Outcome:** Messages are threaded by a real JWZ algorithm in Thunderbird's
lookup order. Ingest in any order gives the same threads.

- [x] **4.5.1 Add threading preferences.** `crates/mrv-mailbox/src/threading/prefs.rs`:
  `ThreadingPrefs { strict: true, correct: true, without_re: false }` read from
  settings with `mailnews.js` defaults. Write
  `plan/decisions/0017-threading.md`. **Check:** unit test for defaults.
- [x] **4.5.2 Write batch JWZ with placeholder containers.**
  `threading/jwz/container.rs`, `build.rs`, `prune.rs`, `subject_group.rs`.
  - Build: one container per Message-ID, filling a placeholder if one exists. A duplicate Message-ID gets a synthetic ID.
  - Link each References chain in order, never creating a loop. The last reference becomes the parent. Drop a reference to the message's own ID (the "reply to itself" guard).
  - Prune:
    - drop empty leaf placeholders;
    - an empty container with one child is replaced by that child;
    - an empty root with several children stays as the thread root (`threads.root_message_id` NULL).
  - Subject grouping runs only when `!strict`, and only for `HAS_RE` subjects unless `without_re`.

  **Check:** unit tests for a missing parent with two replies (siblings under one placeholder), loops, duplicate IDs, and out-of-order input.
- [x] **4.5.3 Thread incrementally during ingest.** `threading/incremental/`
  runs inside the ingest transaction, one step at a time, in `ThreadNewHdr`'s
  order:
  1. `lookup.rs`: the nearest reference that resolves to a message gives the parent and the thread.
  2. Otherwise, another message that references one of the same missing IDs gives the thread, with no parent (placeholder siblings).
  3. If `!strict`: subject threading through `messages_subject_key`.
  4. `reparent.rs`: if `correct`, messages that reference this Message-ID get it as their parent when it is now their nearest present ancestor.
  5. Otherwise, a new thread.

  `merge.rs`: `merge_threads(tx, keep, absorb)` moves rows and deletes the absorbed thread. **Check:** unit tests for each step.
- [x] **4.5.4 Keep thread rows current.** Collect the touched thread IDs per
  batch and recompute `message_count`, `unread_count`, `last_date`,
  `root_message_id` and `subject_key` once per batch. **Check:** counts match a
  full recount in a test.
- [x] **4.5.5 Prove order independence.** `crates/mrv-mailbox/tests/prop_threading.rs`
  (proptest) generates reply trees with missing messages, ingests them in random
  orders, and asserts the thread partition and parent map equal batch JWZ on the
  same set (1,000 cases; some replies with trimmed `References`, where only the grouping is compared). **Check:** `cargo nextest run -p mrv-mailbox prop_threading`.
- [x] **4.5.6 Wire threading in.** Replace `TODO(phase-4.5.6)` in ingest. Add
  `mrv threads rebuild --account <id>`, which reruns batch JWZ after a
  preference change. **Check:** `crates/mrv-mailbox/tests/ingest_threads.rs`
  imports the threads fixture and gets the thread count in its manifest.
- [x] **4.5.7 Commit.** `feat(mailbox): jwz threading with thunderbird lookup order`.

### 4.6 Live view queries

**Outcome:** The view contract from 3.1.4 is real. The core keeps an ordered key
list for each open view and serves windows of rows.

- [x] **4.6.1 Port the filters.** `crates/mrv-mailbox/src/live_view/filter.rs`:
  `ViewFilter::from_spec(&ViewSpec)` gives `sql_clause() -> (String, Vec<Value>)`
  and `matches(&MessageMeta) -> bool` (`LiveView::Matches`). Write
  `plan/decisions/0018-live-view-windowing.md`. **Check:**
  `crates/mrv-mailbox/tests/live_view_sql.rs` ports every `test_liveViewSQL.js`
  clause, adapted to our columns.
- [x] **4.6.2 Build the key queries.** `live_view/order_query.rs`:
  `key_query(filter, options) -> String`, following `SelectMessages`:
  - Unthreaded orders by the sort column, with `id` as the tie-breaker.
  - Threaded groups by `thread_id` and orders by `MAX(date)`.
  - Read sorts on `flags & 1`; Starred on `~flags & 4`.
  - Subject sorts on `subject_key COLLATE locale`.

  **Check:** insta snapshots of the SQL for each sort and grouping.
- [x] **4.6.3 Add date groups.** `live_view/date_group.rs`:
  `date_group(ts, now, tz: &jiff::tz::TimeZone) -> DateGroup` ports `GroupedByDateFunction`:
  - `Future` is more than 30 minutes ahead;
  - then `Today`, `Yesterday`, `LastSevenDays`, `LastFourteenDays`;
  - otherwise `Year(y)`.

  **Check:** fixed-clock tests, including a DST change day.
- [x] **4.6.4 Build the view.** `live_view/view.rs`:
  `LiveView { spec, options, keys: Vec<RowKey>, expanded: HashSet<ThreadId> }`,
  where `RowKey` is `Message`, `Thread` or `Group`. `rebuild(&ReadPool)` runs
  the key query.
  - Threaded mode inserts an expanded thread's messages after its row, oldest first (`SelectMessagesInGroup`).
  - Grouped mode inserts a header key before each group.

  **Check:** unit tests on an in-memory store.
- [x] **4.6.5 Serve windows.** `live_view/window.rs`: `fetch_window(&keys[range])`
  makes one `WHERE id IN rarray(?)` query (rusqlite `array` feature), puts the
  rows back in key order, and builds `ThreadRow`s from `threads`. **Check:** a
  window in the middle of a 10k fixture matches a full select.
- [x] **4.6.6 Add the registry and change detection.** `live_view/registry.rs`
  `LiveViews` (at most 64 open, least recently used closed first) on
  `MailboxService`:
  - `open_view`, `update_view(handle, options)`, `set_thread_expanded`, `set_all_threads_expanded`, `view_window`, `view_count`, `close_view`;
  - on `MessagesIngested`, rebuild each view whose filter matches a new message, and emit `MessagesChanged { view_ids }`, coalesced over 100 ms.

  **Check:** `crates/mrv-mailbox/tests/live_view.rs` ports `test_liveView.js` (`testInitWith*`, `testSort`, `testEmojiCharacters`) and a change-event test.
- [x] **4.6.7 Expose the commands and swap the transport.**
  `src-tauri/src/features/mailbox/commands.rs`: `list_folders`, `open_view`,
  `update_view`, `set_thread_expanded`, `set_all_threads_expanded`,
  `view_window`, `view_count`, `close_view`. `tauri-transport.ts` calls them,
  which resolves `TODO(phase-4.6.7)`. The demo source stays for MockTransport.
  **Check:** `just bindings`; `just dev` shows an empty Local Folders account.
- [x] **4.6.8 Commit.** `feat(mailbox): live views with windows, threads and date groups`.

### 4.7 Background job queue

**Outcome:** Imports run as durable jobs with progress, cancel and restart
recovery. The import dialog drives them.

- [x] **4.7.1 Build the queue.** Create `crates/mrv-jobs` with `src/queue/`:
  - `enqueue.rs`;
  - `claim.rs`: `claim_next(now)` is one `UPDATE … RETURNING` on the row picked by `jobs_claim`;
  - `finish.rs`: `complete`; `fail` requeues with `run_after = now + 2^attempts` seconds, up to 5 attempts, then sets `failed`;
  - `recover.rs`: `recover_running()` sets `running` back to `queued` at startup.

  **Check:** unit tests, including crash recovery.
- [x] **4.7.2 Build the runner.** `src/runner/handler.rs`: the `JobHandler` trait
  (`kind()`, `async run(&JobRow, JobContext)`). `runner/runner.rs`: N workers,
  N = max(1, CPU count − 1). `runner/cancel.rs`: a `CancelToken` (from `mrv-types`, added in 4.4.5) per running job.
  **Check:** test with a fake handler that fails twice, then succeeds.
- [x] **4.7.3 Report progress.** `src/progress/reporter.rs`:
  `JobContext::progress(done, total)` writes the progress columns at most twice a
  second, and emits `CoreEvent::JobProgress { job_id, kind, done, total }` at most
  10 times a second. It also emits `JobFinished { job_id, kind, ok, error }`.
  **Check:** throttle test with `tokio::time::pause`.
- [x] **4.7.4 Run imports as jobs.** `mrv-import/src/job.rs`:
  `ImportJobHandler` (kind `import_mailbox`, payload `ImportSource`). Commands
  `start_import(source) -> JobId`, `cancel_job(id)` and
  `list_jobs(active_only)`. Add `tauri-plugin-dialog` with only the
  `dialog:allow-open` capability. **Check:** `crates/mrv-core/tests/import_job.rs`
  (progress events, cancel midway keeps the committed batches).
- [x] **4.7.5 Build the import dialog.** `features/import/` in the standard feature layout:
  - `import-dialog.tsx`: pick a source kind, pick a path with the dialog plugin, then Start.
  - While it runs: a `progress` bar fed by `JobProgress`, and Cancel.
  - When done: a toast ("Imported 100,000 messages into Local Folders"). On error: an `error-state` with the message.
  - `import.queries.ts` invalidates `folderKeys.all` on `JobFinished`.
  - Palette command `import.open`.

  **Check:** component test with MockTransport events.
  **Design refs:** `dialog`, `toast`, `error-state`.
- [x] **4.7.5a Show an import resumed at start-up.** Found in the Phase 4 hand
  check: an import interrupted by quitting resumed in the core with nothing
  on screen. When the app opens, `features/import/use-resumed-import.ts` asks
  `list_jobs` for a queued or running import; if there is one, the dialog
  opens on its progress (user's choice, after first trying a toast), says the
  import carries on where it stopped, and ends with the usual toast. A
  failure while the dialog is closed is a toast. **Check:** `import-dialog.test.tsx` ("an import resumed at
  start-up") and `use-resumed-import.test.ts`. **Design refs:** `import-wizard`,
  `toast` (no new surface).
- [x] **4.7.6 Commit.** `feat(jobs): durable job queue and import dialog`.

### 4.8 Virtualized message list on real data

**Outcome:** The list scrolls 100k+ rows at 60 fps on WebKitGTK. B4 is
measured before any other UI work.

- [x] **4.8.1 Measure B4 first.**
  - Set up `apps/desktop/e2e-desktop/` (WebdriverIO, `tauri-driver`, `wdio.conf.ts`) and the `just e2e-desktop` recipe, as 05-testing-strategy describes.
  - `features/message-list/virtual/` renders a synthetic 200k-row view from `perf-transport.ts`, available only in dev builds at `?perf=list`.
  - `apps/desktop/e2e-desktop/perf/scroll.perf.ts` (WebdriverIO + `tauri-driver`) scrolls for 10 s. `frame-sampler.logic.ts` records `requestAnimationFrame` deltas, because WebKitGTK has no long-animation-frame API.
  - Write the result to `bench/baseline.json` (`B4`). If it fails, apply the fallbacks from 13-performance-budgets in order, and record each attempt.

  - Status 2026-12-15: meets B4 on mains power with the "performance" profile (60 fps in all three runs, worst 23 ms, none over 32 ms). On battery with "balanced" the median is about 56 fps, because the CPU idles at 400 MHz. Attempts in `bench/B4-attempts.md`; fallbacks 2 and 3 were not needed. Whether B4 must also hold on battery is settled at 4.8.6.

  **Check:** the perf script prints average fps and the worst frame.
- [x] **4.8.2 Virtualize the rows.** `virtual/use-virtual-rows.ts` uses
  `useVirtualizer` with a fixed `estimateSize`. The size is read once from
  `--row-height`, and again when density changes. Overscan is 10 rows.
  `virtual-rows.logic.ts`: `pagesFor(range, pageSize = 100)`, plus the next page
  as a buffer (the tolerance buffer in `tree-view.mjs`). **Check:** logic tests.
  **Design refs:** `inbox-list`.
- [x] **4.8.3 Fetch windows by page.** `use-message-window.ts` runs one query
  per visible page key, shows skeleton rows for pages still loading, and takes
  the list size from `view_count`. `message-list.tsx` switches to the virtual
  list, which resolves `TODO(phase-4.8.3)`. Rows use `contain: strict` and are
  memoized. **Check:** component test scrolls to row 50,000 and sees its
  subject. **Design refs:** `inbox-row`, `loading-state`.
- [x] **4.8.4 Add thread rows and group headers.**
  - `row/thread-toggle.tsx` calls `set_thread_expanded`.
  - `*` and `\` expand and collapse all threads (`key_expandAllThreads`, `key_collapseAllThreads`).
  - `row/date-group-header.tsx` renders `GroupHeader` rows.
  - `list-header` gains "Group by sort".

  **Check:** component tests.
  **Design refs:** `date-group-header`, `list-header`, `inbox-row`.
- [x] **4.8.5 Show the folder tree on real data.** `folder-tree` lists Local
  Folders with nested imported folders. Selecting one opens its view.
  `performance.mark("mrv:first-rows")` fires when the first window paints.
  Selection is kept by `MessageId` across `MessagesChanged`. **Check:**
  `just dev` after an import. **Design refs:** `folder-tree`, `sidebar-item`, `empty-state`.
- [x] **4.8.6 Measure B4 again on imported data.** Runs after 4.9.2, which
  generates the corpus. Import the 100k corpus and
  rerun `scroll.perf.ts` with `--folder`. Update `bench/baseline.json`.
  Measure on mains power and on battery (`baseline.json` records the power
  state), and decide with the user whether B4 must hold on battery.
  **Check:** B4 meets 60 fps with no frame over 32 ms.
- [x] **4.8.6a Remove the first-scroll stall on battery.** B4b (the user's
  choice, 2026-12-15): on battery with "balanced", the first scroll after
  opening has frames up to 104 ms while the CPU ramps up. Find what the first
  frames do (first page fetches, first layouts, JIT) and keep every frame
  under 66 ms. **Check:** `MRV_PERF_FOLDER=.devdata/bench100k just e2e-desktop`
  on battery with "balanced" prints "meets B4b".
  - Result 2026-12-16: two runs on battery with "balanced" met B4b (medians
    57.3 and 57.7 fps, worst frames 40 and 52 ms); the 104 ms frame didn't
    recur in six runs. The frame trace (`virtual/frame-trace.ts`) ties the
    remaining slow frames to neither row mounts (always the usual 3) nor page
    arrivals, so no code change was needed.
- [x] **4.8.7 Commit.** `feat(message-list): virtualized list on live views`.

### 4.9 Benchmark corpus and first measurements

**Outcome:** A deterministic corpus, `mrv-bench`, and recorded numbers for B1,
B2, B3, B5 and B7.

- [x] **4.9.1 Write the corpus generator.** `crates/mrv-testkit/src/corpus/`:
  - `spec.rs`: the counts and ratios from 13-performance-budgets;
  - `people.rs`, `threads.rs` (1–40 messages per thread, real `References`), `charsets.rs` (10% non-UTF-8);
  - `message_builder.rs`: uses `mail-builder`; 20% with attachments, 30% HTML-only;
  - `writer.rs`: one mbox per folder plus `corpus.json`.

  All randomness comes from `ChaCha8Rng::seed_from_u64(seed)`.
  **Check:** two runs with seed 42 produce byte-identical files (test on 1,000 messages).
- [x] **4.9.2 Add `mrv corpus generate`.** `crates/mrv-cli/src/commands/corpus.rs`:
  `--messages`, `--folders`, `--inbox`, `--seed`, `--out`. **Check:** the
  visible-result command writes a 100k mbox and its manifest.
- [x] **4.9.3 Create `crates/mrv-bench`.**
  - Criterion benches: `benches/open_view.rs` (B3), `sort_switch.rs` (B5), `import.rs` (B7, also runnable as a single timed run with `mrv-bench import`).
  - They run against `MRV_BENCH_DATA`, prepared by a new `just bench-prepare` recipe (generate and import the corpus). `just bench` runs the benches and the report.
  - `src/report/`: `mrv-bench report` writes `bench/results/<date>-<sha>.json` and a Markdown table.

  **Check:** `just bench` runs end to end on the 100k corpus.
- [x] **4.9.4 Measure B1 and B2.** `e2e-desktop/perf/startup.perf.ts` measures
  process start to `mrv:first-rows` with the Inbox open. Cold means the first
  launch after `just bench-prepare`. Warm means the second launch. **Check:**
  the script prints both numbers.
- [x] **4.9.5 Record the baseline and fix hot spots.** Generate the 500k corpus,
  import it, and run everything. Write `bench/baseline.json` with B1, B2, B3,
  B4, B5, B7 and the machine description. For each budget missed, fix it in its
  own commit with before and after numbers. Candidates:
  - a `LIMIT` fast path for the first window;
  - a covering index;
  - `PRAGMA mmap_size`;
  - larger ingest batches.

  - Status 2026-12-16: baseline recorded in `bench/baseline.json` (B1 450 ms,
    B2 435 ms, B3 92.9 ms, B4 60 fps, B5 149 ms, B7 125.5 s, with the machine).
    Fixes so far, each its own commit: batched blob durability (B7 544 →
    125 s), one view instead of two at start-up, `mmap_size`, and boot-time
    reads. B2 still misses by 35 ms: 4.9.5a.
  - Closed 2026-12-16 after 4.9.5a: B1 373 ms, B2 360 ms, B3 5.5 ms, B4
    60 fps, B5 129 ms, B7 125.5 s, all met.

  **Check:** every budget in the done criteria holds.
- [x] **4.9.5a Answer the first window before the full order (B2).** The
  baseline (2026-12-16, 500k corpus, mains, "performance") meets every budget
  but B2: 435 ms against 400. Opening the 200k Inbox costs about 110 ms, most
  of it the key query ordering all 200,000 rows. For unthreaded views,
  `open_view` answers from the first 200 keys (`LIMIT`) and an index-only
  count, and builds the full order in the background; windows past the
  prefix wait for it. Threaded and grouped views keep today's path. Record
  the change to decision 0018's contract. **Check:** `just bench-startup`
  prints "meets 400" for B2, and the live-view tests pass.
- [x] **4.9.6 Commit.** `perf(bench): corpus generator and first baseline`.
  - Done 2026-12-16: the generator, benches and baseline landed in per-step
    commits (4.9.1–4.9.5a); this commit closes the sub-phase.

## Learning site pages

Site: `learn/phase-04/`. Walkthrough topics:

1. `04-walkthrough/01-writer-actor-and-read-pool.md`: `writer/actor.rs`, `read_pool/pool.rs`, and why one writer.
2. `04-walkthrough/02-the-blob-store.md`: `BlobWriter::finish` and rollback, next to `MboxMsgOutputStream.cpp`.
3. `04-walkthrough/03-parsing-headers.md`: `parse_headers`, charset fallbacks, NFC, and the `ParseRawMailHeaders` rules.
4. `04-walkthrough/04-reading-mbox.md`: `MboxReader`, `is_really_from_line` and `>From` unescaping.
5. `04-walkthrough/05-local-folders-and-maildir.md`: `.sbd` walking, `nsShouldIgnoreFile`, `kDefaultFolders`, maildir flags.
6. `04-walkthrough/06-ingest.md`: `prepare_message` on rayon, `IngestBatch::commit`, `MessagesIngested`.
7. `04-walkthrough/07-jwz-threading.md`: containers, placeholders, pruning, with diagrams.
8. `04-walkthrough/08-incremental-threading.md`: `ThreadNewHdr`'s order in our code, and the property test.
9. `04-walkthrough/09-live-views.md`: filters, key queries, date groups, windows, change events.
10. `04-walkthrough/10-job-queue.md`: claim, backoff, recovery and throttled progress.
11. `04-walkthrough/11-virtual-list.md`: `use-virtual-rows`, page queries, the WebKitGTK frame sampler.
12. `04-walkthrough/12-corpus-and-benchmarks.md`: the generator, `mrv-bench` and the baseline table.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Schema | `crates/mrv-store/tests/schema.rs` | Migrations 0401 and 0402 |
| Writer and pool | `crates/mrv-store/src/writer/`, `read_pool/` tests | Ordered writes, concurrent reads |
| Blob store | `crates/mrv-store/src/blobs/` tests | Round trip, dedupe, rollback |
| Header ingestion | `crates/mrv-mime/tests/message_ingestion.rs` | Ported `test_messageIngestion.js` |
| References and subjects | `crates/mrv-mime/src/headers/message_ids.rs`, `subject/strip_re.rs` | Ported msgdb and gtest tables |
| Mbox reading | `crates/mrv-import/tests/mbox_read.rs` | Ported `TestMsgMboxRead.cpp` |
| Importers | `crates/mrv-import/tests/*.rs` | eml, maildir, Local Folders walk |
| Ingest | `crates/mrv-mailbox/tests/ingest.rs` | Counts, idempotence, events |
| Threading | `crates/mrv-mailbox/src/threading/**` tests, `tests/prop_threading.rs` | JWZ cases, order independence |
| Live views | `crates/mrv-mailbox/tests/live_view_sql.rs`, `live_view.rs` | Ported Panorama live-view tests |
| Jobs | `crates/mrv-jobs/src/**` tests, `crates/mrv-core/tests/import_job.rs` | Claim, backoff, recovery, cancel |
| UI | `src/features/message-list/**`, `src/features/import/**` | Pages, skeletons, threads, dialog |
| Perf | `apps/desktop/e2e-desktop/perf/*.perf.ts`, `crates/mrv-bench` | B1–B5, B7 |

Command: `just test` (plus `just bench` and `just e2e-desktop` for budgets)

**Manual checks**

1. `mrv corpus generate --messages 100000 --folders 1 --seed 42 --out .devdata/corpus100k` → an mbox and `corpus.json`.
2. `just dev`, Ctrl+K → "Import mail…", choose the mbox → the progress bar climbs, then a toast says 100,000 messages.
3. Local Folders shows the folder with total and unread counts → open it, and rows appear right away.
4. Drag the scrollbar to the middle → skeleton rows flash for under a frame or two, then real rows appear.
5. Sort by Subject, then Threaded, then "Group by sort" with Date → each change lands in under a third of a second; date headers show Today, Yesterday and years.
6. Press `*` → all threads expand; `\` → they collapse.
7. Import the same mbox again → the toast says 0 imported, 100,000 skipped.
8. Start a large import and quit midway; start again → the job resumes from `queued` and the count is correct when it finishes.
9. `mrv import <tb-local-folders-copy> --kind tb-local` → Inbox, Sent and Trash get their special icons and the right order.

## Done criteria

- [x] The visible result works as described, checked by hand.
- [x] Every step above is ticked.
- [x] `just ci` passes (lint, sizes, tests, bindings fresh).
- [x] Budgets on the 500k corpus, recorded in `bench/baseline.json`: B1 ≤ 600 ms and B2 ≤ 400 ms (the app's part, page load to first rows; see 13-performance-budgets), B3 ≤ 100 ms, B4 60 fps with no frame over 32 ms, B5 ≤ 300 ms, B7 ≤ 5 min.
- [x] The threading property test passes with at least 1,000 cases.
- [x] Every listed Thunderbird test has a ported test.
- [x] Decisions 0015, 0016, 0017 and 0018 are recorded.
- [x] The learning site `learn/phase-04/` builds with `just learn-phase 04`, all 12 walkthrough pages exist, and all includes resolve.
- [x] The hub lists Phase 4.

## Post-phase checklist

- [x] Remove dead code, debug logging and stray `TODO`s. The `?perf=list` route stays dev-only.
- [x] Record decisions in `plan/decisions/` and plan changes in `plan/PLAN-CHANGES.md` (0402 additions, `subject_key` rule, extra view commands, rAF sampler instead of long-animation-frame).
- [x] Update `design/references/catalog.md` for `date-group-header`, `folder-tree` and the import dialog.
- [x] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [x] Take screenshots (import dialog, 100k list, threads, date groups) into `learn/phase-04/src/images/`, put the benchmark table in `00-overview.md`.
- [x] Build the learning site (`just learn`), add the Phase 4 row to `learn/hub/src/phases.md`, and merge the glossary.
- [x] Mark Phase 4 done in `plan/README.md`.
- [x] Commit: `docs(plan): complete phase 4`.
- [x] Demo to the user: generate, import, browse, sort, thread, re-import, and the budget table.
