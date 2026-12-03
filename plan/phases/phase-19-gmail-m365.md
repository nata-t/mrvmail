# Phase 19: Gmail and Microsoft 365 specifics

> Part F: Providers · Previous: [Phase 18](phase-18-folders-tags-archive.md) · Next: [Phase 20](phase-20-pop3.md)

## Goal and visible result

**Goal:** Make Gmail and Microsoft 365 / Outlook.com IMAP accounts behave the way
their web clients do. Gmail messages are stored once, no matter how many labels
they carry; Gmail threads come from `X-GM-THRID`; delete and archive follow
Gmail's rules; Microsoft throttling and session quirks are handled without user
prompts.

**Visible result:**

1. Run `mrv dev serve-imap --profile gmail --seed gmail-labels` and add the
   account it prints (or add a real Gmail account). The sidebar shows a
   **Labels** section. A message labelled `Work` and `Receipts` appears once in
   All Mail, with two label pills in its `inbox-row`.
2. Press `e` on an Inbox message: it leaves Inbox, stays in All Mail, and keeps
   its other pills. Press `#`: it moves to Trash. Open Gmail on the web (real
   account) and see the same state.
3. A Gmail conversation shows as one thread in mrvmail with the same messages as
   in Gmail on the web, even when subjects differ.
4. Run `mrv dev serve-imap --profile exchange --throttle 3`. The `sync-status`
   indicator shows "Server busy, retrying in 2 s" and then finishes the sync
   with no password prompt.

## Pre-phase checklist

- [ ] Phase 18 is marked done in `plan/README.md`.
- [ ] Decision 0009 (IMAP library) is recorded. Check whether it parses `X-GM-MSGID`, `X-GM-THRID` and `X-GM-LABELS` FETCH items; the answer decides step 19.1.2.
- [ ] Read the Phase 8, 9, 11 and 18 files. This file uses their names: `fake_imap/extensions/gmail.rs` (stub from 8.7.1), `Profile::{Gmail, Exchange}` and `Fault::RespondNo` (8.7.2, 8.7.3), `ImapBackend` in `crates/mrv-sync/src/imap_backend/` (8.6.1), `pool_limits.rs` (8.3.2), `PendingOpPayload` and `MessageAction` (11.1.2, 11.2.1), the replayer in `crates/mrv-sync/src/replay/` (11.3.4), and `Backoff` and `classify` in `crates/mrv-sync/src/supervisor/` (10.3). Phase 9 names used: `folder_sync/strategy.rs`, `to_prepared`, `condstore_sync.rs` and `IngestBatch::push`/`commit` (4.4.4a). The tag pill is `LabelPill` from `shared/design-system/mail/label-pill/` (2.5.2). If any name changed, fix this file first.
- [ ] **User action (optional, for manual checks):** a Gmail test account and a Microsoft 365 or Outlook.com test account, both signed in through Phase 7 OAuth, listed in `.env.local` for `just smoke-live`. Agents never type the passwords.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 19` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/imap/src/nsImapProtocol.cpp` | Header FETCH adds `X-GM-MSGID X-GM-THRID X-GM-LABELS` when `m_isGmailServer` (near the `RFC822.SIZE FLAGS` command string). Gmail delete in `nsImapAddMsgFlags`: COPY to `m_trashFolderPath`, read `COPYUID`, turn the descending UID list into ranges (`UidSetFromUids`), `SelectMailbox(trash, noUpdate=true)`, STORE `\Deleted`, `UidExpunge`, reselect the source. Login: skip retries when `fServerUnavailable` is set | **Copy** the FETCH items and the delete sequence; **Copy** the no-retry rule |
| `TB/mailnews/imap/src/nsImapServerResponseParser.cpp` | Parsing `X-GM-MSGID` and `X-GM-THRID` as atoms and `X-GM-LABELS` as a paren group with the outer parens cut; capability `X-GM-EXT-1`; `ALERT` and `UNAVAILABLE` response codes, de-duplicated with `fLastAlert` | **Copy** the parsing rules and alert de-duplication |
| `TB/mailnews/imap/src/nsImapMailFolder.cpp` | Storing the three Gmail values as string properties on new headers; `GetOfflineMsgFolder` mapping label names (`\Inbox`, `\Sent`, `\Draft`, `\Trash`, `\Junk`, `[Imap]/` prefix) to folders and finding the copy by `GetMsgHdrForGMMsgID`; All Mail gets `Archive \| AllMail` flags | **Copy** the label→folder mapping. **Skip** the per-folder copies: we store one row per message |
| `TB/mailnews/imap/src/nsImapIncomingServer.cpp` | `SetIsGMailServer` from `kGmailImapCapability`; forcing the online name `INBOX` when Gmail lists a localized inbox | **Copy** both |
| `TB/mailnews/base/src/OAuth2Providers.sys.mjs` | `MICROSOFT_SCOPES` and the `office365.com`, `outlook.com`, `hotmail.com` host entries | **Copy** the host list for Microsoft detection |
| `TB/mailnews/test/fakeserver/Imapd.sys.mjs` | `IMAP_GMAIL_extension`: `X-GM-EXT-1` and `XLIST` capabilities, `LIST` implying `SPECIAL-USE`, `STORE [+-]X-GM-LABELS` with the untagged FETCH reply, `_FETCH_X_GM_*`; the `configurations` table entries `GMail` and `Exchange` | **Copy** into the fake server |
| `TB/mailnews/test/fakeserver/IMAPServer.sys.mjs` | `GmailServer.open()`: the `[Gmail]` `\NoSelect` parent and All Mail, Trash, Drafts, Sent Mail, Spam with their special-use flags | **Copy** as the `gmail` profile seed |

