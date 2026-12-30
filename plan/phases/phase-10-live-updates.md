# Phase 10: Live updates and notifications

> Part C: Accounts and sync · Previous: [Phase 9](phase-09-imap-message-sync.md) · Next: [Phase 11](phase-11-actions-offline.md)

## Goal and visible result

**Goal:** Keep every account current without the user doing anything. Hold an
IMAP IDLE connection on the Inbox, use NOTIFY where the server has it, poll the
other folders on a schedule, and reconnect on its own after network loss or
suspend. Tell the user about new mail with desktop notifications, a tray icon
with an unread badge, and a message list that updates in place.

**Visible result:**

1. Run `just dev` with a real account added (Phase 6/7). Send yourself an email
   from another client. Within 3 seconds the row slides into the Inbox list
   without the list flickering or losing the current selection.
2. A desktop notification appears: "Work: 1 new message", with the sender,
   subject and a short preview. Clicking it opens the message.
3. The tray icon shows the unread count as a badge. Closing the window with
   "Close to tray" on hides it to the tray instead of quitting.
4. Turn the network off (`nmcli networking off`). The sync status shows
   "Offline". Turn it back on: the account reconnects at once and catches up.

## Pre-phase checklist

- [x] Phase 9 is marked done in `plan/README.md`.
- [x] The fake IMAP server in `mrv-testkit` supports the IDLE extension and fault injection (Phase 8.7). NOTIFY is added in step 10.2.5.
- [x] Phase 9 exposes an incremental folder sync entry point that this phase can call (Phase 9.3) and `folder_sync_state` rows exist for synced folders.
- [x] The Docker Dovecot server from 05-testing-strategy runs locally (`just dovecot-up`), for the B10 measurement.
- [x] **User action:** for the manual checks, an account you can send mail to from another client, and a desktop with a notification server and a StatusNotifierItem tray (GNOME needs the AppIndicator extension; KDE works out of the box).
- [x] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 10` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/imap/src/nsImapProtocol.cpp` | `Idle()`, `EndIdle()`, `HandleIdleResponses()` and the `idlePending` logic in the thread main loop (`kIdleWaitSeconds = 2`): wait 2 s with no other command before entering IDLE; untagged data may come before or after `+ idling`; a tagged `NO`/`BAD` means "treat like no IDLE"; untagged data after `DONE` still counts | **Copy** the behavior. **Skip** the URL queue and thread model; we use one tokio task per IDLE connection |
| `TB/mailnews/imap/src/nsImapCore.h` | `kHasIdleCapability`; there is no NOTIFY bit | **Copy** the capability check. NOTIFY comes from RFC 5465 only |
| `TB/mailnews/mailnews.js` | `mail.server.default.use_idle`, `check_time` (10 min), `check_all_folders_for_new`, `mail.imap.use_status_for_biff`, `mail.biff.add_interval_jitter`, `mail.biff.show_alert`, `mail.biff.alert.show_preview/show_subject/show_sender/preview_length` (40), `mail.biff.play_sound` | **Copy** the defaults into our settings keys |
| `TB/mailnews/imap/src/nsImapIncomingServer.cpp` | How `check_all_folders_for_new` decides which folders get checked | **Skip** the option: we probe every synced folder with `STATUS` (`folders_to_probe`) |
| `TB/mailnews/base/src/MailNotificationManager.sys.mjs` | `_notifyNewMail`, `_getFirstRealFolderWithNewMail` (no alerts for non-Inbox special-use or virtual folders), `_getNewMsgKeysNotNotified` and `_folderNewestNotifiedTime` (never notify twice), `_getAlertTitle`, `_getAlertBody` (preview cut at a word boundary), `_showAlert` (actions only for a single message), `_updateUnreadCount` (pending-update guard) | **Copy** the rules. **Skip** the custom alert window and Glean telemetry |
| `TB/mail/base/content/closeToTray.mjs` | `mail.closeToTray`; only the last main window hides instead of closing | **Copy** |
| `TB/mailnews/base/src/MessengerLinuxTrayIntegration.sys.mjs` | `mergeTrayIconBadge`: the badge is drawn into the icon at 60% size, bottom right, because SNI overlay icons are unreliable on KDE and AppIndicator | **Copy** the approach in Rust |
| `TB/rust/sys_tray/src/` | `linux/system_tray.rs` (`SystemTray::update_unread_count`, `should_display_badge`, tooltip), `actions.rs` (the tray menu has only Quit) | **Simplify**: Tauri's tray API replaces `ksni`; we add Show and Check mail now |
| `TB/mailnews/base/public/nsMsgMessageFlags.idl` | `New = 0x00010000` and why it is runtime-only | **Copy** the meaning: "arrived since the folder was last viewed" |

**Thunderbird tests to port:**

