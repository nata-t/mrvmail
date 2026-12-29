# Phase 10 Thunderbird study notes (2026-12-29)

Paths are relative to `TB/` (`../thunderbird-desktop`).

## IDLE (`mailnews/imap/src/nsImapProtocol.cpp`)

- `kIdleWaitSeconds = 2` (L111). `ImapThreadMainLoop` (L1512): when no URL
  is queued, IDLE is enabled, the server has `kHasIdleCapability`
  (`nsImapCore.h` L126) and a folder is selected, it sets `idlePending` and
  sleeps 2 s. A URL arriving in those 2 s cancels the IDLE; otherwise `Idle()`.
- `Idle()` (L7900): sends `<tag> IDLE`. Untagged data may come before or
  after `+ idling` and is treated like later idle data. A tagged `NO`/`BAD`
  makes `HandleIdleResponses` return false: "treat like IDLE not enabled".
- `HandleIdleResponses()` (L1642): parses every available line. Any untagged
  response while idling calls `OnNewIdleMessages()`, which runs a select URL
  that ends IDLE and updates the folder. It does not inspect what the untagged
  response was, so `* XFOO bar` is harmless and the `* 1 EXISTS` after it
  still triggers the update.
- `EndIdle(waitForResponse)` (L7924): sends `DONE`; with `waitForResponse`
  false (shutdown) sets a 5 s socket timeout. Untagged responses after `DONE`
  still call `OnNewIdleMessages()` (RFC 2177 allows them).
- No 29-minute re-IDLE in Thunderbird: the socket timeout and server drops
  handle it. We follow RFC 2177 §3 instead.

## Notifications (`mailnews/base/src/MailNotificationManager.sys.mjs`)

- `_getFirstRealFolderWithNewMail` (L417): Inbox always; skip folders with
  any SpecialUse flag (Drafts, Trash, Sent, Templates, Junk, Archive, Queue)
  or Virtual.
- No repeats (`_getNewMsgKeysNotNotified` L637, `_saveNotificationTime`
  L661): keep keys whose Date header (`dateInSeconds`) is newer than the
  folder's newest notified Date; store the max after the alert shows. In
  memory only in TB; we persist it in `folder_properties`.
- Title (`_getAlertTitle` L446): "{server} received N new message(s)".
- Body (`_getAlertBody` L462): "subject from sender" when both shown, then
  `\n\n` and the preview. Preview cut: at the first word segment whose UTF-16
  index is > `preview_length` (40), `substring(0, index).trimEnd() + "…"`.
- Actions only when one message (`_showAlert` L540): default
  `mark-as-read,delete`. Click opens the message.
- `_updateUnreadCount` (L684): re-entrancy guard with one pending re-run.
  Counted folders: `mail.notification.count.inbox_only` (default true) means
  only Inboxes count toward the badge.

## Tray

- `closeToTray.mjs`: hide only when `mail.closeToTray` and this is the last
  3-pane window.
- `mergeTrayIconBadge`: badge scaled to 60%, bottom right. Badge drawing
  (`SystemTrayBadgeManager.sys.mjs`): red `#b40000` circle, white bold text,
  "99+" from 100.
- `rust/sys_tray`: menu has only Quit; tooltip "N unread messages"; badge only
  when count > 0.

## Defaults (`mailnews.js`, `all-thunderbird.js`)

`use_idle` true, `check_time` 10, `check_all_folders_for_new` false,
`use_status_for_biff` true, `add_interval_jitter` true, `show_alert` true,
`show_preview/subject/sender` true, `preview_length` 40,
`enabled_actions` "mark-as-read,delete", `play_sound` true on Linux,
`mail.closeToTray` false.

## Biff jitter (`nsMsgBiffManager.cpp` `SetNextBiffTime` L180)

`j = clamp(5% of interval, 1 s, 30 s)`, then a random offset in `(-j, +j)`.
For 10 minutes that is ±30 s. The plan's 10.2.4 says ±10%; revisit there.

## Tests to port

- `test_imapUnsolicitedXDuringIdle.js`: INBOX enters IDLE, a message is added,
  the server sends `* XFOO bar` then `* 1 EXISTS`; the message must arrive.
- `test_imapBiff.js`: (1) IDLE delivery biffs once with total/unread/new = 1;
  (2) STATUS defers biff until flags sync (one old message read elsewhere, 4
  added: total 7, unread 4, new 4, one notification); (3) a status with no
  fresh unseen does not biff.

## Differences to decide at their steps

- 10.2.4 jitter: TB uses ±5% clamped to 1–30 s, plan says ±10%.
- 10.4.3 repeats: TB compares the Date header; plan says "newer than
  `notify.newest_notified_at`" (same idea, persisted).
- 10.5.2 unread total: TB counts Inboxes only by default; plan says
  "notifying folders".
