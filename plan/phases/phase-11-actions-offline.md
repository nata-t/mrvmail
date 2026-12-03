# Phase 11: Message actions and offline queue

> Part C: Accounts and sync · Previous: [Phase 10](phase-10-live-updates.md) · Next: [Phase 12](phase-12-unified-views.md)

## Goal and visible result

**Goal:** Every message action (read, star, tag, move, copy, delete, archive)
changes the local database at once, in the same transaction that queues a
`pending_ops` row, and a per-account replay worker sends it to the server later.
Related operations are merged, actions can be undone, and the app keeps working
offline with clear conflict rules.

**Visible result:**

1. Run `just dev`. Hover a row: Archive, Delete, Read and Star buttons appear.
   Clicking Star fills the star in the same frame.
2. Select five rows: a bulk bar appears. Press A: the rows leave the list and a
   toast says "Archived 5 messages · Undo". Click Undo: they come back.
3. Turn the network off. Mark messages read, move some to another folder, tag
   others with "Work". The sync status shows "Offline · 9 changes waiting". Turn
   the network on: the count drops to zero, and another client shows the same
   state on the server.

## Pre-phase checklist

- [ ] Phase 10 is marked done in `plan/README.md`.
- [ ] The fake IMAP server can switch MOVE and UIDPLUS on and off, and can omit `APPENDUID` (Phase 8.7 extension switches). If not, add the switches in step 11.4.1.
- [ ] `ConnectivityMonitor` and `ConnectionState` from Phase 10.3 exist.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 11` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/imap/src/nsImapOfflineSync.cpp` | `ProcessNextOperation` (playback order flags → keywords → copy → move → append → empty trash; `LiteSelectFolder` before playback; all ops dropped by `DeleteAllOfflineOpsForCurrentDB` when UIDVALIDITY changed), `ProcessFlagOperation` (batches keys with the same new flags), `ProcessMoveOperation`, `ProcessAppendMsgOperation` | **Copy** the batching and the UIDVALIDITY rule. **Simplify**: one ordered queue per account instead of per-folder op databases; we keep creation order instead of fixed type order, because a move followed by a flag change must stay in that order |
| `TB/mailnews/base/src/nsImapMoveCoalescer.cpp` | `AddMove` (buckets keys by destination), `RemoveMove`, `PlaybackMoves` (one copy per destination, new-count bookkeeping, no "new" on Junk) | **Copy** as `coalesce` and `fold_into_queue` |
| `TB/mailnews/imap/src/nsImapUndoTxn.cpp` | `nsImapMoveCopyMsgTxn::UndoTransaction` (online undo: clear `\Deleted` at the source, flag the copies deleted at the destination), `nsImapOfflineTxn::UndoTransaction` (if the offline op was not played back yet, remove the op and restore the local database) | **Simplify** into undo groups: cancel pending ops when possible, otherwise run the inverse action |
| `TB/mailnews/imap/src/nsImapProtocol.cpp` | `Copy()` (`uid move` when `kHasMoveCapability`, else `uid copy`; long UID lists split with `AllocateImapUidString`), `Store()`, `UidExpunge()`, `Expunge()`, `UploadMessageFromFile()` | **Copy** the command choice and the UID-list splitting |
| `TB/mailnews/imap/src/nsImapServerResponseParser.cpp` | Parsing of `APPENDUID` and `COPYUID` response codes | **Copy** the parsing rules into our codec layer |
| `TB/mailnews/base/src/nsMsgTagService.cpp` | `SetupLabelTags` (default keys `$label1`–`$label5`, names from `tags-label-1…5`, colors from `mailnews.labels.color.N`), `AddTag` and `MakeHashedTagKey` (how a tag name becomes an IMAP keyword) | **Copy** the defaults and the key algorithm so tags interoperate with Thunderbird on the same server |
| `TB/mailnews/mailnews.js` | `mail.server.default.delete_model` (1 = move to Trash), `mail.imap.expunge_after_delete` (false), `mailnews.labels.color.1…5`, `mail.identity.default.archive_enabled` | **Copy** the defaults |
| `TB/mail/modules/MessageArchiver.sys.mjs` | `canArchive`, `archiveMessages` | **Simplify**: move to the Archive folder only; year/month folders come in Phase 18.4 |
| `TB/mail/base/content/mainKeySet.inc.xhtml` | `key_toggleRead`, `key_toggleFlagged`, `key_archive`, `key_delete`, `key_undo` | **Copy** as the starting keymap |