- `TB/mailnews/imap/test/unit/test_imapUnsolicitedXDuringIdle.js` → `crates/mrv-imap/tests/test_imap_unsolicited_x_during_idle.rs` (an unknown `* XFOO bar` during IDLE is ignored and the `* 1 EXISTS` after it still triggers a fetch).
- `TB/mailnews/imap/test/unit/test_imapBiff.js` → `crates/mrv-sync/tests/test_imap_biff.rs` (a periodic check finds new mail in a non-selected folder).

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `sync-status` | 10.3.6 | States: live, polling, offline, reconnecting with countdown, needs sign-in |
| `tooltip` | 10.3.6 | Per-account detail on hover |
| `notifications-desktop` | 10.4.4, 10.4.7 | Text and layout only; the OS draws the bubble |
| `settings-modal`, `settings-row` | 10.4.7, 10.5.5 | Notifications and system tray section |
| `inbox-list`, `inbox-row` | 10.6.2, 10.6.4 | New row slide-in, unread state, no flash |
| `sidebar-item` | 10.6.4 | Count changes without layout shift |

The tray menu is drawn by the desktop environment, so it has no surface.

**Library entries** (from `design/references/usage-map.md`; `design.py refs 10` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

None. This phase uses tables that already exist:

- `folder_properties` rows `notify.newest_notified_at` (Unix seconds) and
  `sync.check_new` (`1` when the user asked to check that folder for new mail).
- The `New` bit (`0x00010000`) in `messages.flags`, as in
  `nsMsgMessageFlags.idl`.
- `settings` keys listed in steps 10.2.1, 10.4.7 and 10.5.4.

## Sub-phases and steps

### 10.1 IDLE loop

**Outcome:** Each IMAP account keeps one connection in IDLE on its Inbox, and new
mail is ingested through the Phase 9 incremental sync within a second of the
server's `EXISTS`.

- [x] **10.1.1 Add push support to `MailBackend`.** In
  `crates/mrv-sync/src/backend/push.rs` define
  `pub enum PushOutcome { Changed, Timeout, Unsupported }` and add
  `async fn wait_for_changes(&self, path: &str, max_wait: Duration) -> Result<PushOutcome, BackendError>`
  (folders are named by remote path, like the other `MailBackend` methods)
  to the `MailBackend` trait with a default body returning `Unsupported`, so
  POP3 and later backends compile unchanged. **Check:** `cargo nextest run -p mrv-sync push`
  (a test backend returns `Unsupported`).
- [x] **10.1.2 Start IDLE.** Create `crates/mrv-imap/src/idle/idle_session.rs`
  with `IdleSession::start(conn: &mut ImapConnection) -> Result<IdleSession, ImapError>`.
  It sends `IDLE` (RFC 2177 §3), waits for the `+` continuation, and keeps any
  untagged data that arrives before it, as `nsImapProtocol::Idle` does. A tagged
  `NO` or `BAD` returns `ImapError::IdleRejected`. **Check:**
  `cargo nextest run -p mrv-imap idle_start` against the fake server, including a
  profile that rejects IDLE.
- [x] **10.1.3 Read IDLE events.** In `crates/mrv-imap/src/idle/idle_event.rs` add
  `pub enum IdleEvent { Exists(u32), Expunge(u32), Vanished(UidSet), Fetch(u32), Bye, Ignored }`
  and `IdleSession::next_event(&mut self, timeout: Duration) -> Result<Option<IdleEvent>, ImapError>`.
  Unknown untagged responses map to `Ignored`. Port
  `test_imapUnsolicitedXDuringIdle.js` (scenario above). **Check:**
  `cargo nextest run -p mrv-imap test_imap_unsolicited_x_during_idle`.
- [x] **10.1.4 End IDLE.** Add `IdleSession::done(self, mode: DoneMode) -> Result<Vec<IdleEvent>, ImapError>`
  in `crates/mrv-imap/src/idle/idle_done.rs`. It sends `DONE` and waits for the
  tagged `OK` (30 s for `DoneMode::Normal`, 5 s for `DoneMode::Shutdown`, as in
  `EndIdle(waitForResponse)`). Untagged responses read after `DONE` are returned,
  because RFC 2177 allows them and Thunderbird acts on them. **Check:**
  `cargo nextest run -p mrv-imap idle_done` (an `EXISTS` sent after `DONE` is
  returned).
- [x] **10.1.5 Write the IDLE loop.** Create `crates/mrv-sync/src/push/idle_loop.rs`
  with `pub async fn run_idle_loop(ctx: IdleLoopCtx, shutdown: CancellationToken) -> IdleLoopEnd`
  (`Unsupported`, `Shutdown` or `Failed(SyncError)`, so the supervisor knows
  whether to poll or reconnect). The loop's syncs go through a `FolderSyncer`,
  which the supervisor implements, so a folder is never synced twice at once;
  one IDLE round (enter, wait, 250 ms batch, `DONE`) is
  `ImapBackend::wait_for_changes` on a pooled connection kept for IDLE
  (`imap_backend/push.rs`; `Unsupported` with fewer than 2 connections).
  The cycle is: select Inbox, run the Phase 9 incremental sync, wait 2 s with no
  other work (`kIdleWaitSeconds`), enter IDLE. On an event, wait 250 ms for more
  events to batch, send `DONE`, sync, re-enter. Re-issue IDLE every 29 minutes
  even without events (RFC 2177 §3: servers may drop clients idle for 30
  minutes). Keep each function under 20 lines by splitting into
  `idle_cycle.rs` and `idle_timing.rs`. **Check:** a `tokio::time::pause` test
  asserts `DONE` and a new `IDLE` at exactly 29 minutes.
- [x] **10.1.6 Run the loop from `AccountSupervisor`.** In
  `crates/mrv-sync/src/supervisor/push_task.rs` spawn the loop on a dedicated
  connection from the Phase 8.3 pool (marked `PooledConn::hold_for_push`, so
  Inbox work never waits for the idling lease; its syncs come back as
  `SyncCommand::SyncFolder`; `ConnectionState` lives in `mrv-types`, and
  `Reconnecting { retry_at }` is Unix seconds) when the account setting `imap.use_idle`
  (Phase 6.7.1, default `true`, from `mail.server.default.use_idle`) is on and the server
  lists `IDLE`. Otherwise fall back to polling (10.2). Emit
  `CoreEvent::AccountConnection { account, state }` with
  `ConnectionState::{Connecting, Idle, Polling, Offline, Reconnecting { retry_at }, NeedsAuth}`.
  **Check:** `crates/mrv-sync/tests/idle_new_mail.rs`: the fake server appends a
  message to INBOX and `CoreEvent::MessagesIngested` for it arrives within 3 s.
- [x] **10.1.7 Commit.** `feat(sync): keep inbox current with imap idle`.

### 10.2 Polling the other folders

**Outcome:** The Phase 9.9 sync loop stops re-syncing every folder on each tick.
Folders other than the IDLE folder are probed with cheap `STATUS` commands on a
jittered interval, only changed folders are synced, NOTIFY replaces most probing
where supported, and F5 checks now.

- [x] **10.2.1 Load the poll settings.** In `crates/mrv-sync/src/push/poll_settings.rs`
  define `PollSettings { check_interval: Duration, add_jitter: bool, use_status: bool, visible_folder_interval: Duration }`
  and `PollSettings::load(store, account)`. Keys in scope `account:<id>`:
  `server.check_every_minutes` (Phase 6.7.1, 10, from `mail.server.default.check_time`),
  `sync.poll_jitter` (true, from `mail.biff.add_interval_jitter`),
  `sync.use_status` (true, from `mail.imap.use_status_for_biff`) and
  `sync.visible_folder_interval_s` (120). **Check:**
  `cargo nextest run -p mrv-sync poll_settings` (defaults and overrides).
- [x] **10.2.2 Choose the folders to probe.** `crates/mrv-sync/src/push/poll_targets.rs`:
  `fn folders_to_probe(folders: &[SyncFolder], input: PollTargetInput) -> Vec<FolderId>`
  (`PollTargetInput { tick: PollTick::{All, Visible}, idle_folder, visible_folder }`):
  every folder Phase 9 keeps in sync, minus the folder held in IDLE, in the
  Phase 9.9 order (Inbox first). The folder open in the UI is also probed every
  `visible_folder_interval`. Thunderbird's `check_all_folders_for_new` (default
  off) is not copied: a `STATUS` per folder is cheap, and Phase 9 already keeps
  every folder synced. **Check:** table tests in `poll_targets_tests.rs`.
