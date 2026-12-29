# Phase 9: IMAP message sync

> Part C: Accounts and sync · Previous: [Phase 8](phase-08-imap-folders.md) · Next: [Phase 10](phase-10-live-updates.md)

## Goal and visible result

**Goal:** Download every folder's headers in adaptive batches, keep them current
with QRESYNC, then CONDSTORE, then plain IMAP, reset cleanly on a UIDVALIDITY
change, fetch bodies on demand and in the background, and show sync status. A
property test proves that local state converges to the server's.

**Visible result:**

1. `just dovecot-up && tools/docker/load-corpus.sh --messages 50000` loads the
   benchmark corpus into alice's Inbox.
2. `just dev`. The sidebar footer shows "Syncing Inbox — 12,400 of 50,000" and
   rows appear in the list, newest first, while it runs. It finishes in under
   30 s (budget B8).
3. Open a message that isn't downloaded yet: a short loading state, then the
   body. Older messages download in the background when the app is idle.
4. In another client, mark ten messages read, delete five and send yourself one.
   Click **Sync now** in the status popover: the changes appear in well under a
   second.
5. `just dovecot-down`. Messages that were downloaded still open; the others say
   "This message isn't downloaded yet" with **Retry**. The status shows Offline.
6. `mrv sync folder 1 INBOX --stats` prints the strategy (`qresync`) and the time
   taken (budget B9: ≤ 200 ms when nothing changed).

## Pre-phase checklist

- [x] Phase 8 is marked done in `plan/README.md`.
- [x] Decision 0009 (IMAP library) is Accepted.
- [x] The fake IMAP server has the CONDSTORE, QRESYNC, BINARY and fault extensions (8.7).
- [x] The Phase 4.4 ingest entry points (`PreparedMessage::from_headers`, `IngestBatch::push` and `IngestBatch::commit`, 4.4.4 and 4.4.4a), the Phase 4.2 blob store, the Phase 4.7 job queue and the Phase 4.9 corpus generator exist.
- [x] **User decision (decision 0028, made in 9.8.5):** the default prefetch limits (age and size). **Answered 2026-12-21:** all mail, no size limit (decision 0028).
- [x] Read every file in "Thunderbird reference files" below, and RFC 7162 §3.1 and §3.2.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 9` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/imap/src/nsImapProtocol.cpp` (`ProcessMailboxUpdate`) | Full sync when there is no high-water UID; `UID FETCH 1:* (FLAGS) (CHANGEDSINCE m)`; expunge detected when new UIDs don't explain the EXISTS change, then a full flag fetch; new mail as `highestUID+1:*` | **Copy** for CONDSTORE (9.4) and plain (9.5). Thunderbird has no QRESYNC; 9.3 comes from RFC 7162 |
| `TB/mailnews/imap/src/nsImapProtocol.cpp` (`FolderHeaderDump`, `FolderMsgDumpLoop`, `IMAP_ENV_HEADERS`, `IMAP_DB_HEADERS`, `FetchMessage` `kBodyStart`) | Batched UID lists; ENVELOPE plus `BODY.PEEK[HEADER.FIELDS (…)]`; preview fetch of `BODY.PEEK[TEXT]<0.N>` | **Copy** the field list and preview idea |
| `TB/mailnews/imap/src/nsImapProtocol.cpp` (`FetchTryChunking`, `AdjustChunkSize`) and `TB/mailnews/mailnews.js` (`mail.imap.chunk_size` 65536, `chunk_fast` 2, `chunk_ideal` 4, `chunk_add` 8192) | Grow the chunk when a fetch is fast, keep it when ideal, shrink when slow; ignore a lying RFC822.SIZE | **Copy** for body bytes (9.7) and the same rule for header batch sizes (9.2) |
| `TB/mailnews/mailnews.js` (`mail.server.default.use_condstore` false, `autosync_offline_stores`, `offline_download`, `autosync_max_age_days`) | Defaults | **Simplify**: CONDSTORE and QRESYNC on by default (decision 0027) |
| `TB/mailnews/imap/src/nsImapMailFolder.cpp` | `UpdateImapMailboxInfo` (no UIDNEXT on SELECT: keep the old value), `HandleUidInvalidation`, `NotifyMessageFlags` | **Copy** the rules; the reset is a transaction, not a file deletion |
| `TB/mailnews/imap/src/nsImapCore.h` | `kImapMsgSeenFlag` and the other IMAP flag bits | **Copy** the mapping to `nsMsgMessageFlags` |
| `TB/mailnews/base/public/nsMsgMessageFlags.idl` | `Read`, `Replied`, `Marked`, `Forwarded`, `IMAPDeleted`, `MDNReportSent` | **Copy** (bits already in `mrv-types`) |
| `TB/mailnews/imap/src/nsImapFlagAndUidState.cpp` | Per-folder UID and flag cache | **Simplify**: `message_locations` is the cache |
| `TB/mailnews/imap/src/nsAutoSyncManager.cpp`, `nsAutoSyncManager.h` | `nsDefaultAutoSyncMsgStrategy::Sort` (≤ 60 KB first, newest first, then smaller), `IsExcluded` (max age), `kDefaultGroupSize` 2 MB, `kGroupRetryCount` 3, `kIdleTimeInSec` 10, `Pause`/`Resume`, folder strategy | **Copy** |
| `TB/mailnews/imap/src/nsAutoSyncState.cpp` | `GetNextGroupOfMessages` (skip deleted and already downloaded), `PlaceIntoDownloadQ`, `TryCurrentGroupAgain` | **Copy** |
| `TB/mailnews/db/panorama/test/xpcshell/test_messageIngestion.js` | Ingest expectations | Already ported in Phase 4; reuse for sync ingest |