**Thunderbird tests to port:**

- `TB/mailnews/imap/test/unit/test_offlinePlayback.js` → `crates/mrv-sync/tests/test_offline_playback.rs`
- `TB/mailnews/imap/test/unit/test_imapMove.js` → `crates/mrv-sync/tests/test_imap_move.rs`
- `TB/mailnews/imap/test/unit/test_appendWithoutAppendUid.js` → `crates/mrv-sync/tests/test_append_without_append_uid.rs` (all eight scenarios: APPENDUID, missing APPENDUID, draft, special characters, duplicate Message-ID picks the newest, not found, substring must not match, search fails but the message is still appended)
- `TB/mailnews/imap/test/unit/test_imapUndo.js` and `test_imapOfflineMoveUndo.js` → `crates/mrv-sync/tests/test_undo.rs`
- `TB/mailnews/imap/test/unit/test_imapMoveWhileOffline.js` and `test_multiFolderMove.js` → `crates/mrv-sync/tests/test_offline_moves.rs`
- `TB/mailnews/imap/test/unit/test_imapFlagChange.js` and `test_storeCustomKeywords.js` → `crates/mrv-sync/tests/test_flags_and_keywords.rs`
- `TB/mailnews/base/test/unit/test_nsIMsgTagService.js` → `crates/mrv-mailbox/src/tags/tag_key_tests.rs`

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `row-hover-actions` | 11.8.1 | Hover and focus-visible states; tooltips with shortcuts |
| `row-selected` | 11.8.3 | Multi-select rows and the bulk action bar |
| `context-menu` | 11.8.2 | Nested Tag, Move to and Copy to submenus |
| `dropdown-menu` | 11.8.2, 11.8.3 | Folder picker with search |
| `toast` | 11.6.4 | Undo variant with countdown |
| `label-pill` | 11.8.5 | Tag pills on rows after tagging |
| `sync-status` | 11.3.6, 11.7.6 | "Offline · N changes waiting", failed changes |
| `dialog` | 11.3.6 | Failed changes list with Retry and Discard |
| `keyboard-shortcuts-sheet`, `command-palette` | 11.8.4 | New action shortcuts listed |
| `tooltip` | 11.8.1 | Shortcut hints |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 11` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U3** delivery and payment illustrations (Ecommerce Club); **U5** document layout (Page 1, Page 2, Wikis); **U14** help lists (Guides).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1101_pending_ops.sql` (the table from 06-data-model,
plus two indexes):

```sql
CREATE TABLE pending_ops (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,                                  -- set_flags|move|copy|delete|append|expunge
  payload TEXT NOT NULL, state TEXT NOT NULL DEFAULT 'pending',   -- pending|in_flight|done|failed
  attempts INTEGER NOT NULL DEFAULT 0, next_attempt_at INTEGER NOT NULL,
  undo_group TEXT, created_at INTEGER NOT NULL, last_error TEXT);
CREATE INDEX pending_ops_claim ON pending_ops(account_id, state, next_attempt_at, id);
CREATE INDEX pending_ops_undo_group ON pending_ops(undo_group) WHERE undo_group IS NOT NULL;
```

- `payload` is JSON for `PendingOpPayload` (11.1.2). Payloads name messages by
  `message_id`, never only by UID, and the replayer looks up the UID in
  `message_locations` when the op runs. Flag payloads store **deltas**
  (add/remove), not absolute flags, so they can be replayed on top of server
  state (11.7.2).
- Archive is a `move` with `origin: "archive"`. Phase 18 adds folder ops
  (`create_folder`, …) to the same table.
- Done ops are deleted, not kept. `state = 'done'` exists only inside the
  transaction that removes them.

## Sub-phases and steps

### 11.1 `pending_ops` queue

**Outcome:** A typed, durable queue per account that survives restarts.

- [ ] **11.1.1 Add the migration and repository.** Create
  `1101_pending_ops.sql` (DDL above) and `crates/mrv-store/src/repos/pending_ops/pending_ops_repo.rs` with
  `insert(tx, &NewPendingOp) -> PendingOpId`, `claim_batch(conn, account, now, limit) -> Vec<PendingOpRow>`
  (sets `in_flight`), `complete(tx, ids)` (deletes rows), `fail(tx, id, err, next_attempt_at)`,
  `release_in_flight(conn)` (startup: `in_flight` → `pending`, like the jobs
  table) and `counts(conn, account) -> OpCounts`. **Check:**
  `cargo nextest run -p mrv-store pending_ops`.