- [x] **10.2.3 Probe with STATUS.** Add
  `crates/mrv-imap/src/folders/status.rs` with
  `status(conn, mailbox, items: StatusItems) -> Result<MailboxStatus, ImapError>`
  (`MESSAGES UIDNEXT UNSEEN`, plus `HIGHESTMODSEQ` with CONDSTORE, RFC 7162 §3.1.2).
  In `crates/mrv-sync/src/push/status_probe.rs` add
  `fn status_changed(state: Option<&FolderSyncState>, local: &LocalFolder, status: &FolderStatus) -> bool`
  (also compares MESSAGES and UNSEEN with the stored counts, so an expunge or
  a message read elsewhere is seen without CONDSTORE; UIDVALIDITY is asked
  too), and `poll_account` in `push/poll_pass.rs`, which lists the folders
  with `reconcile_tree` (the counts half of `refresh_folders` comes from the
  probe instead).
  Only changed folders get the Phase 9 incremental sync; with `sync.use_status`
  off, every folder is synced as in Phase 9. **Check:** port `test_imapBiff.js`
  as `crates/mrv-sync/tests/test_imap_biff.rs`.
- [x] **10.2.4 Change the sync loop's tick.** In
  `crates/mrv-sync/src/supervisor/` (Phase 9.9.1), replace the every-folder
  pass with probe-then-sync (`poll_account`), scheduled by `poll_clock.rs`:
  the account's interval with Thunderbird's jitter (`SetNextBiffTime`: up to
  ±5% of the interval, at least 1 s and at most 30 s, so ±30 s at 10 min) so
  many accounts don't poll together, and the open folder every
  `sync.visible_folder_interval_s`. Add the triggers
  `SyncCommand::{VisibleFolderChanged(Option<FolderId>), Resumed}` next to the
  existing `SyncNow` (`open_view` on one folder reports it; each supervisor
  keeps it only if the folder is its own). Add `SyncService::sync_now_all()`,
  the Tauri command `sync_now_all` in `src-tauri/src/features/sync/commands.rs`,
  and bind F5 (TB `key_getNewMessages`) to `mail.getNewMessages` in
  `shared/keyboard/default-keymap.ts` (Phase 3.6.2). **Check:** a paused-time
  test shows the next poll at 10 min ± 30 s and the open folder every 2 min
  (`poll_clock.rs`); `sync_now_polls_at_once_and_skips_unchanged_folders`
  shows an immediate pass on `SyncNow` that syncs no unchanged folder; the
  ported biff tests show a sync only for the changed folder.
