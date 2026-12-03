# Phase 18: Folders, tags and archiving

> Part E: Find and organize · Previous: [Phase 17](phase-17-junk.md) · Next: [Phase 19](phase-19-gmail-m365.md)

## Goal and visible result

**Goal:** Manage folders on the server (create, rename, move, delete,
subscribe) as queued pending ops, with drag and drop and a folder context menu.
Manage tags with colors and the 1–9 shortcuts. Archive into yearly or monthly
folders with Thunderbird's rules. Add per-folder retention and a compaction job
that garbage-collects blobs and expunges.

**Visible result:**

1. Right-click Inbox → **New subfolder** → "Projects". It appears at once; a
   moment later Thunderbird on the same account shows it too.
2. Drag "Projects" onto "Work": it nests there. Press `F2`, rename it "Clients".
   Turn the network off, delete it: it moves to Trash locally, and the server
   catches up when you reconnect.
3. Settings → Tags: add "Invoices" in green, drag it to position 3. Select a
   message, press `3`: the green pill appears; press `3` again: it goes away.
4. Set the identity's archive option to "Monthly". Select mail from March 2024
   and press `A`: it lands in `Archives/2024/2024-03`, created on the fly.
5. Folder properties for "Newsletters" → keep messages for 30 days. Run
   **Compact all**: a progress toast ends with "Recovered 412 MB", and old
   newsletters are gone.

## Pre-phase checklist

- [ ] Phase 17 is marked done in `plan/README.md`.
- [ ] These names from earlier phases exist; if one differs, fix the steps first (rules §9): `PendingOpPayload` and the replayer (11.1.2, 11.3), `ActionService::perform` and `MessageAction::Archive` with `archive_target.rs` and its `TODO(phase-18.4.1)` (11.8.7), `ExpungeOp` and the `imap.delete_model` setting (11.2.3), `plan_reconcile` and decision 0026 (8.6.2), `folder_properties` `imap.subscribed` (8), `features/folder-tree/` (8.8.2), `default_tags.rs`, `tag_key_for` and the 1–5 tag keys (11.8.4–11.8.5), the identity keys `copies.archive_enabled` and `copies.archives_folder` (6.7), `BlobStore` (4.2), `run_archive_filters` (16.4.5) and the `mrv-jobs` runner (4.7).
- [ ] The fake IMAP server supports `CREATE`, `RENAME`, `DELETE`, `SUBSCRIBE`, `UNSUBSCRIBE` and the `ALREADYEXISTS`/`NONEXISTENT` response codes (add them in 18.1.2 if missing).
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 18` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/imap/src/nsImapMailFolder.cpp` | `CreateSubfolder`, `RenameWithListener`, `RenameLocal`, `DeleteSelf` (move to Trash unless in Trash, shared namespace, or Trash cannot hold children; else `DeleteFolder`), `ApplyRetentionSettings` (autosync max age marks `pendingRemoval`), `ExpungeAndCompact` (retention, then expunge, then compact) | **Copy** the delete-to-Trash rules and the compaction order |
| `TB/mailnews/imap/src/nsImapService.cpp` | `CreateFolder`, `MoveFolder`, `DeleteFolder`, `UnsubscribeFolder` | **Simplify** into pending-op payloads |
| `TB/mail/base/content/about3Pane.js` | `folderPaneContextMenu` items, `_updateCommandStates` (`canRename`, `deletable`, offline rules), folder drag-over rules in `_onDragOver` (not onto itself or its parent, not into a descendant, no-rename folders only reorder), `_onDrop`, manual reordering | **Copy** the drop rules and the menu; rebuild the UI |
| `TB/mailnews/base/content/newFolderDialog.js`, `renameFolderDialog.js` | Name validation and parent choice | **Copy** the checks |
| `TB/mailnews/base/content/subscribe.js` | The subscribe tree, search box and check boxes | **Simplify** |
| `TB/mailnews/base/src/nsMsgTagService.cpp` | `AddTag`, `GetAllTags` sort by ordinal then key, `SetColorForKey`, `SetOrdinalForKey`, `DeleteKey`, `SetupLabelTags` | **Copy** ordering and key rules |
| `TB/mail/base/content/mailCommon.js` | `cmd_tag1`…`cmd_tag9` → `_toggleMessageTagKey(n)` (n-th tag in `getAllTags()` order, toggle based on the first selected message), `_removeAllMessageTags` | **Copy** |
| `TB/mail/base/content/mainKeySet.inc.xhtml` | `key_tag0`…`key_tag9` with `modifiers="shift any"` for AZERTY layouts | **Copy** |
| `TB/mail/base/content/newTagDialog.js` | New tag name and color validation | **Copy** the validation |
| `TB/mail/modules/MessageArchiver.sys.mjs` | `archiveMessages` (batch key: source folder + year + month + structure), `filterBatch` (Archive filters first), `continueBatch` (skip filter-moved messages; single folder when the root cannot have children or on Gmail; year then `YYYY-MM` nesting; keep structure below the root, dropping Inbox unless `recreateInbox`; copy instead of move when the source cannot delete), one archiver at a time | **Copy** |
| `TB/mailnews/base/prefs/content/am-archiveoptions.js` | Granularity, keep structure, recreate Inbox, `updateArchiveExample` | **Copy** the options and the example line |
| `TB/mailnews/mailnews.js` | `archive_granularity` 1, `archive_keep_folder_structure` false, `archive_recreate_inbox` false, `mail.purge_threshold_mb` 500, `mail.prompt_purge_threshold`, `mail.server.default.retainBy` | **Copy** the defaults |
| `TB/mailnews/db/msgdb/public/nsIMsgDatabase.idl` | `nsIMsgRetentionSettings`: `retainByPreference` (all, by age, by count), `daysToKeepHdrs`, `numHeadersToKeep`, `applyToFlaggedMessages`, `useServerDefaults` | **Copy** the model |
| `TB/mailnews/db/msgdb/src/nsMsgDatabase.cpp` | `ApplyRetentionSettings` (never Drafts, Templates, Outbox), `FindMessagesOlderThan`, `FindExcessMessages` | **Copy** |
| `TB/mailnews/base/content/RetentionSettingsUI.mjs` | The retention controls and their disabled states | **Copy** the behavior |
| `TB/mailnews/base/src/nsMsgPurgeService.cpp` | Periodic purge timing | **Simplify** into a daily job |
| `TB/mailnews/base/src/FolderCompactor.cpp` | `BuildKeepMap` (drop `pendingRemoval` local copies), `SpaceRequiredToCompact`, `CanCompactNow` (skip folders with offline ops), `BatchCompactor::StartNext` retries (`kMaxAttempts`), `GUIShowDoneMsg` (bytes recovered) | **Simplify** into blob garbage collection plus expunge |