- [ ] **11.1.2 Define the payloads.** `crates/mrv-sync/src/pending_ops/payload.rs`:
  `enum PendingOpPayload { SetFlags(SetFlagsOp), Move(MoveOp), Copy(CopyOp), Delete(DeleteOp), Append(AppendOp), Expunge(ExpungeOp) }`
  with `#[serde(tag = "kind")]`. `SetFlagsOp { folder_id, message_ids, add: ImapFlags, remove: ImapFlags, add_keywords, remove_keywords }`;
  `MoveOp { src_folder_id, dest_folder_id, message_ids, origin: MoveOrigin }`;
  `DeleteOp { folder_id, message_ids, mode: DeleteMode::{MarkDeleted, Expunge} }`;
  `AppendOp { folder_id, message_id, blob_hash, flags, keywords, internal_date, replaces: Option<MessageId> }`.
  Write `plan/decisions/0032-pending-op-model.md` (deltas, message IDs, creation
  order). **Check:** serde round-trip tests with `insta` snapshots.
- [ ] **11.1.3 Report queue state.** Emit `CoreEvent::PendingOpsChanged { account, pending, failed }`
  after every commit that touches the queue, and add
  `SyncService::pending_counts()` plus the Tauri command `sync_pending_counts`.
  **Check:** `cargo nextest run -p mrv-sync pending_events`.
- [ ] **11.1.4 Commit.** `feat(sync): durable pending ops queue`.

### 11.2 Optimistic local apply

**Outcome:** Actions change the local database and queue their ops in one
transaction, and the UI reflects a flag change within one frame (B11).

- [ ] **11.2.1 Model user actions.** `crates/mrv-sync/src/actions/action.rs`:
  `enum MessageAction { SetRead { read }, SetStarred { on }, SetTag { key, on }, ClearTags, Move { dest }, Copy { dest }, Delete, Archive }`
  and `struct ActionRequest { target: ActionTarget, action: MessageAction }`, where
  `ActionTarget::{Messages(Vec<MessageId>), Threads(Vec<ThreadId>), View { view, except: Vec<MessageId> }}`
  lets "select all" stay a query. **Check:** unit tests for target expansion in
  `actions/target.rs` (`resolve_targets(tx, target) -> Vec<LocatedMessage>`,
  grouped by account and folder through `message_locations`).
- [ ] **11.2.2 Apply flags locally.** `crates/mrv-sync/src/actions/apply/apply_flags.rs`:
  `apply_flags(tx, located, change) -> AppliedFlags` updates `messages.flags`,
  `message_tags`, `folders.unread_count` and `threads.unread_count` by deltas
  (no full recount), and records per message which bits really changed (for
  undo). **Check:** `cargo nextest run -p mrv-sync apply_flags`.
- [ ] **11.2.3 Apply moves, copies and deletes locally.** In `actions/apply/`:
  `apply_move.rs` repoints `message_locations.folder_id` and clears
  `remote_uid`/`modseq`; `apply_copy.rs` adds a location row; `apply_delete.rs`
  follows the Phase 6.7.1 account setting `imap.delete_model` (`move_to_trash` default, from
  `delete_model = 1`; `mark_deleted` sets `IMAPDeleted` `0x00200000` and hides
  the row; `delete_now`). Deleting inside Trash always expunges. Counts are
  updated by deltas. **Check:** table tests per delete model.
- [ ] **11.2.4 Add `ActionService::perform`.** `crates/mrv-sync/src/actions/service.rs`:
  `perform(req) -> Result<ActionReceipt, ActionError>` runs resolve, apply and
  `pending_ops::insert` inside one `WriterHandle::write` transaction (Phase 4.1.2 writer
  actor), tags every op with a new `undo_group` (UUID v7), commits, asks the
  Phase 4.6.6 `LiveViews` registry to rebuild views whose filter matches the
  changed messages (today it only reacts to `MessagesIngested`), emits
  `MessagesChanged` and `FolderCountsChanged`, and wakes the account's replayer.
  Local-account messages get no ops. Expose it as `Core::actions()` and the Tauri
  command `actions_perform` in `src-tauri/src/features/actions/commands.rs`.
  **Check:** `crates/mrv-sync/tests/perform_is_atomic.rs` makes the op insert fail
  and asserts the flags did not change.