- [x] **10.2.5 Use NOTIFY when the server has it.** Add
  `crates/mrv-imap/src/notify/notify_set.rs` with
  `notify_set(conn, spec: &NotifySpec) -> Result<(), ImapError>` sending
  `NOTIFY SET (selected (MessageNew (UID FLAGS) MessageExpunge FlagChange)) (personal (MessageNew MessageExpunge))`
  (RFC 5465 §5). In `crates/mrv-sync/src/push/notify_hints.rs` map untagged
  `STATUS` responses for other mailboxes to sync requests for those folders, and
  stretch the poll interval to 30 minutes as a safety net. On `BAD`, `NO`, or the
  `NOTIFICATIONOVERFLOW` response code (§5.8), turn NOTIFY off for the session and
  poll. Add the extension to the fake server in
  `crates/mrv-testkit/src/fake_imap/extensions/notify.rs` (`Notify { refuse }`).
  NOTIFY is set on the IDLE connection (`imap_backend/push_notify.rs`); IDLE
  gains `IdleEvent::{Status(mailbox), Overflow}`, `PushOutcome::Changed`
  becomes `Changed { watched, elsewhere }`, `FolderSyncer::sync_paths` and
  `SyncCommand::SyncPaths` sync the folders named, and
  `MailBackend::push_covers_other_folders` lets the supervisor stretch the
  poll. **Check:**
  `crates/mrv-sync/tests/notify_other_folder.rs`: a message added to `Work`
  syncs without a poll.
- [x] **10.2.6 Commit.** `feat(sync): poll other folders and use notify`.

### 10.3 Reconnect and backoff

**Outcome:** Lost connections come back by themselves with exponential backoff and
jitter, and the app reacts at once to network and suspend changes.

- [x] **10.3.1 Write the backoff.** `crates/mrv-sync/src/supervisor/backoff.rs`:
  `Backoff { base: 1 s, factor: 2, cap: 300 s }` with
  `next_delay(&mut self, rng: &mut impl RngExt) -> Duration` (rand 0.10 keeps
  `random_range` on `RngExt`) using full jitter
  (a uniform delay between 0 and `min(cap, base × 2^attempt)`) and `reset()`.
  **Check:** seeded-rng tests: delays stay within bounds and grow until the cap.
- [x] **10.3.2 Classify errors.** `crates/mrv-sync/src/supervisor/retry_class.rs`:
  `fn classify(err: &BackendError) -> RetryClass` with `Transient` (I/O, timeout,
  `BYE`, server `UNAVAILABLE`), `NeedsAuth` (login rejected; emit
  `CoreEvent::AccountNeedsAuth` and stop retrying until Phase 6/7 re-auth), and
  `Fatal` (certificate rejected; show an error and stop, `ConnectionState::Failed`).
  A login refused with `[UNAVAILABLE]` (RFC 5530) becomes
  `ImapError::Unavailable`, transient, as Thunderbird's `fServerUnavailable`
  skips the password prompt; `SyncEvents::needs_sign_in` carries
  `AccountNeedsAuth`. **Check:** table tests.
- [x] **10.3.3 Watch network status.** Write decision
  `plan/decisions/0030-network-status-source.md`. Create
  `crates/mrv-net/src/connectivity/` with trait `ConnectivityMonitor`
  (`fn subscribe(&self) -> watch::Receiver<Connectivity>`), `nm_monitor.rs`
  (NetworkManager over D-Bus with `zbus`: read `State`, follow `StateChanged`;
  `NM_STATE_CONNECTED_LOCAL` (50) and above count as online so LAN servers still
  work) and `always_online.rs` (fallback when D-Bus is missing). The core
  forwards changes as `CoreEvent::ConnectivityChanged { online }`. **Check:**
  unit test with a scripted monitor (`mrv_net::testing::ScriptedConnectivity`,
  `mrv-core` `forward_connectivity`); the `nmcli networking off` half is
  manual check 7. `zbus` runs with the `async-io` features the keyring store
  already builds, and `SyncService::watch_connectivity` keeps the monitor.
- [x] **10.3.4 Reconnect after suspend.** `crates/mrv-net/src/connectivity/sleep_watch.rs`
  subscribes to logind `PrepareForSleep`. On wake it sends `SyncCommand::Resumed` and forces a reconnect, because IDLE sockets die silently during sleep. Also set
  TCP keepalive (60 s idle) on IMAP sockets with `socket2` in
  `crates/mrv-net/src/tcp/keepalive.rs` (probes every 10 s after that).
  `SyncService::watch_sleep` forwards wakes; the supervisor's `Resume` work
  restarts the IDLE loop and calls `MailBackend::reconnect` (`ImapPool::close_free`
  plus the held IDLE connection) before polling. **Check:** unit test with a fake
  sleep signal source (`ScriptedSleep`, `forward_wakes`) and
  `resumed_reconnects_and_polls`.