**Thunderbird tests to port:** from `TB/mailnews/imap/test/unit/`:
`test_imapChunks.js`, `test_chunkLastLF.js`, `test_imapTruncatedOfflineBody.js`,
`test_imapAutoSync.js`, `test_autosync_date_constraints.js`,
`test_autosync_stops.js`, `test_syncChanges.js`, `test_imapFlagChange.js`,
`test_imapHighWater.js`, `test_missingDateUsesReceived.js`,
`test_downloadOffline.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `sync-status` | 9.9.2, 9.9.3 | Idle, syncing with progress, offline, error, per-account popover |
| `sidebar` | 9.9.2 | Footer placement |
| `tooltip` | 9.9.2 | Last sync time and last error |
| `inbox-list` | 9.2.5 | Rows arriving in batches during the first sync |
| `loading-state` | 9.7.5 | Body loading in the reader |
| `error-state` | 9.7.5 | Not downloaded while offline, fetch failed |
| `message-card` | 9.7.5 | Body area states |
| `settings-row` | 9.8.4 | Offline and storage settings |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 9` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/0901_folder_sync_state.sql` (from 06-data-model,
unchanged):

```sql
CREATE TABLE folder_sync_state (folder_id INTEGER PRIMARY KEY REFERENCES folders(id) ON DELETE CASCADE,
  uid_validity INTEGER, uid_next INTEGER, highest_modseq INTEGER,
  last_sync_at INTEGER, last_full_sync_at INTEGER, last_error TEXT);