- [ ] **11.2.5 Patch the UI before the round trip.** Create
  `features/message-actions/` in the standard feature layout.
  `use-message-action.ts` wraps a TanStack `useMutation` whose `onMutate` calls
  `patchRows(cache, req)` from `patch-rows.logic.ts` on every cached window of
  the open view, and rolls back with an error toast if the command fails.
  Emit `performance.mark("mrv:action-applied")` after the patch. **Check:**
  `patch-rows.logic.test.ts`.
- [ ] **11.2.6 Measure B11.** `apps/desktop/e2e/perf/flag-latency.spec.ts` clicks
  the star on 50 rows in browser mode and measures click → `mrv:action-applied`
  → next animation frame. **Check:** p95 ≤ 16 ms; record it in
  `bench/baseline.json`.
- [ ] **11.2.7 Commit.** `feat(actions): optimistic local apply with queued ops`.

### 11.3 Replaying to the server

**Outcome:** One replay worker per account sends queued ops in order, retries
transient failures with backoff, and shows failures the user can act on.

- [ ] **11.3.1 Add backend operations.** Extend `MailBackend` in
  `crates/mrv-sync/src/backend/ops.rs` with `store_flags`, `copy_messages`,
  `move_messages`, `append_message`, `expunge`, and
  `find_uid_by_message_id`. Results carry `UidMap` (source UID → destination UID)
  when the server reports one. **Check:** `cargo check -p mrv-sync`.
- [ ] **11.3.2 Build UID sets that fit.** `crates/mrv-imap/src/messages/uid_set.rs`:
  `fn chunk_uid_sets(uids: &[u32], max_bytes: usize) -> Vec<String>` compresses
  runs (`1:5,9`) and splits so every command line stays under 8,000 bytes, as
  `nsImapProtocol::Copy` loops with `AllocateImapUidString`. **Check:** unit tests
  and a `proptest` that chunks always cover the input exactly once.
- [ ] **11.3.3 Store flags and keywords.** `crates/mrv-imap/src/messages/store_flags.rs`:
  `UID STORE <set> +FLAGS.SILENT (...)` and `-FLAGS.SILENT` (RFC 9051 §6.4.6).
  Keywords are sent only if `PERMANENTFLAGS` contains `\*` or lists them;
  otherwise the tag stays local and a one-time warning is logged, as in
  `test_storeCustomKeywords.js`. **Check:** `crates/mrv-sync/tests/test_flags_and_keywords.rs`.
- [ ] **11.3.4 Write the replayer.** `crates/mrv-sync/src/replay/replayer.rs`:
  `run_replayer(ctx, wake: Notify, shutdown)` waits for a wake-up or the earliest
  `next_attempt_at`, skips while the account is offline or needs auth, claims up
  to 200 ops in `id` order, runs them through `coalesce` (11.5), executes each
  batch, and completes or fails it. `replay/outcome.rs` maps errors: transient →
  retry with the Phase 10.3 `Backoff`; `NO [TRYCREATE]`, `[NONEXISTENT]` or more
  than 8 attempts → `failed`. Release `in_flight` rows on startup. Start it from
  `AccountSupervisor`. **Check:** `crates/mrv-sync/tests/replay_order.rs`.
- [ ] **11.3.5 Execute deletes and expunges.** `replay/exec_delete.rs`:
  `MarkDeleted` → `UID STORE +FLAGS.SILENT (\Deleted)`. `Expunge` → `UID EXPUNGE <set>`
  with UIDPLUS (RFC 4315 §2.1); without UIDPLUS, plain `EXPUNGE` only when
  `imap.expunge_after_delete` is on (default off, from
  `mail.imap.expunge_after_delete`), otherwise the messages stay `\Deleted`.
  **Check:** fake-server tests for both capability sets.