**Thunderbird tests to port:** `TB/mailnews/imap/test/unit/test_gmailAttributes.js`
(fetch of the three attributes, including the label string
`(\\Inbox \\Sent Important "Muy Importante" foo)`).

Thunderbird has no Microsoft throttling logic for IMAP beyond `UNAVAILABLE`. The
throttle-hint parsing in 19.5 is our own, recorded in decision 0059.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `label-pill` | 19.4.1, 19.4.2 | Default and removable; long names truncate; both themes |
| `inbox-row` | 19.4.2 | Pills after the subject, max 3 then "+N" |
| `folder-tree` | 19.4.3 | Labels section for Gmail accounts, nested labels |
| `sidebar-section` | 19.4.3 | "Labels" header, collapsible |
| `dropdown-menu` | 19.4.4 | Label picker with checkboxes and a filter input |
| `toast` | 19.3.4 | "Archived" and "Moved to Trash" with Undo |
| `sync-status` | 19.5.4 | "Server busy, retrying in N s" state |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 19` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U5** document layout (Page 1, Page 2, Wikis).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/1901_gmail_messages.sql`:

```sql
-- One row per Gmail message; the message itself is stored once in `messages`.
CREATE TABLE gmail_messages (
  message_id INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE,
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  gm_msgid TEXT NOT NULL,          -- X-GM-MSGID, an unsigned 64-bit number kept as text
  gm_thrid TEXT NOT NULL,          -- X-GM-THRID
  labels_raw TEXT NOT NULL,        -- last X-GM-LABELS value, decoded, space-separated
  UNIQUE(account_id, gm_msgid));
CREATE INDEX gmail_messages_thread ON gmail_messages(account_id, gm_thrid);
```

Folder roles use the existing `folder_properties` table, with no new columns:

- `gmail_role` = `'source'` for All Mail, Trash and Spam (synced by UID).
- `gmail_role` = `'label'` for every other selectable Gmail folder.
- `gmail_label` = the label string as it appears in `X-GM-LABELS` (`\Inbox`,
  `Work/Clients`).

Label membership is stored as `message_locations` rows with `remote_uid NULL`
in the label folder. The unique index `message_locations_uid` already ignores
NULL UIDs.

## Sub-phases and steps

### 19.1 Gmail extensions (X-GM-MSGID, THRID, LABELS)

**Outcome:** `mrv-imap` detects Gmail and returns the three Gmail values with
every header fetch, and the fake server can play Gmail.

- [ ] **19.1.1 Detect Gmail.** In `crates/mrv-imap/src/connection/capabilities.rs`
  add `Capabilities::is_gmail()`, true when `X-GM-EXT-1` is advertised
  (`nsImapServerResponseParser.cpp`, `nsImapIncomingServer.cpp`
  `SetIsGMailServer`). Store the result in `settings` scope `account:<id>` key
  `imap.is_gmail` on first connect. **Check:** `cargo nextest run -p mrv-imap capabilities`.