```

New `settings` keys, scope `account:<id>`: `sync.prefetch_enabled` (true),
`sync.prefetch_max_age_days` (0), `sync.prefetch_max_message_kb` (0), where 0
means no limit (decision 0028), `sync.full_fetch_max_kb` (2048). New `folder_properties` key:
`imap.condstore_broken` (set when the server rejects `CHANGEDSINCE`).

## Sub-phases and steps

### 9.1 Folder sync state

**Outcome:** Each folder has stored sync state, UID sets are a tested type, and a
planner picks the sync strategy.

- [x] **9.1.1 Add migration `0901_folder_sync_state.sql`** (DDL above).
  **Check:** `cargo nextest run -p mrv-store migrate`.
- [x] **9.1.2 Add `UidSet`.** `crates/mrv-types/src/uid_set.rs`: sorted ranges;
  `parse_sequence_set` and `to_sequence_set` (RFC 9051 §9 `sequence-set`),
  `union`, `difference`, `len`, `max`, `chunks(n)`. Proptest round trip and set
  laws in `crates/mrv-types/tests/prop_uid_set.rs`. **Check:** `cargo nextest run -p mrv-types uid_set`.
- [x] **9.1.3 Add the repositories.** `crates/mrv-store/src/repos/sync_state/`:
  `folder_sync_state_repo.rs` (`get`, `upsert`, `record_error`, `clear`) and
  `locations_repo.rs` (`known_uids(folder) -> UidSet`, `uid_count`,
  `flags_by_uid(folder, &UidSet)`, `remove_uids(folder, &UidSet) -> Vec<MessageId>`).
  **Check:** `cargo nextest run -p mrv-store sync_state`.
- [x] **9.1.4 Extend `MailBackend`.** In `crates/mrv-sync/src/backend/mail_backend.rs`
  add `select(path, SelectMode) -> SelectInfo { uid_validity, uid_next: Option<u32>, highest_modseq: Option<u64>, exists, vanished: UidSet, changed: Vec<FlagUpdate> }`,
  `fetch_headers(path, &UidSet) -> BoxStream<FetchedHeader>`,
  `fetch_flags(path, &UidSet, changed_since: Option<u64>)`, `search_all_uids(path)`,
  `fetch_message(path, uid)` and `fetch_part(path, uid, part)`. Each `ImapBackend`
  method is filled in by the step that builds it. **Check:** `cargo check -p mrv-sync`.
- [x] **9.1.5 Plan the strategy.** `crates/mrv-sync/src/folder_sync/strategy.rs`:
  `choose_strategy(&Capabilities, Option<&FolderSyncState>, &FolderSyncSettings) -> SyncStrategy::{Initial, Qresync, Condstore, Plain}`
  (no state → Initial; QRESYNC enabled → Qresync; CONDSTORE without a broken flag
  → Condstore; else Plain). Write `plan/decisions/0027-sync-strategy-order.md`.
  **Check:** `cargo nextest run -p mrv-sync strategy` (table test).
- [x] **9.1.6 Commit.** `feat(sync): add folder sync state and strategy planner`.

### 9.2 First header sync in batches

**Outcome:** A new folder's headers arrive newest first in adaptive batches,
go through the normal ingest path (threading, events) and survive interruption.

- [x] **9.2.1 Fetch headers.** `crates/mrv-imap/src/messages/fetch_headers.rs`:
  `fetch_headers(conn, &UidSet, with_modseq) -> impl Stream<Item = FetchedHeader>`
  sends `UID FETCH <set> (UID FLAGS INTERNALDATE RFC822.SIZE ENVELOPE BODYSTRUCTURE BODY.PEEK[HEADER.FIELDS (REFERENCES IN-REPLY-TO REPLY-TO PRIORITY X-PRIORITY CONTENT-TYPE LIST-ID LIST-UNSUBSCRIBE)] MODSEQ)`.
  ENVELOPE covers `IMAP_ENV_HEADERS`; the field list is `IMAP_DB_HEADERS` minus
  `Newsgroups` and `Received`, plus the list headers that Views need (Phase 12).
  Unsolicited FETCH responses for other messages are ignored.
  **Check:** `cargo nextest run -p mrv-imap fetch_headers`.
- [x] **9.2.2 Map flags.** `crates/mrv-imap/src/messages/flags.rs`:
  `from_imap(&[Flag]) -> (MessageFlags, Vec<Keyword>)` and `to_imap` (used in
  Phase 11): `\Seen` → Read, `\Answered` → Replied, `\Flagged` → Marked,
  `\Deleted` → IMAPDeleted, `$Forwarded` → Forwarded, `$MDNSent` →
  MDNReportSent; other keywords become tag keys (`nsImapCore.h`,
  `NotifyMessageFlags`). **Check:** `cargo nextest run -p mrv-imap flags`.
- [x] **9.2.3 Map headers to ingest input.** `crates/mrv-sync/src/folder_sync/header_mapping.rs`:
  `to_prepared(FetchedHeader) -> mrv_mailbox::ingest::PreparedMessage` (through `PreparedMessage::from_headers`, 4.4.4a): RFC 2047
  decoding, `References` parsing, date from ENVELOPE or else INTERNALDATE
  (`test_missingDateUsesReceived.js`), `has_attachments` from BODYSTRUCTURE with
  the Phase 5 attachment rules. **Check:** `cargo nextest run -p mrv-sync header_mapping`.
- [x] **9.2.4 Adapt the batch size.** `crates/mrv-types/src/sync/adaptive_size.rs` (shared with mrv-imap for 9.7.1):
  `AdaptiveSize { current, start, add, fast, ideal }` with `record(elapsed, amount)`
  following `AdjustChunkSize` exactly (fast and full → grow by `add`; within ideal →
  keep; slow → back to `start`, or shrink by `add` but not below `2 × add`).
  Header batches use UIDs (start 500, add 250); 9.7 uses bytes (start 65536, add
  8192). Kept per account in memory. **Check:** `cargo nextest run -p mrv-sync adaptive_size`.
- [x] **9.2.5 Run the initial sync.** `folder_sync/initial_sync.rs`:
  `initial_sync(&dyn MailBackend, &Store, FolderId)`: SELECT, store UIDVALIDITY,
  `UID SEARCH ALL`, drop UIDs already in `known_uids` (so an interrupted sync
  resumes), fetch in descending UID batches, and pass each batch to
  `IngestBatch::push` with its `LocationInput` (UID, MODSEQ), then
  `IngestBatch::commit(&WriterHandle)` in one writer transaction (4.4.4a), which threads and emits
  `MessagesIngested`. Emit `SyncProgress { account, folder, stage: Headers, done, total }`.
  At the end store `uid_next`, `highest_modseq`, `last_full_sync_at`.
  **Design refs:** `inbox-list`. **Check:** `cargo nextest run -p mrv-sync initial_sync` (5,000 messages; kill mid-way and resume).
- [x] **9.2.6 Fill snippets.** `folder_sync/snippets.rs`: a low-priority job
  `sync.snippets` takes messages with no snippet and fetches, 50 messages per
  command, `BODY.PEEK[HEADER.FIELDS (CONTENT-TYPE CONTENT-TRANSFER-ENCODING)]`
  plus `BODY.PEEK[TEXT]<0.2048>`, Thunderbird's `kBodyStart` preview; the two
  together parse as a small message, so one command serves every MIME shape
  and the Phase 4 snippet code decodes the text. **Check:** `cargo nextest run -p mrv-sync snippets`.
- [x] **9.2.7 Commit.** `feat(sync): first header sync in adaptive batches`.

### 9.3 Incremental sync with QRESYNC

**Outcome:** With QRESYNC, one SELECT brings every change since the last sync.

- [x] **9.3.1 Select with QRESYNC.** `crates/mrv-imap/src/qresync/select_qresync.rs`:
  `select_qresync(conn, mailbox, QresyncParams { uid_validity, modseq, known_uids })`
  sends `SELECT <mb> (QRESYNC (<uidvalidity> <modseq> <known-uids>))` (RFC 7162
  §3.2.5) after `ENABLE QRESYNC` (§3.2.3), and collects `HIGHESTMODSEQ`,
  `VANISHED (EARLIER)` and `FETCH (UID FLAGS MODSEQ)` into `SelectInfo`. A
  `NOMODSEQ` reply (§3.1.2) marks the folder for the plain path.
  **Check:** `cargo nextest run -p mrv-imap select_qresync`.
- [x] **9.3.2 Parse `VANISHED`.** `qresync/vanished.rs`:
  `parse_vanished(&Response) -> Option<Vanished { uids: UidSet, earlier: bool }>`
  for both forms (§3.2.10), single UIDs and ranges. **Check:** `cargo nextest run -p mrv-imap vanished`.
- [x] **9.3.3 Apply QRESYNC results.** `crates/mrv-sync/src/folder_sync/qresync_sync.rs`:
  a changed UIDVALIDITY goes to 9.6; vanished UIDs are removed (messages with no
  other location are deleted, `MessagesRemoved` emitted); flag changes apply where
  the MODSEQ is newer; UIDs above the highest known one go to header batches
  (9.2); then `highest_modseq` and `uid_next` are stored. One transaction per
  stage. **Check:** `cargo nextest run -p mrv-sync qresync_sync` (no change, flags, expunge, new mail, all at once).
- [x] **9.3.4 Commit.** `feat(sync): incremental sync with qresync`.

### 9.4 CONDSTORE fallback

**Outcome:** Servers with CONDSTORE but no QRESYNC sync flags by MODSEQ and find
deletions with a UID search.

- [x] **9.4.1 Fetch changed flags.** `crates/mrv-imap/src/messages/fetch_flags.rs`:
  `fetch_flags(conn, &UidSet, changed_since: Option<u64>)` sends
  `UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE m)` (RFC 7162 §3.1.4) or a plain flag
  fetch. **Check:** `cargo nextest run -p mrv-imap fetch_flags`.
- [x] **9.4.2 Sync with CONDSTORE.** `crates/mrv-sync/src/folder_sync/condstore_sync.rs`:
  SELECT with `(CONDSTORE)`; stop if `HIGHESTMODSEQ`, `EXISTS` and `UIDNEXT` all
  match; otherwise apply `CHANGEDSINCE` flags, fetch headers above the highest
  known UID, and when `EXISTS − new UIDs ≠ local count` (the `ProcessMailboxUpdate`
  expunge test) run `UID SEARCH ALL` and remove the missing UIDs. A `BAD` on
  `CHANGEDSINCE` sets `imap.condstore_broken`. Port `test_syncChanges.js` and
  `test_imapFlagChange.js` on the CONDSTORE profile. **Check:** `cargo nextest run -p mrv-sync condstore_sync`.
- [x] **9.4.3 Commit.** `feat(sync): condstore incremental sync`.

### 9.5 Plain-IMAP fallback

**Outcome:** Servers without CONDSTORE stay correct, at the cost of a chunked
flag scan.

- [x] **9.5.1 Sync without MODSEQ.** `folder_sync/plain_sync.rs`: SELECT; fetch
  headers for `UID FETCH <highest+1>:*`, dropping the reply for a lower UID that
  `*` returns on an unchanged mailbox (RFC 9051 §6.4.9); refresh flags of known
  UIDs in adaptive chunks (9.2.4); remove UIDs missing from `UID SEARCH ALL`.
  Port `test_imapHighWater.js` on the Dovecot profile with CONDSTORE off.
  **Check:** `cargo nextest run -p mrv-sync plain_sync`.
- [x] **9.5.2 Handle a missing UIDNEXT.** When SELECT has no `[UIDNEXT]`, keep
  the stored `uid_next` and detect new mail from the highest known UID
  (`UpdateImapMailboxInfo`). Test with `Fault::OmitUidNext`. **Check:** `cargo nextest run -p mrv-sync no_uidnext`.
- [x] **9.5.3 Commit.** `feat(sync): plain imap fallback sync`.

### 9.6 UIDVALIDITY reset

**Outcome:** A UIDVALIDITY change replaces the folder's local copy without
duplicates or orphans.

- [x] **9.6.1 Reset the folder.** `folder_sync/uidvalidity_reset.rs`:
  `reset_folder(&Store, FolderId, new_uid_validity)` deletes the folder's
  `message_locations`, deletes messages left with no location (blobs stay for
  garbage collection), clears `folder_sync_state` except the new UIDVALIDITY, and
  emits `MessagesRemoved` and `FolderCountsChanged`, all in one transaction; the
  initial sync follows (`HandleUidInvalidation`). Leave
  `TODO(phase-11.7.3): drop or remap pending ops for the folder`. **Check:** `cargo nextest run -p mrv-sync uidvalidity_reset` (same messages, new UIDs, no duplicates, threads intact).
- [x] **9.6.2 Commit.** `feat(sync): reset a folder on uidvalidity change`.

### 9.7 Bodies on demand and partial fetch

**Outcome:** Opening a message fetches its body in adaptive chunks; large
messages fetch only the parts the reader needs.

- [x] **9.7.1 Fetch whole messages in chunks.** `crates/mrv-imap/src/messages/fetch_body.rs`:
  `fetch_message(conn, uid, &mut AdaptiveSize) -> Vec<u8>` sends
  `UID FETCH <uid> BODY.PEEK[]<offset.size>` until a chunk comes back shorter
  than asked, whatever RFC822.SIZE says (`test_imapChunks.js`), handles a chunk
  that ends exactly on LF (`test_chunkLastLF.js`), and fails without writing
  anything when the connection drops mid-literal (`test_imapTruncatedOfflineBody.js`).
  **Check:** `cargo nextest run -p mrv-imap fetch_body`.
- [x] **9.7.2 Fetch single parts.** `messages/fetch_part.rs`:
  `fetch_part(conn, uid, &PartId) -> DecodedPart` uses `BINARY.PEEK[<part>]` when
  BINARY is advertised (RFC 3516), otherwise `BODY.PEEK[<part>.MIME]` and
  `BODY.PEEK[<part>]` with a local transfer decode. **Check:** `cargo nextest run -p mrv-imap fetch_part`.
- [x] **9.7.3 Add the body service.** `crates/mrv-sync/src/bodies/body_service.rs`:
  `BodyService::ensure_body(MessageId, Priority) -> Result<BodyState, SyncError>` returns at
  once when `blob_hash` is set; otherwise it checks out a pool connection for one
  of the message's locations (interactive requests jump the queue), fetches the
  whole message when `size ≤ sync.full_fetch_max_kb`, or else the header and text
  parts (`body_state = 2`), writes through the Phase 4.2 blob store, updates
  `body_state` and `blob_hash`, and emits `MessageBodyReady { id }`. The `mrv://`
  handler in `src-tauri/src/protocol.rs` awaits it with a 30 s limit.
  **Check:** `cargo nextest run -p mrv-sync body_service`.