**Thunderbird tests to port:** `TB/mailnews/imap/test/unit/test_imapCreateRenameEscaping.js`, `test_imapRename.js`, `test_imapDeleteSharedFolder.js`, `test_subscribeWithSubfolder.js` (folder ops on the fake server); `TB/mailnews/base/test/unit/test_renameFolder.js` and `test_createSubfolder.js` (name rules); `TB/mailnews/base/test/unit/test_nsIMsgTagService.js` (tag rules); `TB/mail/base/test/unit/test_archive.js` (local and IMAP archiving); `TB/mailnews/base/test/unit/test_retention.js`; `TB/mailnews/base/test/unit/test_folderCompact.js` (ideas for the GC tests); `TB/mail/base/test/browser/browser_dragDropFolders.js` and `browser_archive.js` (as Playwright specs).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `folder-tree` | 18.2.1–18.2.3 | Inline rename, drop target highlight, insert indicator, disabled drop |
| `context-menu` | 18.2.1 | Folder menu with disabled items |
| `dialog` | 18.2.4, 18.2.5 | New folder, delete confirm, subscribe, folder properties |
| `sidebar-item` | 18.2.2 | Row states while dragging |
| `label-pill` | 18.3.3, 18.3.4 | Color palette, pill preview, shortcut number |
| `settings-modal`, `settings-row` | 18.3.3, 18.4.5, 18.5.4 | Tags page, archive options, retention section |
| `toast` | 18.1.7, 18.4.4, 18.5.7 | Op failure, archive result, compaction result |
| `loading-state` | 18.5.6 | Compaction progress |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 18` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1801_blob_gc.sql`:

```sql
CREATE INDEX messages_blob_hash ON messages(blob_hash) WHERE blob_hash IS NOT NULL;
```

No new tables. New `pending_ops` kinds (payload JSON): `create_folder`,
`rename_folder` (also used for moves), `delete_folder`, `subscribe_folder`.
New `folder_properties`: `retention.mode` (`inherit`|`all`|`by_age`|`by_count`),
`retention.days`, `retention.keep`, `retention.apply_to_starred`,
`retention.offline_body_days`, `retention.last_applied_at`. New settings:
`account:<id>` `retention.default` (JSON, same fields);
`identity:<id>` `archive.granularity` (`none`|`yearly`|`monthly`, default
`yearly`), `archive.keep_folder_structure` (false), `archive.recreate_inbox`
(false), next to Phase 6's `copies.archive_enabled` and `copies.archives_folder`;
`app` `compaction.threshold_mb` (500), `compaction.prompt` (true),
`compaction.last_run_at`. Tag colors stay `label-pill` palette names (Phase 11.8.5).

## Sub-phases and steps

### 18.1 Folder operations on the server

**Outcome:** Create, rename, move, delete and subscribe apply locally at once and
replay to the server through `pending_ops`.

- [ ] **18.1.1 Write decision 0047.** `plan/decisions/0047-folder-operations.md`: folder ops are pending ops in the account's queue (creation order keeps a create before moves into it); delete moves to Trash under `DeleteSelf`'s rules; Inbox and special-use folders cannot be renamed, moved or deleted; a rename onto an existing server name fails and is rolled back; server-side renames are matched by UIDVALIDITY (18.1.6). **Check:** the file exists.
- [ ] **18.1.2 Add the IMAP commands.** `crates/mrv-imap/src/folders/manage.rs`: `create(conn, path)`, `rename(conn, from, to)`, `delete(conn, path)`, `subscribe(conn, path, on)`, encoding names with modified UTF-7 unless `UTF8=ACCEPT` is on (RFC 3501 §5.1.3) and mapping `[ALREADYEXISTS]`/`[NONEXISTENT]` (RFC 5530) to typed errors. Add any missing commands to `crates/mrv-testkit/src/fake_imap/commands/`. **Check:** port `test_imapCreateRenameEscaping.js` to `crates/mrv-imap/tests/test_create_rename_escaping.rs`.
- [ ] **18.1.3 Add the payloads.** In `crates/mrv-sync/src/pending_ops/payload.rs`: `CreateFolder(CreateFolderOp { folder_id, remote_path })`, `RenameFolder(RenameFolderOp { folder_id, from_path, to_path })`, `DeleteFolder(DeleteFolderOp { folder_id, remote_path })`, `SubscribeFolder(SubscribeFolderOp { folder_id, remote_path, on })`. **Check:** insta round-trip snapshots.
- [ ] **18.1.4 Validate names and targets.** `crates/mrv-sync/src/folders/rules.rs`: `validate_new_name(parent, name, delimiter) -> Result<(), FolderRuleError>` (not empty, no delimiter, not `.`/`..`, no sibling with the same name, `INBOX` case-insensitive) and `can_rename(folder)`, `can_delete(folder)`, `can_move(folder, target)` (not into itself or a descendant, not under `ImapNoinferiors`, not across accounts) from `about3Pane.js` and `newFolderDialog.js`. **Check:** port `test_renameFolder.js` and `test_createSubfolder.js` cases to `crates/mrv-sync/tests/folder_rules.rs`.
- [ ] **18.1.5 Apply locally.** `crates/mrv-sync/src/folders/folder_actions.rs`: `FolderActionService::perform(FolderAction) -> Result<FolderReceipt, FolderError>` with `FolderAction::{Create { parent, name }, Rename { folder, name }, Move { folder, new_parent }, Delete { folder }, Subscribe { folder, on }}`. One writer transaction updates `folders` (rename rewrites `remote_path` of all descendants), queues the op and emits `FolderTreeChanged`. Delete follows `DeleteSelf`: inside Trash, shared namespaces (`ImapPublic`, `ImapOtherUser`) or when Trash has `ImapNoinferiors` → hard delete (children first, deepest first, because IMAP `DELETE` leaves inferiors, RFC 3501 §6.3.4); otherwise a move under Trash. Local and POP3 accounts get no ops. Expose `Core::folders()` and `src-tauri/src/features/folders/commands.rs` (`folders_create`, `folders_rename`, `folders_move`, `folders_delete`, `folders_subscribe`). **Check:** `cargo nextest run -p mrv-sync folder_actions`.
- [ ] **18.1.6 Replay and match renames.** `crates/mrv-sync/src/replay/folder_ops.rs` runs the four payloads; `ALREADYEXISTS` on create and `NONEXISTENT` on delete count as done; a failed rename moves the folder back locally and emits `CoreEvent::FolderOpFailed { folder, reason }`. New folders are subscribed when the account uses subscriptions. In `plan_reconcile` (8.6.2), skip folders with pending folder ops, and pair a vanished local folder with a new remote folder that has the same UIDVALIDITY as a rename, keeping its messages (closes decision 0026's open point). **Check:** port `test_imapRename.js`, `test_imapDeleteSharedFolder.js` and `test_subscribeWithSubfolder.js` to `crates/mrv-sync/tests/`.
- [ ] **18.1.7 Show failures and add the CLI.** `features/folder-tree/use-folder-op-errors.ts` turns `FolderOpFailed` into a toast ("Couldn't rename 'Projects': a folder with that name exists"). `mrv folders create|rename|move|delete|subscribe` in `crates/mrv-cli/src/commands/folders.rs`. **Design refs:** `toast`. **Check:** `cargo run -p mrv-cli -- folders create 1 INBOX/Projects --data-dir .devdata`.
- [ ] **18.1.8 Commit.** `feat(sync): folder operations as pending ops`.

### 18.2 Folder UI (drag and drop, context menu)

**Outcome:** The folder tree supports a full context menu, inline rename, drag
and drop of folders and messages, manual ordering, and a subscribe dialog.

- [ ] **18.2.1 Add the folder context menu.** `features/folder-tree/context-menu/folder-context-menu.tsx`: New subfolder, Rename (`F2`), Move to…, Delete, Mark folder read, Run filters (16.5.3), Run junk controls (17.5.4), Compact (18.5.6), Subscribe…, Properties. `folder-commands.logic.ts`: `folderCommandStates(folders, online)` ports `_updateCommandStates` (multi-selection rules; rename and delete need `can_rename`/`can_delete`). **Design refs:** `context-menu`. **Check:** `folder-commands.logic.test.ts`.
- [ ] **18.2.2 Rename inline.** `features/folder-tree/rename/inline-rename.tsx`: `F2` or the menu turns the row label into an input; Enter saves through `folders_rename`, Escape cancels; errors from `validate_new_name` show under the input. **Design refs:** `folder-tree`, `sidebar-item`. **Check:** `inline-rename.test.tsx`.
- [ ] **18.2.3 Drag and drop.** `features/folder-tree/dnd/drop-rules.logic.ts`: `canDropFolder(source, target)` and `dropKind(...) -> "nest" | "reorder-before" | "reorder-after" | "none"` port `_onDragOver` (not onto itself or its parent, not into a descendant, no-rename folders only reorder, no cross-account moves). `use-folder-dnd.ts` handles folder drags (move, or reorder by `folders.sort_order` within the same parent, local only) and message drags from the list (move; `Ctrl` copies) through `ActionService`. Drop highlight and insert indicator; keyboard alternative "Move to…". **Design refs:** `folder-tree`, `sidebar-item`. **Check:** `drop-rules.logic.test.ts` and `apps/desktop/e2e/folder-dnd.spec.ts` (port of `browser_dragDropFolders.js`).
- [ ] **18.2.4 Add the folder dialogs.** `features/folder-tree/dialogs/`: `new-folder-dialog.tsx` (name, parent picker), `delete-folder-dialog.tsx` ("Move 'Projects' and 3 subfolders to Trash?", or "Delete permanently?" when the rule says hard delete), `folder-properties-dialog.tsx` (name, "Apply incoming filters to this folder" → `filters.apply_incoming` from 16.4.2, and the retention section from 18.5.4). **Design refs:** `dialog`, `settings-row`. **Check:** component tests per dialog.
- [ ] **18.2.5 Add the subscribe dialog.** `crates/mrv-sync/src/folders/subscriptions.rs`: `list_all_remote(account) -> Vec<RemoteFolderEntry { path, name, subscribed }>` (`LIST "" "*"` plus subscription state). `features/folder-tree/subscribe/subscribe-dialog.tsx`: a searchable tree with check boxes; Apply queues `SubscribeFolder` ops (`subscribe.js`). **Design refs:** `dialog`. **Check:** `subscribe-dialog.test.tsx` and `cargo nextest run -p mrv-sync subscriptions`.
- [ ] **18.2.6 Commit.** `feat(folder-tree): context menu, rename, drag and drop, subscribe`.

### 18.3 Tag management

**Outcome:** Tags can be created, renamed, recolored, reordered and deleted; keys
1–9 toggle the tag in that position.

- [ ] **18.3.1 Write decision 0048 and the tag service.** `plan/decisions/0048-tag-management.md`: the key never changes after creation (rename changes only the label, as in Thunderbird); colors are `label-pill` palette names; deleting a tag also removes its keyword from messages on the server (Thunderbird leaves it there, which makes deleted tags come back on other clients). `crates/mrv-mailbox/src/tags/tag_service.rs`: `create(label, color) -> Tag` (key from `tag_key_for`), `rename(key, label)`, `set_color(key, color)`, `reorder(keys)` (`sort_order`, as ordinals in `GetAllTags`), `usage_count(key)`. Emit `CoreEvent::TagsChanged`. **Check:** port `test_nsIMsgTagService.js` cases to `crates/mrv-mailbox/tests/test_tag_service.rs`.
- [ ] **18.3.2 Delete tags everywhere.** `crates/mrv-sync/src/actions/delete_tag.rs`: `delete_tag(key)` removes the `tags` row and its `message_tags` rows in one transaction and queues `SetFlagsOp { remove_keywords: [key] }` per folder in batches of 1,000 messages. **Check:** `crates/mrv-sync/tests/delete_tag.rs` (keyword gone on the fake server).
- [ ] **18.3.3 Build the Tags settings page.** `features/settings/tags/` (standard layout): list of tags as pills with their shortcut number (1–9 by position), inline rename, color swatches from the palette, drag to reorder, Delete with "Remove 'Work' from 214 messages?". "New tag" validates a unique, non-empty label (`newTagDialog.js`). **Design refs:** `settings-modal`, `settings-row`, `label-pill`. **Check:** `tags-settings.test.tsx`.
- [ ] **18.3.4 Tag keys 1–9 and 0.** Replace Phase 11.8.4's `$label1`–`$label5` bindings with commands `tags.toggle1`…`tags.toggle9` and `tags.clear` in `shared/keyboard/default-keymap.ts`: key N toggles the N-th tag by `sort_order`, adding it when the first selected message lacks it and removing it otherwise (`_toggleMessageTagKey`); `0` removes all tags; digits match with or without Shift (`modifiers="shift any"`). The message context menu's Tag submenu gains "New tag…" and "Manage tags…" and shows the shortcut numbers. **Design refs:** `label-pill`, `context-menu`. **Check:** `apps/desktop/e2e/tags.spec.ts`.
- [ ] **18.3.5 Commit.** `feat(tags): manage tags and tag shortcuts`.

### 18.4 Archiving rules

**Outcome:** Archive follows the identity's granularity and structure settings,
runs Archive filters first, and creates folders as needed.

- [ ] **18.4.1 Plan year and month archive folders.** Resolve `TODO(phase-18.4.1)` in `crates/mrv-sync/src/actions/archive_target.rs`. New `crates/mrv-sync/src/actions/archive/plan.rs`: `fn plan_archive(msgs: &[ArchiveInput], identities: &ArchiveSettingsMap) -> Vec<ArchiveBatch { src_folder, dest_path: Vec<String>, message_ids }>`, pure, ported from `archiveMessages` and `continueBatch`: batch key = source folder + year + month (by granularity) + structure flag; path = root, then `YYYY`, then `YYYY-MM` (local time of the message date); with `keep_folder_structure`, the source folder names below the account root, dropping Inbox unless `recreate_inbox`; forced single folder when the root has `ImapNoinferiors` (Phase 19 adds Gmail). The identity per message is the one whose address appears in To, Cc or Delivered-To, else the account default (`getIdentityForHeader`), in `archive/identity.rs`. **Check:** `cargo nextest run -p mrv-sync archive::plan` (table tests for every granularity and structure combination).
- [ ] **18.4.2 Create missing folders and move.** `archive/execute.rs`: for each batch, look up or create each path segment with `FolderActionService` (`CreateFolder` ops queue before the moves), then `MessageAction::Move` with `MoveOrigin::Archive`; copy instead of move when the source cannot delete (`canDeleteMessages`). One undo group for the moves. **Check:** `cargo nextest run -p mrv-sync archive::execute`.
- [ ] **18.4.3 Run Archive filters first.** Before executing, call `run_archive_filters(account, ids)` (16.4.5) and drop messages it moved or deleted (`filterBatch`, `FilterToMove`). **Check:** a test with an Archive filter that moves one message elsewhere.
- [ ] **18.4.4 Run archiving as a job.** `archive/job.rs`: `archive.run { message_ids }` for selections over 200 messages, with progress; only one archive job runs at a time (`gIsArchiving`). The toast says "Archived 1,204 messages into 14 folders · Undo". **Design refs:** `toast`. **Check:** port `test_archive.js` to `crates/mrv-sync/tests/test_archive.rs` (local and fake IMAP).
- [ ] **18.4.5 Add archive options.** `features/account-settings/identity-archive/archive-options.tsx` (Phase 28.3.8 later moves it): granularity (single, yearly, monthly), keep folder structure, recreate Inbox, and an example line "Archives/2024/2024-03/Work" (`updateArchiveExample`). **Design refs:** `settings-row`. **Check:** `archive-options.test.tsx` and `apps/desktop/e2e/archive.spec.ts` (port of `browser_archive.js`).
- [ ] **18.4.6 Commit.** `feat(archive): yearly and monthly archive folders`.

### 18.5 Retention and compaction

**Outcome:** Folders can expire old mail, and a compaction job reclaims disk
space by expunging, dropping unused blobs and tidying the database.

- [ ] **18.5.1 Model retention.** `crates/mrv-mailbox/src/retention/settings.rs`: `RetentionSettings { mode: All | ByAge { days } | ByCount { keep }, apply_to_starred, offline_body_days: Option<u32> }` read from `folder_properties` (`inherit` → the account's `retention.default`), from `nsIMsgRetentionSettings`. **Check:** `cargo nextest run -p mrv-mailbox retention::settings`.
- [ ] **18.5.2 Find expired messages.** `retention/expired.rs`: `find_expired(conn, folder, settings, now) -> Vec<MessageId>` (`FindMessagesOlderThan`, `FindExcessMessages`); starred mail is kept unless `apply_to_starred`; folders with Drafts, Templates or Queue flags are never touched. `find_offline_expired` returns messages whose local body is older than `offline_body_days` (`pendingRemoval`). **Check:** port `test_retention.js` to `crates/mrv-mailbox/tests/test_retention.rs`.
- [ ] **18.5.3 Apply retention daily.** `crates/mrv-sync/src/retention/job.rs`: `retention.apply { account }` deletes expired messages through `ActionService` (this deletes on the server, as Thunderbird does), clears `blob_hash` and sets `body_state = 1` for offline-expired ones, saves `retention.last_applied_at`, and re-queues itself for the next day. **Check:** `cargo nextest run -p mrv-sync retention::job` with a fake clock.
- [ ] **18.5.4 Add the retention UI.** `features/folder-tree/dialogs/retention-section.tsx` inside folder properties, as `RetentionSettingsUI.mjs`: use account defaults, keep all, keep N days, keep the newest N, keep starred, keep local copies for N days; a warning that deleted mail is removed from the server. **Design refs:** `dialog`, `settings-row`. **Check:** `retention-section.test.tsx`.
- [ ] **18.5.5 Write decision 0049 and blob garbage collection.** `plan/decisions/0049-blob-gc-and-compaction.md`: GC instead of mbox rewriting; a 24-hour grace period for blob files newer than that, because ingest writes the blob before its row commits (the same race git's `gc.pruneExpire` guards); VACUUM only on request. `crates/mrv-store/src/blobs/gc.rs`: `collect_garbage(store, grace) -> GcReport { scanned, deleted, bytes_freed }` builds the referenced set from `messages.blob_hash` and `outbox.blob_hash`, walks `blobs/`, and deletes unreferenced files older than the grace period. Add the 1801 migration. **Check:** `cargo nextest run -p mrv-store blobs::gc` (a fresh unreferenced blob survives; an old one goes; a referenced one stays).
- [ ] **18.5.6 Build the compaction job.** `crates/mrv-sync/src/compaction/job.rs`: `compact { account: Option<AccountId>, vacuum: bool }` runs stages in `ExpungeAndCompact`'s order with `JobProgress` per stage: (1) retention (18.5.3); (2) queue `ExpungeOp` for folders holding `IMAPDeleted` messages, skipping folders with pending ops and retrying up to 3 times 30 s apart (`CanCompactNow`, `kMaxAttempts`); (3) blob GC; (4) delete `attachments-cache/` files older than 7 days; (5) `INSERT INTO message_fts(message_fts) VALUES('optimize')`; (6) `PRAGMA wal_checkpoint(TRUNCATE)`; (7) `VACUUM` only when `vacuum` is set and free disk space is at least the database size (`SpaceRequiredToCompact`). The result carries bytes recovered (`GUIShowDoneMsg`). **Design refs:** `loading-state`. **Check:** `crates/mrv-sync/tests/compaction.rs` on the fake server.
- [ ] **18.5.7 Run it from the UI and on a threshold.** Folder menu **Compact**, account menu **Compact all**, and Settings → General → Storage showing reclaimable space with **Compact database** (sets `vacuum`). A weekly check estimates reclaimable bytes (unreferenced blobs plus `freelist_count × page_size`); above `compaction.threshold_mb` it asks with a toast ("Compact now? · Always · Not now") when `compaction.prompt` is on, else runs it (`mail.purge_threshold_mb`, `mail.prompt_purge_threshold`). **Design refs:** `toast`, `settings-row`, `context-menu`. **Check:** `apps/desktop/e2e/compaction.spec.ts`.
- [ ] **18.5.8 Commit.** `feat(storage): retention and compaction`.

## Learning site pages

Site: `learn/phase-18/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-folder-ops-as-pending-ops.md`: `FolderActionService::perform`, payloads and ordering with message ops; anchor `perform_folder_action`.
2. `04-walkthrough/02-create-rename-delete-on-imap.md`: modified UTF-7, response codes and `DeleteSelf`'s Trash rules.
3. `04-walkthrough/03-matching-server-renames.md`: UIDVALIDITY pairing in reconcile.
4. `04-walkthrough/04-folder-drag-and-drop.md`: `canDropFolder` beside `_onDragOver`; anchor `can_drop_folder`.
5. `04-walkthrough/05-tags-and-shortcuts.md`: keys, palette colors, `tags.toggleN` and deleting keywords on the server.
6. `04-walkthrough/06-the-archive-plan.md`: `plan_archive` and `MessageArchiver`'s batch key; anchor `plan_archive`.
7. `04-walkthrough/07-retention.md`: `find_expired` and the folders it never touches.
8. `04-walkthrough/08-blob-garbage-collection.md`: `collect_garbage` and the grace period; anchor `collect_garbage`.
9. `04-walkthrough/09-the-compaction-job.md`: the stage order, retries and the bytes-recovered report.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| IMAP folder commands | `crates/mrv-imap/tests/test_create_rename_escaping.rs` | Port; mUTF-7 and escaping |
| Folder rules | `crates/mrv-sync/tests/folder_rules.rs` | Ports of `test_renameFolder.js`, `test_createSubfolder.js` |
| Folder replay | `crates/mrv-sync/tests/test_imap_rename.rs`, `test_imap_delete_shared_folder.rs`, `test_subscribe_with_subfolder.rs` | Ports; rollback on conflict |
| Rename matching | `crates/mrv-sync/src/folder_sync/reconcile.rs` | UIDVALIDITY pairing keeps messages |
| Drop rules | `apps/desktop/src/features/folder-tree/dnd/drop-rules.logic.test.ts` | `_onDragOver` rules |
| Folder DnD E2E | `apps/desktop/e2e/folder-dnd.spec.ts` | Port of `browser_dragDropFolders.js` |
| Tag service | `crates/mrv-mailbox/tests/test_tag_service.rs` | Port of `test_nsIMsgTagService.js` |
| Tag delete | `crates/mrv-sync/tests/delete_tag.rs` | Keyword removed on the server |
| Tag keys | `apps/desktop/e2e/tags.spec.ts` | 1–9 toggle, 0 clears |
| Archive plan | `crates/mrv-sync/src/actions/archive/plan.rs` | Every granularity and structure case |
| Archive | `crates/mrv-sync/tests/test_archive.rs`, `apps/desktop/e2e/archive.spec.ts` | Ports of `test_archive.js`, `browser_archive.js` |
| Retention | `crates/mrv-mailbox/tests/test_retention.rs` | Port of `test_retention.js` |
| Blob GC | `crates/mrv-store/src/blobs/gc.rs` | Grace period, references from outbox |
| Compaction | `crates/mrv-sync/tests/compaction.rs` | Stage order, retries, bytes recovered |

Command: `just test` (plus `just bench blob_gc`)

**Manual checks**

1. Right-click Inbox → New subfolder "Projects" → it appears; Thunderbird on the same account shows it after a refresh.
2. Drag "Projects" onto its own parent → the drop is refused; drag it onto "Work" → it nests.
3. Press `F2` on it, type "Clients", Enter → renamed here and on the server.
4. Rename a folder in Thunderbird, then refresh in mrvmail → the folder keeps its messages (no re-download).
5. Turn the network off, delete "Clients" → it moves under Trash; reconnect → the server matches.
6. Try to rename Inbox → Rename is disabled in the menu.
7. Settings → Tags → add "Invoices" (green), drag to position 3 → press `3` on a message twice → the pill appears and goes.
8. Delete the "Invoices" tag → confirm shows the count; Thunderbird no longer shows the tag on those messages.
9. Set archive to Monthly with "keep folder structure", archive a message from `Work` dated March 2024 → it lands in `Archives/2024/2024-03/Work`.
10. Set "Newsletters" to keep 30 days, run Compact on it → older messages are gone; the toast reports bytes recovered.
11. Settings → General → Storage → Compact database → progress, then a smaller database file.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Folder create and rename show in the tree within one frame (optimistic, like B11) and reach the fake server within 1 s when online.
- [ ] Blob GC over the 500k corpus finishes in ≤ 60 s and deletes nothing referenced (`crates/mrv-bench/benches/blob_gc.rs`, recorded in `bench/baseline.json`).
- [ ] Archiving 10,000 messages into monthly folders finishes in ≤ 10 s locally, with the server catching up in the background.
- [ ] Every ported Thunderbird test listed above passes.
- [ ] Decisions 0047–0049 are recorded.
- [ ] The learning site `learn/phase-18/` builds with `just learn-phase 18`, all 9 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s; `TODO(phase-18.4.1)` from Phase 11 is gone; each remaining TODO names a future step.
- [ ] Record decisions 0047–0049 and plan changes in `plan/PLAN-CHANGES.md`, including the new `pending_ops` kinds, the 1801 index for 06-data-model, and the tag-key change from Phase 11.8.4.
- [ ] Update `design/references/catalog.md` (folder-tree drag states, tag palette, accepted differences).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-18/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary (folder op, UIDVALIDITY, granularity, retention, blob GC, grace period).
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 18`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