- [ ] **19.1.2 Parse the Gmail FETCH items.** Create
  `crates/mrv-imap/src/gmail/fetch_attrs.rs` with
  `pub struct GmailAttrs { msgid: u64, thrid: u64, labels: Vec<String> }` and
  `fn parse_gmail_attrs(items: &[FetchItem]) -> Option<GmailAttrs>`. If the
  library from decision 0009 has no support, read the raw data items: atoms for
  the two IDs, a paren list of astrings for labels, with quoted names kept whole
  (`"Muy Importante"`). Decode label names with the modified UTF-7 decoder from
  Phase 8. **Check:** unit tests with the exact string from `test_gmailAttributes.js`.
- [ ] **19.1.3 Request the items.** In `crates/mrv-imap/src/messages/fetch_headers.rs`,
  add `X-GM-MSGID X-GM-THRID X-GM-LABELS` to the item list when
  `is_gmail()` (`nsImapProtocol.cpp`). Add the same three to the CONDSTORE
  `CHANGEDSINCE` flag fetch in `folder_sync/condstore_sync.rs` (9.4.2), so label changes made on the web
  arrive with flag changes. Return `Option<GmailAttrs>` in `FetchedHeader`.
  **Check:** `cargo nextest run -p mrv-imap fetch_headers`.
- [ ] **19.1.4 Confirm `INBOX` stays selectable.** Phase 8.5.3 maps a folder
  with the `\Inbox` special use to the online name `INBOX`, even when Gmail
  lists a localized name (`nsImapIncomingServer.cpp`). Run its test with a
  localized name `Posteingang` added. **Check:** `cargo nextest run -p mrv-imap gmail_inbox`.
- [ ] **19.1.5 Finish the GMAIL extension in the fake server.** Replace the
  label stubs in `crates/mrv-testkit/src/fake_imap/extensions/gmail.rs` (8.7.1)
  with `IMAP_GMAIL_extension`'s behavior: LIST implies `SPECIAL-USE`, FETCH of
  `X-GM-MSGID`/`X-GM-THRID`/`X-GM-LABELS`, and `STORE [+-]X-GM-LABELS` that
  answers with an untagged FETCH. Label changes bump the message MODSEQ.
  `ImapMessage` gets `gm_msgid`, `gm_thrid` and `gm_labels` fields.
  **Check:** `cargo nextest run -p mrv-testkit fake_imap::extensions::gmail`.
- [ ] **19.1.6 Label folders in the Gmail profile, a seed and a dev server.**
  Extend `Profile::Gmail` (8.7.2) with the mailboxes from `GmailServer.open()`
  and a label folder model: a message in All Mail with label `Work` is also
  visible in the `Work` mailbox with its own UID, as real Gmail does. Add
  fixture `crates/mrv-testkit/fixtures/gmail-labels/` (12 messages, 4 labels,
  3 multi-message threads with changed subjects). Add
  `crates/mrv-cli/src/commands/dev_serve_imap.rs`: `mrv dev serve-imap` starts
  the fake server on `127.0.0.1`, prints host, port, user and a generated test
  password, and takes `--profile`, `--seed`, `--throttle N` (19.5.4) and
  `--log-transcript`. Dev builds only. **Check:** a test counts messages per
  label; `cargo run -p mrv-cli -- dev serve-imap --profile gmail --seed gmail-labels` starts.
- [ ] **19.1.7 Port `test_gmailAttributes.js`.** Create
  `crates/mrv-imap/tests/test_gmail_attributes.rs` with the original's three
  assertions. Comment the source at the top. **Check:** `cargo nextest run -p mrv-imap test_gmail_attributes`.
- [ ] **19.1.8 Commit.** `feat(imap): fetch gmail message, thread and label attributes`.

### 19.2 Labels model and All Mail dedupe

**Outcome:** A Gmail account syncs All Mail, Trash and Spam by UID, stores each
message once, and represents labels as `message_locations` rows.

- [ ] **19.2.1 Record decision 0050.** Write `plan/decisions/0050-gmail-label-model.md`.
  Options: (1) sync every label folder and merge by `X-GM-MSGID`;
  (2) sync only All Mail, Trash and Spam and derive label rows from
  `X-GM-LABELS`. Choose (2): one FETCH stream, no per-label UID state, and label
  edits go through `STORE X-GM-LABELS` on the All Mail UID. Consequence: label
  folders have no UIDs locally; any operation on them uses the All Mail UID.
  **Check:** the file exists with all template sections.