- [x] **9.7.4 Fetch attachments of partial messages.** `bodies/part_cache.rs`:
  opening or saving an attachment of a `body_state = 2` message calls
  `fetch_part` and caches the result in `attachments-cache/`.
  **Check:** `cargo nextest run -p mrv-sync part_cache`.
- [x] **9.7.5 Show body states in the reader.** `features/reader/body-state/`:
  `body-loading.tsx` while waiting for `MessageBodyReady`, and
  `body-unavailable.tsx` ("This message isn't downloaded yet. Connect to read
  it.", **Retry**) when offline or failed. **Design refs:** `message-card`,
  `loading-state`, `error-state`. **Check:** component tests.
- [x] **9.7.6 Commit.** `feat(sync): fetch bodies and parts on demand`.

### 9.8 Background body prefetch (auto-sync)

**Outcome:** While the app is idle, message bodies download in Thunderbird's
order, inside the user's age and size limits.

- [x] **9.8.1 Order and filter candidates.** `crates/mrv-sync/src/prefetch/strategy.rs`:
  `sort_candidates(&mut [Candidate])` per `nsDefaultAutoSyncMsgStrategy::Sort`
  (≤ 60 KB before larger ones; small ones newest first, then smaller; large ones
  smaller first) and `is_excluded(&Candidate, &PrefetchSettings)` (older than
  `sync.prefetch_max_age_days`, as `IsExcluded`, or larger than
  `sync.prefetch_max_message_kb`; a limit of 0 is skipped). Folder order: Inbox, Drafts, Sent, other
  folders, then Junk and Trash. Port `test_autosync_date_constraints.js`.
  **Check:** `cargo nextest run -p mrv-sync prefetch::strategy`.
- [x] **9.8.2 Group downloads.** `prefetch/groups.rs`: `next_group(&mut Queue, 2 MiB)`
  skips deleted and already downloaded messages (`GetNextGroupOfMessages`); one
  `UID FETCH` per group; a failed group is retried 3 times, then skipped
  (`kGroupRetryCount`). **Check:** `cargo nextest run -p mrv-sync prefetch::groups`.
- [x] **9.8.3 Run it as a job.** `prefetch/prefetch_job.rs`: durable job
  `sync.prefetch` per account (Phase 4.7) with progress; starts after 10 s of
  user inactivity (`kIdleTimeInSec`, reported by the UI through
  `sync_set_user_idle`) while the account is online; pauses for interactive body
  requests; new headers enqueue themselves; a folder deleted mid-run is skipped
  (`test_autosync_stops.js`). Port `test_imapAutoSync.js` and
  `test_downloadOffline.js`. **Check:** `cargo nextest run -p mrv-sync prefetch_job`.
- [x] **9.8.4 Add the offline settings page.** `features/account-settings/offline-page/`
  (from `am-offline`): keep messages on this computer, don't download messages
  older than N days, or larger than N KB. **Design refs:** `settings-row`.
  **Check:** component test.
- [x] **9.8.5 Record decision 0028 and commit.** `plan/decisions/0028-prefetch-defaults.md`
  is already Accepted (2026-12-21: no age or size limit); check the shipped
  defaults match it. Commit
  `feat(sync): prefetch bodies in the background`. **Check:** decision is Accepted.

### 9.9 Sync status UI

**Outcome:** The user always sees what is syncing, when it last finished, and
what failed.

- [x] **9.9.1 Run the sync loop and report status.** In
  `crates/mrv-sync/src/supervisor/sync_loop.rs`, the supervisor syncs Inbox
  first, then the other folders in prefetch folder order, every
  `server.check_every_minutes` and on `SyncCommand::SyncNow` (IDLE arrives in
  Phase 10). `SyncService::status() -> Vec<AccountSyncStatus { state, current, last_sync_at, last_error }>`;
  `SyncProgress` is throttled to 10 events per second. CLI:
  `mrv sync folder <account> <path> --stats`. **Check:** `cargo nextest run -p mrv-sync sync_loop`.
- [x] **9.9.2 Create `features/sync-status/`** in the standard feature layout:
  `sync-status.tsx` in the sidebar footer ("Up to date · 2 min ago", "Syncing
  Inbox — 12,400 of 50,000" with a progress bar, "Offline", an error with
  **Retry**), `use-sync-status.ts` (events plus `sync_status` query) and
  `status-popover/` (per account: folders in progress, last errors, **Sync
  now**). **Design refs:** `sync-status`, `sidebar`, `tooltip`. **Check:** component tests.
- [x] **9.9.3 Move the status dot.** Move `account-status-dot.tsx` from the
  sidebar's `accounts-section/` into `features/sync-status/` and export it from
  its `index.ts` (promotion rule), updating the import. **Design refs:** `sync-status`.
  **Check:** `just lint`.
- [x] **9.9.4 Add the e2e test and commit.** `apps/desktop/e2e/sync-status.spec.ts`
  (scripted progress, offline, error). Commit `feat(sync-status): show sync progress and errors`.
  **Check:** `just e2e`.

### 9.10 Convergence, real servers and budgets

Added sub-phase: the proof that sync is correct and fast enough.

**Outcome:** Random server changes always converge, ported Thunderbird scenarios
pass, real servers agree, and budgets B8 and B9 are met.

- [x] **9.10.1 Property test convergence.** `crates/mrv-sync/tests/prop_sync_converges.rs`:
  proptest generates sequences of server mutations (append, expunge, set and
  clear flags, add keywords, bump UIDVALIDITY) between syncs, on the
  `ModernDovecot` (QRESYNC), CONDSTORE-only, plain `Dovecot` and `Zimbra` profiles,
  with and without `Fault::DropAfterBytes` mid-sync. After each sync: local
  (UID → flags, keywords) equals the server, no duplicate messages, and a second
  sync writes nothing. **Check:** `PROPTEST_CASES=1000 cargo nextest run -p mrv-sync --test prop_sync_converges`.
- [x] **9.10.2 Port the Thunderbird scenarios** as
  `crates/mrv-sync/tests/tb_<name>.rs`, one file per test listed above, each with
  a source comment. **Check:** `cargo nextest run -p mrv-sync --test 'tb_*'`.
- [x] **9.10.3 Test against real servers.** `crates/mrv-sync/tests/real_message_sync.rs`
  (`integration` profile). First create `tools/docker/load-corpus.sh`, which runs
  `mrv corpus generate` (Phase 4.9) and imports the mbox into Dovecot with
  `doveadm import`. The test loads 2,000 messages, runs an initial
  sync, then flag, expunge and append with `doveadm`, incremental sync, and
  compare with `doveadm fetch`. GreenMail has no QRESYNC, so it covers the
  fallbacks. **Check:** `cargo nextest run --profile integration -p mrv-sync real_message_sync`.
- [x] **9.10.4 Measure B8 and B9.** `mrv-bench imap-sync` times the first header
  sync of the local Dovecot's 50k-message Inbox (loaded with
  `tools/docker/load-corpus.sh --messages 50000`) and the median of twenty
  unchanged QRESYNC syncs after it; `crates/mrv-bench/benches/imap_sync.rs` runs
  both in small (`first_header_sync_2000`, `noop_qresync`) on the fake server,
  as the B7 bench does. Record both in `bench/baseline.json`. **Check:** `just bench-imap`
  shows B8 ≤ 30 s and B9 ≤ 200 ms.