- [ ] **11.3.6 Show failed changes.** In `features/sync-status/failed-ops/` add
  `failed-ops-dialog.tsx` listing failed ops in words ("Move 3 messages to
  Projects: folder no longer exists") with Retry (resets attempts) and Discard
  (deletes the op and resyncs that folder so local state matches the server).
  Commands `sync_retry_op` and `sync_discard_op`. **Design refs:** `sync-status`,
  `dialog`. **Check:** `failed-ops-dialog.test.tsx`.
- [ ] **11.3.7 Commit.** `feat(sync): replay pending ops per account`.

### 11.4 Move/copy with UIDPLUS and MOVE

**Outcome:** Moves use `UID MOVE` when possible, fall back cleanly, and always try
to learn the new UIDs.

- [ ] **11.4.1 Move with MOVE.** `crates/mrv-imap/src/messages/move_messages.rs`:
  with the `MOVE` capability send `UID MOVE` (RFC 6851 §3.1) and read `COPYUID`
  from the untagged `OK` sent before the expunges (§4.3). Port
  `test_imapMove.js` (the server must see `UID MOVE`, the source ends empty, the
  destination has one message). **Check:** `cargo nextest run -p mrv-sync test_imap_move`.
- [ ] **11.4.2 Fall back to COPY.** `crates/mrv-imap/src/messages/copy_then_delete.rs`:
  `UID COPY` (read `COPYUID` from the tagged `OK`, RFC 4315 §3), then
  `UID STORE +FLAGS.SILENT (\Deleted)`, then `UID EXPUNGE` when UIDPLUS exists
  (11.3.5 rule otherwise). **Check:** a fake-server profile without MOVE.
- [ ] **11.4.3 Find UIDs without UIDPLUS.** `crates/mrv-imap/src/messages/find_by_message_id.rs`:
  `UID SEARCH UNDELETED HEADER Message-ID <id>` (quoted or literal as RFC 9051
  §4.3 requires), then `UID FETCH … BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)]` to keep
  exact matches only, then pick the highest UID. A failed search leaves the UID
  unknown; the next Phase 9 sync matches the message by Message-ID. Port
  `test_appendWithoutAppendUid.js`. **Check:**
  `cargo nextest run -p mrv-sync test_append_without_append_uid`.
- [ ] **11.4.4 Write back new UIDs.** `crates/mrv-sync/src/replay/write_back.rs`:
  `apply_uid_map(tx, dest_folder, map)` sets `message_locations.remote_uid`. An op
  whose message has no UID yet in its folder waits (`next_attempt_at` + 5 s)
  until the UID is known or the folder syncs. **Check:**
  `crates/mrv-sync/tests/flag_after_move.rs` (star a message right after moving it).
- [ ] **11.4.5 Move between accounts.** `crates/mrv-sync/src/actions/cross_account.rs`:
  a move to another account becomes an `append` on the destination account (raw
  bytes from the blob store, downloaded first if `body_state < 3`) plus a
  `delete` on the source, in one undo group. The delete runs only after the
  append succeeds. **Check:** `crates/mrv-sync/tests/cross_account_move.rs`.
- [ ] **11.4.6 Commit.** `feat(imap): move and copy with uidplus, move and message-id fallback`.

### 11.5 Merging related ops

**Outcome:** Fewer round trips, and offline toggling doesn't replay pointless work.

- [ ] **11.5.1 Coalesce batches.** `crates/mrv-sync/src/replay/coalesce.rs`:
  `fn coalesce(ops: &[PendingOp]) -> Vec<OpBatch>`. Neighbouring `SetFlags` ops
  on the same folder with the same change join into one `STORE`
  (`ProcessFlagOperation`); neighbouring moves with the same source and
  destination join into one UID set (`nsImapMoveCoalescer::AddMove`). Ops of
  different kinds that touch the same message are never reordered. **Check:**
  unit tests in `coalesce_tests.rs`.
- [ ] **11.5.2 Fold new ops into the queue.** `crates/mrv-sync/src/pending_ops/fold.rs`:
  `fold_into_queue(tx, new_op) -> FoldResult`, called by `perform` before insert.
  Rules on ops still `pending`: a flag change that exactly reverses a queued one
  removes both; a move of a message whose earlier move hasn't run rewrites that
  op's destination (A→B then B→C becomes A→C, B→A removes both), like
  `RemoveMove`; an `append` with `replaces` drops the queued append of the draft
  it replaces. **Check:** table tests.
- [ ] **11.5.3 Prove it with a property test.** `crates/mrv-sync/tests/prop_coalesce.rs`:
  random op sequences applied raw and folded/coalesced to a model mailbox give the
  same final state. **Check:** `cargo nextest run -p mrv-sync prop_coalesce`.
- [ ] **11.5.4 Commit.** `perf(sync): merge and cancel related pending ops`.

### 11.6 Undo

**Outcome:** The last actions can be undone from a toast or with Ctrl+Z, whether
or not they reached the server yet.

- [ ] **11.6.1 Compute inverses.** `crates/mrv-sync/src/undo/inverse.rs`:
  `fn inverse_of(applied: &AppliedAction) -> Option<MessageAction>`. Flags undo
  only the bits that changed; move, archive and delete-to-Trash move each message
  back to its own source folder; copy deletes the copies; expunge and permanent
  delete return `None`. Write `plan/decisions/0033-undo-model.md`. **Check:**
  unit tests.
- [ ] **11.6.2 Keep an undo stack.** `crates/mrv-sync/src/undo/undo_stack.rs`:
  `UndoStack` (depth 20, in memory, cleared on restart) of
  `UndoEntry { group, label, inverse, created_at }`. `undo(group)` first tries
  to cancel: if every op of the group is still `pending`, delete them and restore
  local state (as `nsImapOfflineTxn::UndoTransaction`). Otherwise it performs the
  inverse as a new action (as `nsImapMoveCopyMsgTxn::UndoTransaction`). Redo is
  skipped: the toast pattern only offers undo. **Check:** port
  `test_imapUndo.js` and `test_imapOfflineMoveUndo.js` in
  `crates/mrv-sync/tests/test_undo.rs`.
- [ ] **11.6.3 Expose undo.** `ActionService::undo(group: Option<UndoGroup>)`, the
  Tauri command `actions_undo`, and `CoreEvent::UndoAvailable { group, label }`.
  **Check:** `cargo nextest run -p mrv-sync undo_service`.
- [ ] **11.6.4 Add the undo toast.** `features/message-actions/undo-toast/undo-toast.tsx`
  shows the label ("Moved 3 messages to Projects") with an Undo button for 8 s.
  Ctrl+Z undoes the last action when focus is not in a text field.
  **Design refs:** `toast`, `tooltip`. **Check:** `undo-toast.test.tsx`.
- [ ] **11.6.5 Commit.** `feat(actions): undo groups and undo toast`.

### 11.7 Offline mode and conflict rules

**Outcome:** The app works the same offline. On reconnect the server wins on
flags, local pending ops are replayed on top, and items deleted on the server
are dropped.

- [ ] **11.7.1 Add "Work offline".** App setting `sync.work_offline` and
  `SyncService::set_work_offline(bool)`. The effective state is "online and not
  work-offline"; supervisors stop IDLE, polling and replay while offline. Add the
  toggle to the `sync-status` menu. **Check:** `crates/mrv-sync/tests/work_offline.rs`.
- [ ] **11.7.2 Rebase flags on sync.** `crates/mrv-sync/src/conflict/rebase_flags.rs`:
  `fn rebase_flags(server: FlagState, pending: &[FlagDelta]) -> FlagState`
  starts from the server's flags and keywords and applies each pending delta in
  queue order. Call it from the Phase 9 code that writes fetched flags, for every
  message with pending flag ops. **Check:** table tests (server unread + local
  pending read = read; server starred + no pending = starred).
- [ ] **11.7.3 Drop ops for vanished messages.** `crates/mrv-sync/src/conflict/drop_vanished.rs`:
  when sync removes a UID (VANISHED, EXPUNGE or a UID gap), remove that message
  from pending ops in that folder and delete ops left with no targets. The local
  location is removed too: deleted on the server means gone. **Check:** unit tests.
- [ ] **11.7.4 Handle UIDVALIDITY changes.** In the Phase 9.6 reset path, mark all
  pending ops of that folder `failed` with `last_error = 'uidvalidity_changed'`,
  as `DeleteAllOfflineOpsForCurrentDB` does, so they show in the failed list.
  **Check:** `crates/mrv-sync/tests/uidvalidity_drops_ops.rs`.
- [ ] **11.7.5 Port the offline playback tests.** `test_offlinePlayback.js`:
  offline, flag two messages, move them to `secondFolder` and `thirdFolder`, and
  append a message file to the Inbox; online, after replay each folder holds the
  right message. Also port `test_imapMoveWhileOffline.js` and
  `test_multiFolderMove.js`. **Check:**
  `cargo nextest run -p mrv-sync test_offline_playback test_offline_moves`.
- [ ] **11.7.6 Show waiting changes.** `features/sync-status/` shows
  "Offline · N changes waiting" and, while replaying, "Saving N changes…".
  **Design refs:** `sync-status`. **Check:** component test.
- [ ] **11.7.7 Commit.** `feat(sync): offline mode and server-wins conflict rules`.

### 11.8 Action UI (hover actions, context menu, shortcuts)

**Outcome:** Every action is reachable by mouse, keyboard and menu.

- [ ] **11.8.1 Hover actions.** Fill `features/message-list/row/row-hover-actions.tsx`
  with `icon-button`s for Archive, Delete, Mark read/unread and Star, each with a
  tooltip and shortcut hint. They also show on keyboard focus.
  **Design refs:** `row-hover-actions`, `tooltip`. **Check:** `row-hover-actions.test.tsx`.
- [ ] **11.8.2 Context menu and folder picker.** `features/message-actions/context-menu/message-context-menu.tsx`:
  Mark read/unread, Star, Tag ▸ (checkable list from `tags`), Move to ▸, Copy to ▸,
  Archive, Delete, and "Mark as junk" disabled with `TODO(phase-17.5.1)`.
  `features/message-actions/folder-picker/` is a searchable folder list.
  **Design refs:** `context-menu`, `dropdown-menu`. **Check:** component tests.
- [ ] **11.8.3 Bulk bar.** `features/message-list/bulk-bar/bulk-bar.tsx` appears
  with 2+ selected rows: count, Archive, Delete, Read, Star, Tag, Move, and
  "Select all N in this view" which sends `ActionTarget::View`.
  **Design refs:** `row-selected`. **Check:** `bulk-bar.test.tsx`.
- [ ] **11.8.4 Shortcuts.** Add to `shared/keyboard/default-keymap.ts` (Phase 3.6.2): M (toggle read),
  S (star), A (archive), Delete/Backspace (delete), 1–5 (toggle `$label1`–`$label5`),
  0 (clear tags), Ctrl+Z (undo). They act on the selection, appear in the
  shortcuts sheet and as palette commands. **Design refs:** `keyboard-shortcuts-sheet`,
  `command-palette`. **Check:** `apps/desktop/e2e/message-actions.spec.ts`.
- [ ] **11.8.5 Tags as keywords.** `crates/mrv-mailbox/src/tags/default_tags.rs`:
  `ensure_default_tags(tx)` inserts `$label1` Important, `$label2` Work,
  `$label3` Personal, `$label4` To Do, `$label5` Later, with color names mapped
  from `mailnews.labels.color.N` to `label-pill` palette tokens.
  `tags/tag_key.rs`: `tag_key_for(name) -> String` follows `nsMsgTagService::AddTag`
  and `MakeHashedTagKey`. Rows show tag pills. **Design refs:** `label-pill`.
  **Check:** `cargo nextest run -p mrv-mailbox tag_key`.
- [ ] **11.8.6 Notification actions.** Resolve `TODO(phase-11.8.6)`: single-message
  notifications get Mark as read and Delete, run through `ActionService`
  (`mail.biff.alert.enabled_actions`). **Check:** manual check 6.
- [ ] **11.8.7 Simple archive.** `crates/mrv-sync/src/actions/archive_target.rs`:
  the destination is the identity setting `copies.archives_folder` (Phase 6.7.1),
  else the account's folder with the `Archive` flag (`0x00004000`). With
  neither, or with `copies.archive_enabled` off, Archive is disabled and its
  tooltip says why. Leave
  `TODO(phase-18.4.1): year and month archive folders`. **Check:** unit test.
- [ ] **11.8.8 Commit.** `feat(actions): hover actions, context menu, bulk bar and shortcuts`.

## Learning site pages

Site: `learn/phase-11/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-the-pending-ops-table.md`: the migration, `PendingOpPayload`, and why payloads hold deltas and message IDs.
2. `04-walkthrough/02-one-transaction.md`: `ActionService::perform`, `apply_flags`, `apply_move`, and the atomicity test.
3. `04-walkthrough/03-optimistic-ui.md`: `use-message-action.ts`, `patchRows` and the B11 measurement.
4. `04-walkthrough/04-the-replayer.md`: `run_replayer`, outcome mapping and backoff, compared with `nsImapOfflineSync::ProcessNextOperation`.
5. `04-walkthrough/05-move-copyuid-and-fallbacks.md`: `UID MOVE`, COPY + EXPUNGE, `find_by_message_id`, and the ported append tests.
6. `04-walkthrough/06-merging-ops.md`: `coalesce`, `fold_into_queue` and the property test, compared with `nsImapMoveCoalescer`.
7. `04-walkthrough/07-undo-groups.md`: `inverse_of`, `UndoStack`, cancel-or-invert.
8. `04-walkthrough/08-offline-and-conflicts.md`: `rebase_flags`, `drop_vanished`, the UIDVALIDITY rule and the offline playback test.
9. `04-walkthrough/09-action-ui-and-tags.md`: hover actions, bulk bar, shortcuts and the tag-to-keyword mapping.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Queue repository | `crates/mrv-store/src/repos/pending_ops/pending_ops_repo.rs` | Claim, complete, fail, release |
| Atomic perform | `crates/mrv-sync/tests/perform_is_atomic.rs` | Apply and enqueue commit together |
| Local apply | `crates/mrv-sync/src/actions/apply/*` | Flags, moves, copies, delete models, counts |
| UID sets | `crates/mrv-imap/src/messages/uid_set.rs` | Compression and 8,000-byte split |
| Replay order | `crates/mrv-sync/tests/replay_order.rs` | Creation order kept, retries, failures |
| Move | `crates/mrv-sync/tests/test_imap_move.rs` | Port: UID MOVE when supported |
| Append fallback | `crates/mrv-sync/tests/test_append_without_append_uid.rs` | Port: eight scenarios |
| Flags and keywords | `crates/mrv-sync/tests/test_flags_and_keywords.rs` | Ports: flag change, custom keywords |
| Coalescing | `crates/mrv-sync/tests/prop_coalesce.rs`, `replay/coalesce_tests.rs` | Same end state, fewer commands |
| Undo | `crates/mrv-sync/tests/test_undo.rs` | Ports: online and offline undo |
| Offline playback | `crates/mrv-sync/tests/test_offline_playback.rs`, `test_offline_moves.rs` | Ports: offline flags, moves, append |
| Conflicts | `crates/mrv-sync/src/conflict/*`, `tests/uidvalidity_drops_ops.rs` | Server wins, vanished dropped, UIDVALIDITY |
| Tag keys | `crates/mrv-mailbox/src/tags/tag_key_tests.rs` | Port of `test_nsIMsgTagService.js` |
| UI | `features/message-actions/**/*.test.tsx`, `features/message-list/bulk-bar/*.test.tsx` | Patching, toast, menus, bulk bar |
| E2E | `apps/desktop/e2e/message-actions.spec.ts`, `e2e/perf/flag-latency.spec.ts` | Shortcuts, undo, B11 |

Command: `just test` (plus `just e2e`)

**Manual checks**

1. Hover a row and click Star → the star fills immediately; another client shows the message flagged within seconds.
2. Select five rows and press A → they leave the list; the toast says "Archived 5 messages · Undo"; click Undo → they return to the same place.
3. Right-click a message → Tag ▸ Work → a "Work" pill appears; Thunderbird on the same account shows the Work tag.
4. Turn the network off, mark ten messages read and move three → the sync status says "Offline · 4 changes waiting" (merged); turn it on → the count drops to zero.
5. While offline, star a message, then delete it on the server from another client, then go online → the message disappears and no error is shown.
6. Get a new-mail notification and click Mark as read → the message is read in the list.
7. Delete the destination folder on the server, then move a message there → the failed changes dialog explains it; Discard restores the message.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] B11: flag change reflected in the UI ≤ 16 ms (p95), recorded in `bench/baseline.json`.
- [ ] All listed Thunderbird tests are ported and pass against the fake server, with and without MOVE and UIDPLUS.
- [ ] Decisions 0032 and 0033 are recorded.
- [ ] The learning site `learn/phase-11/` builds with `just learn-phase 11`, all 9 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step, such as `TODO(phase-18.4.1)`).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`.
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots (hover actions, bulk bar, undo toast, offline status) into `learn/phase-11/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 11`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