- [ ] **19.2.2 Add the migration and repository.** Add `1901_gmail_messages.sql`
  (above). Create `crates/mrv-store/src/gmail/gmail_messages_repo.rs` with
  `upsert_gmail_message`, `message_id_by_gm_msgid(account, gm_msgid)` and
  `thread_by_gm_thrid(account, gm_thrid) -> Option<ThreadId>`.
  **Check:** `cargo nextest run -p mrv-store gmail`.
- [ ] **19.2.3 Classify Gmail folders.** Create
  `crates/mrv-sync/src/gmail/folder_roles.rs` with
  `fn classify_gmail_folder(folder: &RemoteFolder) -> GmailRole`: `\All`
  (All Mail), `\Trash` and `\Junk` are `Source`; `\Noselect` is `None`; the rest
  are `Label`. Write `gmail_role` and `gmail_label` to `folder_properties`
  during folder reconciliation. System label strings come from special use
  (`\Inbox`, `\Sent`, `\Draft`, `\Important`, `\Flagged` → `\Starred`), user
  labels from the folder's full name with `/` as separator
  (`nsImapMailFolder.cpp` `GetOfflineMsgFolder`). **Check:** unit test on the
  `gmail` profile folder list.
- [ ] **19.2.4 Sync source folders only.** In the Phase 9 strategy
  (`crates/mrv-sync/src/folder_sync/strategy.rs`), skip header sync for folders whose
  `gmail_role` is `label`. IDLE watches All Mail instead of INBOX for Gmail
  accounts (new mail always lands in All Mail). **Check:** fake-server test
  counts the `SELECT` commands in the transcript: only the three source folders.
- [ ] **19.2.5 Ingest with dedupe.** Create
  `crates/mrv-sync/src/gmail/ingest_gmail.rs` with
  `fn ingest_gmail_header(tx, account, folder, header) -> MessageId`. If
  `gm_msgid` already has a message, update its flags and its location in this
  source folder; otherwise map it with `to_prepared` (9.2.3), insert it with
  `IngestBatch::push` and `IngestBatch::commit` (4.4.4a) and add the `gmail_messages` row. A message moving from All Mail to Trash keeps its
  `messages.id`. **Check:** test syncs the seed, moves one message to Trash on
  the fake server, re-syncs, and asserts one `messages` row with one Trash
  location.
- [ ] **19.2.6 Turn labels into locations.** Create
  `crates/mrv-sync/src/gmail/apply_labels.rs` with
  `fn apply_labels(tx, message_id, labels: &[String])`. It maps each label to
  its label folder through `gmail_label`, inserts missing `message_locations`
  rows with `remote_uid NULL`, deletes rows for removed labels, and sets or
  clears `\Flagged` for `\Starred`. Labels with no folder (hidden in IMAP) stay
  in `labels_raw` only. Recompute `total_count` and `unread_count` for touched
  label folders. **Check:** unit tests for add, remove, unknown label and
  `\Starred`.
- [ ] **19.2.7 Thread by `X-GM-THRID`.** In the Phase 4.5 thread assignment
  (`crates/mrv-mailbox/src/threading/`), add `GmailThreadHint`: for a message
  with a `gm_thrid` that already has a thread, use that thread and skip JWZ.
  When two existing threads share a `gm_thrid`, merge them. **Check:**
  `cargo nextest run -p mrv-mailbox gmail_thread` with the seed's changed-subject threads.
- [ ] **19.2.8 Rebuild existing Gmail accounts.** Accounts synced before this
  phase hold one row per label folder. Add job kind `gmail_rebuild` in
  `crates/mrv-sync/src/gmail/rebuild_job.rs`: save a map of
  `(rfc_message_id, size) → blob_hash`, delete the account's messages, resync,
  and reattach blobs from the map so bodies are not downloaded again. Run it
  once per Gmail account when `settings` key `gmail.model_version` is below 1.
  **Check:** test: sync with the old model, run the job, assert no duplicates and
  that blob hashes survive.
- [ ] **19.2.9 Measure.** Run `mrv-bench` scenario `gmail_first_sync` on the
  fake server with 50k messages and 20 labels. **Check:** within budget B8
  (≤ 30 s); record the number in `bench/baseline.json`.
- [ ] **19.2.10 Commit.** `feat(sync): store gmail messages once and model labels as locations`.

### 19.3 Gmail delete and archive behavior

**Outcome:** Archive, delete, move and label operations replay to Gmail with
Gmail semantics.