- [ ] **9.10.5 Check that Gmail still works.** Extend `just smoke-live` with
  `crates/mrv-sync/tests/smoke_live_sync.rs`: sync the Gmail test account's
  folder list and the newest 500 Inbox headers. Gmail-specific handling is Phase
  19. **Check:** the user runs `just smoke-live`.
- [x] **9.10.6 Commit.** `test(sync): convergence property test, ported scenarios and budgets`.

## Learning site pages

Site: `learn/phase-09/`. Walkthrough topics:

1. `04-walkthrough/01-sync-state-and-uid-sets.md`: `folder_sync_state`, `UidSet` and `choose_strategy`.
2. `04-walkthrough/02-first-header-sync.md`: `fetch_headers`, the field list and `initial_sync` resuming.
3. `04-walkthrough/03-adaptive-sizes.md`: `AdaptiveSize` next to Thunderbird's `AdjustChunkSize`.
4. `04-walkthrough/04-from-imap-to-ingest.md`: `to_prepared`, flag mapping and `IngestBatch::commit`.
5. `04-walkthrough/05-qresync.md`: `select_qresync`, `parse_vanished` and `qresync_sync`.
6. `04-walkthrough/06-condstore-and-plain.md`: `CHANGEDSINCE`, the expunge test and the plain flag scan.
7. `04-walkthrough/07-uidvalidity.md`: `reset_folder` and why it is one transaction.
8. `04-walkthrough/08-bodies-on-demand.md`: `fetch_message`, `fetch_part` and `ensure_body`.
9. `04-walkthrough/09-auto-sync.md`: `sort_candidates`, groups and the idle-driven job.
10. `04-walkthrough/10-sync-status.md`: the sync loop, throttled events and the status UI.
11. `04-walkthrough/11-proving-convergence.md`: the property test, the profiles and the B8/B9 numbers.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| UID sets | `crates/mrv-types/tests/prop_uid_set.rs` | Parse/format round trip, set laws |
| Strategy | `crates/mrv-sync/src/folder_sync/strategy.rs` | Strategy table |
| Header fetch | `crates/mrv-imap/src/messages/fetch_headers.rs` | Command, parsing, unsolicited FETCH |
| Initial sync | `crates/mrv-sync/src/folder_sync/initial_sync.rs` | Batches, resume, events |
| QRESYNC | `crates/mrv-imap/src/qresync/`, `crates/mrv-sync/src/folder_sync/qresync_sync.rs` | SELECT params, VANISHED, apply |
| CONDSTORE and plain | `crates/mrv-sync/src/folder_sync/condstore_sync.rs`, `plain_sync.rs` | Expunge detection, no UIDNEXT |
| UIDVALIDITY | `crates/mrv-sync/src/folder_sync/uidvalidity_reset.rs` | Reset without duplicates |
| Bodies | `crates/mrv-imap/src/messages/fetch_body.rs`, `crates/mrv-sync/src/bodies/` | Chunks, lying size, truncation, parts |
| Prefetch | `crates/mrv-sync/src/prefetch/` | Order, limits, groups, retries |
| Convergence | `crates/mrv-sync/tests/prop_sync_converges.rs` | Random mutations on four profiles |
| Ported TB tests | `crates/mrv-sync/tests/tb_*.rs` | The scenarios listed above |
| Real servers | `crates/mrv-sync/tests/real_message_sync.rs` | Dovecot, Stalwart, GreenMail |
| Budgets | `crates/mrv-bench/benches/imap_sync.rs` | B8, B9 |
| UI | `apps/desktop/src/features/sync-status/**`, `features/reader/body-state/**` | Status and body states |

