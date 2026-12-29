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