- [ ] **19.3.1 Add the label op.** Add the variant
  `PendingOpPayload::SetGmailLabels(SetGmailLabelsOp { message_ids, add: Vec<String>, remove: Vec<String> })`
  in `crates/mrv-sync/src/pending_ops/payload.rs` (kind `set_gmail_labels`), and
  route it in the replayer (11.3.4). Replay in
  `crates/mrv-sync/src/gmail/replay_labels.rs`: select All Mail,
  `UID STORE <uids> +X-GM-LABELS (...)` then `-X-GM-LABELS (...)`, quoting names
  with spaces (fake server `STORE` code). Encode names to modified UTF-7.
  **Check:** fake-server test asserts the labels on the server.
- [ ] **19.3.2 Map user actions to Gmail ops.** In
  `crates/mrv-sync/src/gmail/action_mapping.rs` write
  `fn gmail_ops_for(action: &MessageAction, from_folder) -> Vec<PendingOpPayload>`:
  - Archive → remove `\Inbox`.
  - Move from label A to label B → add B, remove A (from Inbox: remove `\Inbox`).
  - Copy to label → add label.
  - Remove label (pill ×, picker) → remove that label.
  - Delete anywhere except Trash, including inside a label folder → move the
    All Mail UID to Trash (19.3.3), as Gmail on the web does.
  - Delete inside Trash → permanent delete (19.3.3).

  Local apply (11.2) updates `message_locations` at once.
  **Check:** table-driven unit tests, one row per case.
- [ ] **19.3.3 Delete to Trash and expunge.** In
  `crates/mrv-sync/src/gmail/replay_delete.rs`:
  - Move: `UID MOVE` to the Trash folder. Without MOVE, use COPY, then STORE
    `\Deleted` and `UID EXPUNGE` in the source.
  - Permanent delete: read the destination UIDs from `COPYUID`, turn Gmail's
    descending comma list into ascending ranges, select Trash without a folder
    update, STORE `\Deleted`, run `UID EXPUNGE` on exactly those UIDs, then
    reselect the source (`nsImapProtocol.cpp`).
  - Log a failed `UID EXPUNGE` and keep the op for retry. It must never fall
    back to a plain `EXPUNGE`.

  **Check:** transcript test asserts the command order.
- [ ] **19.3.4 Toasts and undo.** Archive and delete on Gmail accounts show the
  Phase 11.6 undo toast. Undo of archive adds `\Inbox` back; undo of delete
  moves the message back from Trash and restores its labels from `labels_raw`.
  **Check:** `apps/desktop/e2e/gmail-actions.spec.ts` with MockTransport fixtures.
  **Design refs:** `toast`.
- [ ] **19.3.5 Commit.** `feat(sync): gmail archive, delete and label operations`.

### 19.4 Label UI

**Outcome:** Labels appear as pills in rows and the reader, as a sidebar section,
and in a label picker.

- [ ] **19.4.1 Label pill data.** Add `message_labels` to the row query in the
  Phase 4.6 live view: for Gmail accounts, label folders of the message minus
  the folder being viewed and minus `\Inbox`, `\Sent`, `\Draft`, `\Important`
  and `\Starred`. Expose it as `labels: LabelRef[]` (`{ folderId, name, color }`)
  on `MessageRow`. The color comes from `folder_properties` key `label_color`,
  or from the hash palette used by `label-pill` in Phase 2.5. Regenerate
  bindings. **Check:** `cargo nextest run -p mrv-mailbox row_labels` and `just bindings`.
  **Design refs:** `label-pill`.
- [ ] **19.4.2 Render pills in rows and reader.** In
  `apps/desktop/src/features/message-list/row/message-row-labels.tsx`, render
  up to three `LabelPill`s, then a "+N" pill with a tooltip listing the rest. In
  `features/reader/message-header/`, show all labels as removable pills;
  removing one queues `SetGmailLabels`. **Check:** component tests for 0, 3 and 5
  labels and for removal. **Design refs:** `inbox-row`, `label-pill`.
- [ ] **19.4.3 Labels section in the sidebar.** In `features/folder-tree/`, for
  Gmail accounts, show source and system folders under the account and user
  labels under a collapsible "Labels" section, nested by `/`. Counts come from
  the label folders. **Check:** component test with the seed folder list.
  **Design refs:** `folder-tree`, `sidebar-section`.