Command: `just test` (plus `cargo nextest run --profile integration` and `just bench imap_sync`)

**Manual checks**

1. Load 50k messages and start the app → progress in the footer, newest rows first, done in under 30 s.
2. Quit during the first sync and start again → it continues from where it stopped; no duplicate rows.
3. Change flags, delete and append from another client, then **Sync now** → the list matches the other client.
4. Recreate the mailbox on the server (`doveadm mailbox delete` then `create`, so UIDVALIDITY changes) → the folder refills with no duplicates.
5. Open an old message → loading state, then the body; open it again offline → it shows from the local copy.
6. Leave the app idle → the status popover shows "Downloading messages for offline use"; it pauses when you start clicking.
7. Stop Dovecot → "Offline" in the footer; an undownloaded message shows **Retry**.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh), and the `integration` job passes.
- [ ] B8 (first header sync of 50k messages on local Dovecot) ≤ 30 s and B9 (no-change QRESYNC) ≤ 200 ms per folder, recorded in `bench/baseline.json`.
- [ ] The convergence property test passes 1,000 cases locally and runs in CI.
- [ ] Every Thunderbird test listed above has a ported Rust test with a source comment.
- [ ] Decisions 0027 and 0028 are recorded.
- [ ] The learning site `learn/phase-09/` builds with `just learn-phase 09`, every walkthrough page above exists, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (9.10 added).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-09/src/images/` and fill `00-overview.md`, including the B8/B9 table from `mrv-bench report`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 9`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