- [x] **10.3.5 Drive the connection state machine.**
  `crates/mrv-sync/src/supervisor/connection_state.rs`:
  `fn next_state(state: ConnectionState, input: SupervisorInput) -> (ConnectionState, Vec<SupervisorEffect>)`,
  pure and table-tested. Offline means no attempts at all; going online resets
  the backoff and connects immediately; a `DONE` with no answer in 30 s counts as
  a dead connection (`SupervisorInput::IdleLost`). The supervisor carries the
  effects out in `supervisor/transitions.rs` and follows
  `SupervisorDeps::connectivity`, which the app sets before it starts the
  supervisors. **Check:** `crates/mrv-sync/tests/reconnect_backoff.rs` uses
  fault injection (drop after N bytes) and a short real-time backoff to show
  the retry and a full resync after reconnect, and a scripted network to show
  no attempts while offline and an immediate sync when it is back; the delay
  bounds are the seeded `backoff.rs` tests.
- [x] **10.3.6 Show connection state in the UI.** Extend `features/sync-status/`
  (Phase 9.9) with `connection-state/connection-state.tsx` and
  `connection-state.logic.ts` (`describeConnection(state, now) -> { label, tone, action? }`):
  "Live", "Checking every 10 min", "Offline", "Reconnecting in 32 s" with a
  "Retry now" action that calls `sync_now_all`, "Needs sign-in" with "Sign in
  again" (opens the account's settings), and "Can't connect" for
  `ConnectionState::Failed`; shown as a line in each account block of the
  status popover, fed by `AccountConnection`.
  **Design refs:** `sync-status`, `tooltip`. **Check:** `connection-state.test.tsx`
  and `connection-state.logic.test.ts`.
- [x] **10.3.7 Commit.** `feat(sync): reconnect with backoff and follow network state`.

### 10.4 Desktop notifications

**Outcome:** New mail in notifying folders shows one grouped desktop notification
per folder batch, never twice for the same message, and never for junk or mail
that filters moved away.

- [x] **10.4.1 Pick the notification API.** Spike in
  `apps/desktop/src-tauri/examples/notify_spike.rs`: show a notification with
  `tauri-plugin-notification`, then with `notify-rust` directly, on GNOME and KDE.
  Check click handling and action buttons on Linux. Record the result in
  `plan/decisions/0031-notifications-and-tray.md`. Result: the freedesktop
  interface called directly with the app's `zbus` 5 (both crates bring
  `zbus` 6; `notify-rust`'s blocking call hung); only GNOME was available, and
  the click itself is confirmed in manual check 2. **Check:** the decision names
  the API that delivers click callbacks on both desktops.
- [x] **10.4.2 Mark new arrivals.** In `crates/mrv-sync/src/folder_sync/mark_new.rs`
  set `MessageFlags::NEW` on messages ingested by IDLE, NOTIFY or polling, but not
  on the first sync of a folder or on imports. Add `MailboxService::clear_new(folder)`,
  called when the user opens a folder (Thunderbird clears `New` the same way;
  `open_view` on one folder calls it). Batches carry an `Arrival::{Backfill,
  New}`; the first sync and a UIDVALIDITY refill are `Backfill`.
  **Check:** `cargo nextest run -p mrv-sync mark_new` (`tests/mark_new.rs`).
- [x] **10.4.3 Decide what notifies.** `crates/mrv-core/src/notify/new_mail_rules.rs`:
  `fn notifiable_messages(input: &NotifyInput) -> Vec<NotifyBatch>`. A message
  qualifies only if all of these hold:
  - its folder is the Inbox, or is not special-use and not virtual
    (`_getFirstRealFolderWithNewMail`);
  - the account setting `biff.notify` is on (default true);
  - it has `New`, is unread, and is not junk (in a Junk folder, or
    `message_properties.junkscore` ≥ 50, set by Phase 17 or server headers);
  - it is newer than the folder's `notify.newest_notified_at`
    (`_getNewMsgKeysNotNotified`).

  The folder sync calls the rules last, after new messages are committed. Phase
  16.4.1 inserts its `PostIngestStage` (filters, then junk) before this call, so
  mail that a filter moved to a non-notifying folder is already gone from the
  Inbox and is skipped. After notifying, store the newest date
  (`_saveNotificationTime`; Unix seconds of the `Date` header, as
  `dateInSeconds`). Gmail's All Mail counts as an archive, and a message in two
  folders is announced once. Loading the input from the store and saving the
  date run in the core pipeline of 10.4.5. **Check:** table tests in
  `new_mail_rules_tests.rs` covering Sent, Junk, a virtual folder, a
  filtered-away message and a repeat.
- [x] **10.4.4 Build the notification text.** `crates/mrv-core/src/notify/notice_text.rs`:
  `fn build_notice(source: &NoticeSource, opts: &NoticeOptions) -> NewMailNotice`
  (`NoticeSource`: the account name, the count and the newest message's sender,
  subject and preview, which a `NotifyBatch` of IDs doesn't carry; bursts are
  `notice_burst.rs`).
  Title: "{account}: 1 new message" or "{account}: N new messages"
  (`_getAlertTitle`). Body: sender, subject and a preview cut at the first word
  boundary past 40 characters with "…" (`_getAlertBody`, using
  `unicode-segmentation`). Bursts within 2 s per account join into one notice.
  Single-message notices carry the message ID for actions. **Check:** unit tests,
  including a CJK preview and a preview shorter than the limit.
  **Design refs:** `notifications-desktop`.