- [ ] **19.4.4 Label picker.** Create `features/message-list/label-picker/` in
  the standard feature layout. It opens with `l` or from the row context menu,
  and shows a filter input and checkboxes, with a mixed state for
  multi-selection. Applying it queues one `SetGmailLabels` op. Register the
  command in the command palette. **Check:** `label-picker.test.tsx` covers the
  mixed state and keyboard use. **Design refs:** `dropdown-menu`, `label-pill`.
- [ ] **19.4.5 Commit.** `feat(ui): gmail label pills, sidebar section and picker`.

### 19.5 Microsoft quirks and throttling

**Outcome:** Microsoft 365 and Outlook.com IMAP sessions back off when
throttled, refresh expired tokens, and never show a password prompt for a
server-side refusal.

- [ ] **19.5.1 Record decision 0059.** Write
  `plan/decisions/0059-imap-throttle-policy.md`: detection of Microsoft hosts
  (`office365.com`, `outlook.com`, `hotmail.com` from `OAuth2Providers.sys.mjs`);
  a pool limit of 4 connections for those hosts (our choice, below the 5-connection
  default in `nsImapIncomingServer.cpp` `max_cached_connections`); the
  throttle-hint formats; bounds for hinted waits (min 1 s, max 15 min, jitter
  ±10%), which may exceed the 300 s cap of the 10.3.1 `Backoff`; without a
  hint, use `Backoff`. **Check:** file exists.
- [ ] **19.5.2 Classify server refusals.** Create
  `crates/mrv-imap/src/errors/server_refusal.rs` with
  `fn classify_refusal(resp: &StatusResponse) -> Refusal`, where `Refusal` is
  one of:
  - `Throttled { retry_after: Option<Duration> }`: from text such as
    `Request is throttled. Suggested Backoff Time: 92415 milliseconds`.
  - `Unavailable`: the `[UNAVAILABLE]` code.
  - `TokenExpired`: `BYE` text containing `AccessTokenExpired`.
  - `Alert(String)`: the `[ALERT]` code.
  - `Other`.

  Repeated identical alerts are reported once (`fLastAlert` in
  `nsImapServerResponseParser.cpp`). **Check:** unit tests, one per sample line.
- [ ] **19.5.3 Act on refusals.** Extend `classify` in
  `crates/mrv-sync/src/supervisor/retry_class.rs` (10.3.2) with
  `RetryClass::Throttled { retry_after }` and `RetryClass::RefreshToken`, and
  handle each `Refusal` in the reconnect loop:
  - `Throttled`: wait the hint (or the decision 0059 backoff), with one
    account-wide gate so the other pool connections also wait.
  - `Unavailable` during login: no auth-method fallback and no password prompt,
    as in `nsImapProtocol.cpp` with `fServerUnavailable`. Retry later.
  - `TokenExpired`: refresh the OAuth token (Phase 7.3) and reconnect at once.

  **Check:** `cargo nextest run -p mrv-sync throttle` using `tokio::time::pause`.
- [ ] **19.5.4 Throttle fault for the Exchange profile.** `Profile::Exchange`
  exists from 8.7.2 (`RFC2342`, `RFC2195`, no CONDSTORE). Add
  `Fault::ThrottleNext { count, backoff_ms }` to `fake_imap/faults.rs`, which
  answers `NO Request is throttled. Suggested Backoff Time: <n> milliseconds`,
  and wire `mrv dev serve-imap --throttle N` to it. Show the waiting state in the `sync-status`
  popover through `SyncProgress { stage: Throttled { until } }`. **Check:**
  integration test `crates/mrv-sync/tests/microsoft_throttle.rs`.
  **Design refs:** `sync-status`.
- [ ] **19.5.5 Microsoft folder names and pool size.** In
  `crates/mrv-imap/src/connection/pool_limits.rs` (8.3.2), default Microsoft
  hosts to 4 connections, as Gmail defaults to 10. Confirm the Phase 8.5 name fallback maps
  `Deleted Items`, `Junk Email`, `Sent Items` and `Archive` when SPECIAL-USE is
  missing. **Check:** unit tests in `crates/mrv-sync/src/imap_backend/`.
- [ ] **19.5.6 Live smoke tests.** Add `smoke_live_gmail_labels` and
  `smoke_live_m365_sync` to `just smoke-live` (never in CI). **Check:** the user
  runs `just smoke-live` with their test accounts.
- [ ] **19.5.7 Commit.** `feat(imap): handle microsoft throttling and session refusals`.

