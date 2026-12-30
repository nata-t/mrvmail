# Thunderbird inspiration

What this phase took from Thunderbird, what it changed, and what it left
out. Paths are under `TB/` (`../thunderbird-desktop`).

## IDLE (`mailnews/imap/src/nsImapProtocol.cpp`)

| Thunderbird | mrvmail | Verdict |
|---|---|---|
| `Idle()`: untagged data before or after `+ idling` is idle data | `IdleSession::start` keeps it in `pending` | Copied |
| `HandleIdleResponses()` returns false on a tagged `NO`/`BAD`: "treat like IDLE not enabled" | `ImapError::IdleRejected`; the backend remembers it and the account polls | Copied |
| `EndIdle(waitForResponse)`: untagged data after `DONE` calls `OnNewIdleMessages` | `IdleSession::done` returns those events; the round counts them as a change | Copied |
| `EndIdle(false)` on shutdown: 5 s socket timeout | `DoneMode::Shutdown` (5 s); `Normal` waits 30 s | Copied |
| `kIdleWaitSeconds = 2` in `ImapThreadMainLoop` | `IdleTiming::settle` | Copied |
| The IMAP thread and URL queue; IDLE ends when a URL arrives for that connection | One tokio task per account; the IDLE connection is `hold_for_push`, so other work uses another connection | Simplified |
| No IDLE renewal | `DONE` and a new `IDLE` every 29 minutes (RFC 2177 §3) | From the RFC |
| `OnNewIdleMessages` runs a select URL that updates the folder | The loop asks the supervisor for `SyncCommand::SyncFolder`, which runs the Phase 9 incremental sync | Simplified |

Ported test: `test_imapUnsolicitedXDuringIdle.js` →
`crates/mrv-imap/tests/test_imap_unsolicited_x_during_idle.rs`. The fake
server's `IdleHub` plays the part of `ImapDaemon.sendUnsolicited`.

## Polling (`nsImapIncomingServer.cpp`, `nsMsgBiffManager.cpp`, `mailnews.js`)

| Thunderbird | mrvmail | Verdict |
|---|---|---|
| `check_time` 10 min, `use_status_for_biff`, `add_interval_jitter` | `PollSettings` with the same defaults (`server.check_every_minutes`, `sync.use_status`, `sync.poll_jitter`) | Copied |
| `SetNextBiffTime`: jitter up to 5% of the interval, 1–30 s | `poll_clock::jittered` | Copied |
| `UpdateStatus`: `STATUS`, then a sync only when it differs | `status_changed`, `poll_account` | Copied |
| `check_all_folders_for_new` (off) and the per-folder `CheckNew` flag | Every synced folder is probed | Skipped: every folder is kept in sync, and a probe is cheap |
| No poll of the open folder | The open folder every 2 min (`sync.visible_folder_interval_s`) | Added |
| `key_getNewMessages` (F5) | `mail.getNewMessages` → `sync_now_all` | Copied |

Ported test: `test_imapBiff.js` → `crates/mrv-sync/tests/test_imap_biff.rs`:
new mail in a folder that isn't selected, a message read elsewhere plus new
mail in one check, a quiet folder not synced. The IDLE half of the original
is `tests/idle_new_mail.rs`. Its "notify once" half belongs to 10.4.

## NOTIFY (RFC 5465)

Thunderbird has no NOTIFY (`nsImapCore.h` has no capability bit for it).
Everything in `notify_set`, `ensure_notify` and `notify_hints` follows the
RFC.

## Reconnecting

| Thunderbird | mrvmail | Verdict |
|---|---|---|
| `fServerUnavailable` (`nsImapServerResponseParser.cpp`): a login refused with `[UNAVAILABLE]` skips the password prompt and other mechanisms | `ImapError::Unavailable`, classified transient | Copied |
| `nsIOService` offline state from the OS network monitor | NetworkManager over D-Bus, `AlwaysOnline` without it (decision 0030) | Simplified |
| Retries a failed URL once (`RetryUrl`) | Full-jitter backoff, 1 s doubling to 5 min, reset on success | From common practice; Thunderbird has no backoff |
| No suspend handling; dead sockets time out | logind `PrepareForSleep`, plus TCP keepalive after 60 s | Added |

## Notifications (`MailNotificationManager.sys.mjs`, `nsMsgMessageFlags.idl`)

| Thunderbird | mrvmail | Verdict |
|---|---|---|
| `New` (0x10000), runtime-only, cleared when the folder is viewed | `MessageFlags::NEW` set by incremental syncs, cleared by `clear_new` on open | Copied |
| `_getFirstRealFolderWithNewMail`: Inbox, or no special use and not virtual | `notifiable_messages`; All Mail counts as an archive | Copied |
| `_getNewMsgKeysNotNotified`, `_folderNewestNotifiedTime` (in memory) | `notify.newest_notified_at` in `folder_properties` | Copied, persisted |
| `_getAlertTitle`, `_getAlertBody` with `Intl.Segmenter` | `build_notice`, `cut_preview` with `unicode-segmentation` | Copied |
| One alert per biff | Bursts within 2 s per account join | Added |
| `_showAlert` actions (mark as read, delete) for one message | A click opens the message; the buttons wait for Phase 11.8.6 | Simplified |
| The custom alert window and Glean telemetry | The OS notification only | Skipped |

## Tray and badge

Studied: `mailnews/base/src/MailNotificationService.sys.mjs`,
`MailNotificationManager.sys.mjs` (`_updateUnreadCount`),
`MessengerLinuxTrayIntegration.sys.mjs`, `mail/base/content/closeToTray.mjs`
and `rust/sys_tray/src/`.

| Thunderbird | mrvmail | Verdict |
|---|---|---|
| `confirmShouldCount`: no special folder but the Inbox, no virtual folder, Inboxes only by default (`mail.notification.count.inbox_only`) | `counts_toward_badge`, `notifications.count_inbox_only`; All Mail never counts | Copied |
| `_updateUnreadCount` sets `_pendingUpdate` while a badge renders, then renders once more | `follow_unread_total`: a `watch` tick during a count runs one more count; 500 ms debounce | Copied |
| `mergeTrayIconBadge`: badge drawn into the icon at 60%, bottom right, on a canvas | `render_badge` with a 5×7 bitmap font | Copied in Rust |
| `sys_tray` on ksni; the menu has only Quit | Tauri's tray with its `linux-ksni` backend; Show mrvmail, Check mail now, Quit | Simplified, two items added |
| `closeToTray.mjs`: only the last 3-pane window hides | `close_to_tray`, called by the webview's close handler; also needs a showing tray icon | Copied, guarded |
| No start-at-login option on Linux | An XDG Autostart entry with `--hidden` | Added (the user's choice) |