- [ ] **10.4.5 Show notifications from Tauri.** The core emits
  `CoreEvent::NewMail(NewMailNotice)`. `src-tauri/src/features/notifications/show.rs`
  shows it with the API from 10.4.1; a click focuses the main window and opens the
  message in a reader window through the Phase 5.8 `open_reader_window` path
  (a tab needs the message's list row, which the click doesn't have). The core
  side is `Core::start_notifier` (`notify/notifier.rs`, `new_mail_load.rs`):
  each `MessagesIngested` goes through the rules, the dates are saved, bursts
  join, and `CoreEvent::NewMail { notice }` is emitted. Leave
  `TODO(phase-11.8.6): mark-as-read and delete notification actions`, because
  those need the Phase 11 action service. **Check:** manual check 2 below.
- [ ] **10.4.6 Play the sound.** When `notifications.play_sound` is on (default
  `true`, from `mail.biff.play_sound` on Linux), add the freedesktop hint
  `sound-name=message-new-email`. The notification server applies Do Not Disturb.
  **Check:** by hand, a sound plays once per grouped notice.
- [x] **10.4.7 Add the Notifications settings section.** Create
  `features/settings/notifications/` in the standard feature layout, mounted in the
  Phase 3.7 settings shell. Rows: show notifications, show sender, show subject,
  show preview, play sound (scope `app`, keys `notifications.show_alert`,
  `show_sender`, `show_subject`, `show_preview`, `preview_length`, `play_sound`,
  the names Phase 28.1 formalizes), and a per-account "Notify for this account"
  switch (`biff.notify` in `account:<id>`).
  **Design refs:** `settings-modal`, `settings-row`, `notifications-desktop`.
  **Check:** `notifications-settings.test.tsx` toggles a row and sees
  `settings.set` called through `MockTransport`.
- [x] **10.4.8 Commit.** `feat(notify): desktop notifications for new mail`.

### 10.5 Tray icon and unread badge

**Outcome:** A tray icon with the unread count, a small menu, and close-to-tray.

- [x] **10.5.1 Create the tray.** Turn on Tauri's `tray-icon` cargo feature
  with the `linux-ksni` backend (StatusNotifierItem over D-Bus, as
  Thunderbird's `sys_tray` does with ksni; the default libappindicator backend
  reports no clicks and has no tooltip; decision 0031).
  `src-tauri/src/features/tray/tray.rs`: `build_tray(app: &AppHandle) -> tauri::Result<TrayIcon>`
  with menu items Show mrvmail, Check mail now (calls `sync_now_all`) and
  Quit. A left click toggles the main window. The icon shows only while a
  StatusNotifierItem host (`org.kde.StatusNotifierWatcher`) is on the bus.
  **Check:** on GNOME 50 with the AppIndicator extension, checked over D-Bus
  (2026-12-30): the item registers with the watcher, the menu lists the three
  items, `Activate` hides and then shows the window, and the menu's Quit exits.
  No KDE session was available.
- [x] **10.5.2 Count unread mail.** Add `MailboxService::unread_total()` (sum of
  `unread_count` over the folders `confirmShouldCount` counts: the Inbox, or a
  plain mail folder that isn't special-use or virtual; by default only
  Inboxes, `notifications.count_inbox_only` from
  `mail.notification.count.inbox_only`) and
  `CoreEvent::UnreadTotalChanged { count }`, debounced to 500 ms. Use the
  "pending update" guard from `_updateUnreadCount` so rapid changes end with the
  latest value. `Core::follow_unread_total` feeds it from the event bus.
  **Check:** `cargo nextest run -p mrv-mailbox unread_total`.