## Learning site pages

Site: `learn/phase-19/`. Walkthrough topics:

1. `04-walkthrough/01-gmail-imap-extensions.md`: `X-GM-EXT-1`, the three FETCH items, and `parse_gmail_attrs`, compared with `nsImapServerResponseParser.cpp`.
2. `04-walkthrough/02-one-message-many-labels.md`: decision 0050, `ingest_gmail_header`, `apply_labels`, and why label folders have no UIDs.
3. `04-walkthrough/03-gmail-threads.md`: `GmailThreadHint` and thread merging.
4. `04-walkthrough/04-archive-and-delete-on-gmail.md`: `gmail_ops_for` and the COPY / COPYUID / UID EXPUNGE sequence from `nsImapProtocol.cpp`.
5. `04-walkthrough/05-label-pills.md`: the row query, `message-row-labels.tsx` and the label picker.
6. `04-walkthrough/06-microsoft-throttling.md`: `classify_refusal`, the account-wide gate, and token-expiry reconnects.
7. `04-walkthrough/07-faking-gmail.md`: the GMAIL extension and profiles in `mrv-testkit`.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Gmail attrs parsing | `crates/mrv-imap/src/gmail/fetch_attrs.rs` | Atoms, quoted labels, UTF-7 names |
| Ported `test_gmailAttributes.js` | `crates/mrv-imap/tests/test_gmail_attributes.rs` | FETCH of all three attributes |
| Folder roles | `crates/mrv-sync/src/gmail/folder_roles.rs` | Source / label / none |
| Dedupe | `crates/mrv-sync/tests/gmail_dedupe.rs` | One row per `X-GM-MSGID` across All Mail and Trash |
| Labels to locations | `crates/mrv-sync/src/gmail/apply_labels.rs` | Add, remove, hidden label, `\Starred` |
| Gmail threads | `crates/mrv-mailbox/src/threading/` (`gmail_thread`) | Thread by `X-GM-THRID`, merge |
| Action mapping | `crates/mrv-sync/src/gmail/action_mapping.rs` | Archive, move, copy, delete cases |
| Delete transcript | `crates/mrv-sync/tests/gmail_delete.rs` | COPY, COPYUID ranges, UID EXPUNGE order |
| Rebuild job | `crates/mrv-sync/tests/gmail_rebuild.rs` | No duplicates; blobs kept |
| Refusal classes | `crates/mrv-imap/src/errors/server_refusal.rs` | Throttle hint, UNAVAILABLE, token expiry |
| Throttle handling | `crates/mrv-sync/tests/microsoft_throttle.rs` | Backoff, gate, no prompt |
| Label UI | `apps/desktop/src/features/message-list/**/**.test.tsx` | Pills, +N, picker |
| Gmail actions e2e | `apps/desktop/e2e/gmail-actions.spec.ts` | Archive / delete / undo flow |

Command: `just test` (plus `cargo nextest run -p mrv-sync gmail` and `just e2e`)

**Manual checks**

1. `mrv dev serve-imap --profile gmail --seed gmail-labels`, add the account → the sidebar shows a Labels section with 4 labels and counts.
2. Open All Mail → each seed message appears once; the message with two labels shows two pills.
3. Press `e` on an Inbox message → it leaves Inbox, stays in All Mail, and the undo toast appears.
4. Press `#` → the message moves to Trash; the transcript (`--log-transcript`) shows `UID MOVE`.
5. Open a seed thread with changed subjects → one thread with all its messages.
6. Press `l`, tick a new label, apply → the pill appears at once; after sync, the fake server's label list includes it.
7. `mrv dev serve-imap --profile exchange --throttle 3` and add the account → `sync-status` shows the retry countdown, then a finished sync, and no password dialog.
8. With a real Gmail account (`just smoke-live`) → archive in mrvmail, refresh Gmail web, and the message is out of Inbox there too.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] No Gmail message exists twice in `messages` for one account (checked by a SQL assertion in `gmail_dedupe.rs`).
- [ ] First sync of a 50k-message Gmail All Mail on the fake server meets B8 (≤ 30 s); an unchanged incremental sync meets B9 (≤ 200 ms per source folder).
- [ ] Decisions 0050 and 0059 are recorded.
- [ ] The learning site `learn/phase-19/` builds with `just learn-phase 19`, all 7 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (the `SetGmailLabels` op kind, the `gmail_messages` table).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-19/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 19`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
