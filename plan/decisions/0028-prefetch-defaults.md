# 0028: Prefetch default limits

- Status: Accepted
- Date: 2026-12-21
- Phase: 9.8

## Context
Background body prefetch (9.8) downloads message bodies while the app is idle,
so mail reads and searches offline. Thunderbird's IMAP auto-sync
(`TB/mailnews/imap/src/nsAutoSyncManager.cpp`,
`nsDefaultAutoSyncMsgStrategy`) downloads everything by default:
`mail.server.default.offline_download` true and `autosync_max_age_days` -1
(no limit), with no size limit unless the user sets one in Offline settings.

## Options
1. 365 days and 5 MB per message: bounded disk and bandwidth; older or larger
   messages download when opened.
2. **All mail, no size limit**: like Thunderbird. Everything is offline and
   searchable; uses the most disk and bandwidth on large mailboxes.
3. 90 days and 2 MB per message: lightest; older mail needs the network.

## Decision
- Prefetch **all mail with no size limit** by default:
  `sync.prefetch_max_age_days` = 0 and `sync.prefetch_max_message_kb` = 0, where
  0 means "no limit".
- Users can set both limits per account on the Offline settings page (9.8.4).
- Chosen by the user on 2026-12-21 (instead of the proposed 365 days, 5 MB).

## Consequences
- `is_excluded` (9.8.1) skips a limit whose value is 0.
- First sync of a large account takes longer and fills more disk; the Offline
  page shows how much is stored, and Phase 30 measures B8–B10 with prefetch on.
- Revisit if users with very large mailboxes report disk or bandwidth trouble.