- [x] **10.5.3 Draw the badge.** `src-tauri/src/features/tray/badge.rs`:
  `fn render_badge(base: &RgbaImage, count: u32) -> RgbaImage` (`RgbaImage`
  is the module's own RGBA8 struct; no `image` crate) draws a filled
  circle 60% of the icon size at the bottom right (`mergeTrayIconBadge`) and the
  count from a 5×7 bitmap digit font in `tray/digits.rs`, capped at "99+". Set the
  tooltip to "N unread messages" and also call `set_badge_count` on the window
  for docks that support it. **Check:** `badge.rs` tests compare a blake3 hash of
  the rendered pixels for 0, 7, 42 and 150.
- [x] **10.5.4 Close to tray.** `src-tauri/src/features/tray/close_to_tray.rs`:
  the Tauri command `close_to_tray`. The webview listens for the close request
  (it saves the tabs), so Tauri hands every close to it; after saving, it asks
  `close_to_tray`, which hides the window and answers `true` when
  `general.close_to_tray` is on (default `false`, from `mail.closeToTray`),
  this is the main window (the last one: there is only one) and the tray icon
  is showing, and the page then skips `destroy()`. `notifications.show_tray_icon`
  (default `true`) controls the icon. **Check:**
  `apps/desktop/e2e-desktop/close-to-tray.spec.ts` (the real app: the close
  request hides the window and the page lives on), and `Activate` on the tray
  item shows it again (10.5.1).
- [ ] **10.5.4a Start at login, in the tray.** `src-tauri/src/features/tray/autostart.rs`:
  when `general.start_at_login` is on (default `true`, the user's choice
  2026-12-30), write `~/.config/autostart/app.mrvmail.desktop` (XDG Autostart)
  that runs mrvmail with `--hidden`; turning it off removes the file. With
  `--hidden` the main window isn't shown, only the tray icon, and sync and
  notifications run as usual; clicking the tray icon shows the window.
  **Check:** unit test that the file is written and removed in a temp
  `XDG_CONFIG_HOME`; by hand, log out and in: mrvmail is in the tray, no window.
  Done so far (2026-12-30): the unit test passes, and `mrvmail-desktop --hidden`
  maps no window, registers the tray item, and a tray click shows the window.
  Release builds only write the entry (a debug binary would look for Vite).
- [x] **10.5.5 Add the System tray settings rows** to
  `features/settings/notifications/tray-rows/`: show tray icon, close to tray,
  start at login (in the tray). Close to tray is disabled while the icon is
  hidden.
  **Design refs:** `settings-row`. **Check:** `tray-rows.test.tsx`.
- [x] **10.5.6 Commit.** `feat(desktop): tray icon with unread badge and close to tray`.

### 10.6 Live list updates in the UI

**Outcome:** The message list and sidebar update in place: no skeleton flash, no
scroll jump, and the selection stays on the same message.

- [x] **10.6.1 Tell the UI where a row is now.** Phase 4.6.6 already rebuilds open
  views and emits `MessagesChanged { view_ids }`. Add
  `MailboxService::view_position(handle, message_id) -> Option<u32>` in
  `crates/mrv-mailbox/src/live_view/position.rs` (a lookup in the view's key
  list, kept as a `HashMap` beside it, built on the first lookup after the
  keys change) and the Tauri command `view_position`; the mock transport
  answers it from its demo views and gains `deliverMessage()`, which files a
  new message and emits the core's events (used by 10.6.4).
  The UI uses it to find its scroll anchor after a rebuild. **Check:**
  `cargo nextest run -p mrv-mailbox view_position`.
- [x] **10.6.2 Refetch without flicker.** In `features/message-list/live/` add
  `use-live-window.ts`: on a change for the open view, refetch the visible window
  under the same query keys (TanStack keeps the old rows until the new ones
  land, so no `keepPreviousData` is needed; it would show one view's rows under
  another's handle on a folder switch) and rows keyed by message ID
  (`rowKey`). The hook waits until every page and the count have settled, then
  finds the anchor row in the loaded rows, or by `view_position`.
  `anchor.logic.ts` has `computeScrollAdjust(anchor, newAnchorIndex, rowHeight)`:
  when the user has scrolled down, rows inserted above keep the visible rows in
  place; at the top, the new row slides in using the motion tokens (none with
  reduced motion); `arrived.logic.ts` names the rows above the first one the
  list held. **Design refs:** `inbox-list`, `inbox-row`. **Check:**
  `anchor.logic.test.ts`.
- [x] **10.6.3 Handle a selected row that leaves.** Phase 4.8.5 keeps the
  selection by `MessageId`. Add `reconcileSelection(prev, window) -> Selection`
  in `features/message-list/selection/reconcile.logic.ts` for the case it does not
  cover: when the selected message left the view (moved or expunged elsewhere),
  move the focus to the row now at its old index, as Thunderbird does after a
  delete. `use-reconcile-selection.ts` applies it once each live change's
  refetch has settled, and only for live changes (collapsing a thread
  doesn't move the selection). **Check:** `reconcile.logic.test.ts`.
- [x] **10.6.4 Update counts and test the flow.** `FolderCountsChanged` patches the
  sidebar counts in place with tabular figures so the row width doesn't change
  (already so: the folder queries keep their rows while they refetch, and
  `CountBadge` is `tabular-nums`).
  Add `apps/desktop/e2e/live-updates.spec.ts`: the mock's `deliverMessage()`
  files a new message and emits `MessagesChanged` (in browser mode,
  `?mail=arrives` makes F5 deliver one); the test checks that the row appears
  and slides in, the selected row is unchanged, no skeleton rendered, and,
  scrolled down, the rows on screen don't move. A change counts as landed once
  the view is settled and its loaded rows were replaced (a fast transport
  answers before React renders a fetching state). **Design refs:** `inbox-list`,
  `inbox-row`, `sidebar-item`. **Check:** `just e2e`.
- [x] **10.6.5 Measure B10.** Add `crates/mrv-bench/src/scenarios/new_mail_latency.rs`:
  against Docker Dovecot, APPEND a message from a second connection and time
  until `MessagesChanged` includes it. Run 20 times and record p50 and p95 in
  `bench/baseline.json`. **Check:** `cargo run -p mrv-bench -- new-mail-latency`
  reports p95 ≤ 3 s.
  It runs an `AccountSupervisor` (alice's fixture login, no keychain) with
  a `MailboxService` view on INBOX, waits until the view has been quiet for
  4 s (the supervisor reports `Idle` before its first IDLE), and times from
  the APPEND's OK to the rebuilt view. Result (2026-12-30, 50k-message
  Inbox, debug build): p50 1,659 ms, p95 1,667 ms. The bench found that
  mail in the reply to `NOTIFY SET` was dropped; `notify_set` now returns
  those events and the round ends at once.
- [x] **10.6.6 Commit.** `feat(message-list): live updates that keep scroll and selection`.

## Learning site pages

Site: `learn/phase-10/`. Walkthrough topics (one page each):

1. `04-walkthrough/01-the-idle-loop.md`: `IdleSession`, `run_idle_loop`, the 29-minute refresh and the 2-second wait, compared with `nsImapProtocol::Idle`/`EndIdle`.
2. `04-walkthrough/02-polling-with-status.md`: `PollSettings`, `folders_to_probe`, `status_changed` and the jittered sync loop.
3. `04-walkthrough/03-the-notify-extension.md`: `notify_set`, `notify_hints`, and why Thunderbird never needed it.
4. `04-walkthrough/04-backoff-and-connectivity.md`: `Backoff`, `classify`, `next_state`, the NetworkManager monitor and the suspend watcher.
5. `04-walkthrough/05-what-counts-as-new-mail.md`: the `New` flag, `notifiable_messages`, and the rules taken from `MailNotificationManager.sys.mjs`.
6. `04-walkthrough/06-notification-text.md`: `build_notice`, grouping and word-boundary previews.
7. `04-walkthrough/07-tray-and-badge.md`: `build_tray`, `render_badge` and close-to-tray.
8. `04-walkthrough/08-live-list-updates.md`: `view_position`, `use-live-window.ts`, `computeScrollAdjust` and `reconcileSelection`.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| IDLE start/events/done | `crates/mrv-imap/src/idle/*` (`mod tests`) | Continuation, rejection, untagged after DONE |
| Unsolicited X during IDLE | `crates/mrv-imap/tests/test_imap_unsolicited_x_during_idle.rs` | Port of TB test |
| IDLE new mail | `crates/mrv-sync/tests/idle_new_mail.rs` | Append → ingest within 3 s |
| 29-minute refresh | `crates/mrv-sync/src/push/idle_timing.rs` | Paused-time re-IDLE |
| Poll targets and settings | `crates/mrv-sync/src/push/poll_targets_tests.rs`, `poll_settings.rs` | Folder choice and defaults |
| Biff | `crates/mrv-sync/tests/test_imap_biff.rs` | Port of TB test |
| NOTIFY | `crates/mrv-sync/tests/notify_other_folder.rs` | Push for a non-selected folder; overflow fallback |
| Backoff and reconnect | `crates/mrv-sync/tests/reconnect_backoff.rs`, `supervisor/backoff.rs` | Delays, reset, resync |
| Notification rules | `crates/mrv-core/src/notify/new_mail_rules_tests.rs` | Special folders, junk, filtered, no repeats |
| Notice text | `crates/mrv-core/src/notify/notice_text.rs` | Titles, grouping, preview cut |
| Unread total | `crates/mrv-mailbox/tests/unread_total.rs` | Folders that count, debounce, ends on the latest value |
| Badge rendering | `apps/desktop/src-tauri/src/features/tray/badge_tests.rs` | Pixel hashes |
| Close to tray, autostart | `apps/desktop/src-tauri/src/features/tray/close_to_tray.rs`, `autostart.rs`; `apps/desktop/e2e-desktop/close-to-tray.spec.ts` | Only the main window with a tray hides; the entry is written and removed; the real app hides on close |
| Live window and selection | `features/message-list/live/*.test.ts`, `selection/reconcile.logic.test.ts` | Scroll anchor, selection by ID |
| Live updates E2E | `apps/desktop/e2e/live-updates.spec.ts` | No flicker, selection kept |
| B10 | `crates/mrv-bench/src/scenarios/new_mail_latency.rs` | ≤ 3 s p95 |

Command: `just test` (plus `just e2e` and `cargo run -p mrv-bench -- new-mail-latency` with Dovecot running)

**Manual checks**

1. Select a message in the Inbox, then send yourself an email → within 3 s a new row slides in at the top; the selected message stays selected.
2. Wait for the notification and click it → the main window comes forward and the new message opens.
3. Send yourself three emails quickly → one notification says "3 new messages".
4. Move a message into Sent on the server from another client → no notification.
5. Look at the tray → the badge shows the unread count; mark a message read in another client and the badge drops after the next sync.
6. Turn on "Close to tray" and close the window → the window hides; click the tray icon → it returns.
7. Run `nmcli networking off` → the sync status shows "Offline" with no retries; run `nmcli networking on` → "Live" again within seconds and missed mail appears.
8. Suspend and resume the laptop → the account reconnects and mail sent during sleep appears.
9. Press F5 → every account checks now and the status shows activity.
10. With "Start at login" on and a release build run once, log out and in → mrvmail is in the tray with no window; click the tray icon → the window shows.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [x] B10: new mail visible ≤ 3 s after server arrival (p95 over 20 runs, local Dovecot), recorded in `bench/baseline.json`.
- [ ] No notification for Sent, Drafts, Trash, Junk, Archive, Templates, virtual folders, junk messages or repeats (tests above pass).
- [ ] Decisions 0030 and 0031 are recorded.
- [ ] The learning site `learn/phase-10/` builds with `just learn-phase 10`, all 8 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step, such as `TODO(phase-11.8.6)`).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`.
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots (notification, tray badge, offline status) into `learn/phase-10/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 10`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
