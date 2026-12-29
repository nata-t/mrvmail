# Overview

Phase 9 makes a synced folder hold its messages. The first sync of a folder
downloads every header, newest first, in batches that grow while the server
is fast; after that, each pass asks the server only for what changed, with
QRESYNC where it exists, CONDSTORE where only that exists, and a plain
UID SEARCH otherwise. A folder whose UIDVALIDITY changed is emptied and
filled again without duplicates. Bodies come when a message is opened and,
while the machine is idle, in the background. The sidebar footer always says
what the sync is doing.

![The sync status popover: both accounts up to date, with Sync now](images/sync-popover.png)

## What we built

- **Sync state and UID sets** (9.1): `folder_sync_state` per folder,
  `UidSet` with the two chunkings, and `choose_strategy`, the table that picks
  Initial, QRESYNC, CONDSTORE or plain (decision 0027).
- **The first header sync** (9.2): `UID FETCH` of ENVELOPE, BODYSTRUCTURE and
  the header fields, newest first, in `AdjustChunkSize` batches, each committed
  as one ingest batch so rows appear while the fetch runs and a cut sync resumes
  from `known_uids`; snippets from `BODY.PEEK[TEXT]<0.N>` previews.
- **Incremental sync** (9.3–9.5): `SELECT (QRESYNC …)` with `VANISHED
  (EARLIER)` applied before the flag changes; `FETCH … (CHANGEDSINCE n)` plus an
  `EXISTS` check on CONDSTORE servers; `UID SEARCH ALL` against the local UIDs
  on the rest. Flags map through Thunderbird's `NotifyMessageFlags` table.
- **UIDVALIDITY** (9.6): the folder's messages go, its state resets, and the
  initial sync runs again in the same pass.
- **Bodies on demand** (9.7): `ensure_body` fetches a message when the reader
  asks, whole or as a `sync.full_fetch_max_kb` prefix with parts on demand,
  with one in-flight fetch per message; the reader shows a line skeleton, then
  the body, or **Retry** when offline.
- **Prefetch** (9.8): a job that walks each account's folders in
  Thunderbird's autosync order, groups by size, retries three times and pauses
  while the user is active; the Offline settings page holds its limits
  (decision 0028).
- **The sync loop and its status** (9.9): one pass per account over every
  folder, Inbox first, on a timer and on **Sync now**; throttled progress
  events; the footer row and the per-account popover.
- **Proof** (9.10): the convergence property test over four server profiles,
  fourteen ported Thunderbird scenarios, the real Dovecot test, the Gmail smoke
  test, and the budgets.

![Offline: the footer says so and the tooltip keeps the last error](images/sync-offline.png)

## Budgets

| Budget | Measure | Value | Limit | Met |
|---|---|---|---|---|
| B8 | First header sync of the 50k-message Inbox (local Dovecot) | 11.0 s | 30 s | yes |
| B9 | Incremental sync with no changes (QRESYNC, median of 20) | 51.2 ms | 200 ms | yes |

From `just bench-imap` on 2026-12-29 (12th Gen i7-1265U, 12 cores, on mains
power); both figures are in `bench/baseline.json`.

## Not in this phase

- **IDLE and notifications** are Phase 10; this phase polls on the account's
  check interval and on request.
- **Writing to the server** (flag changes, moves, deletes made here) is
  Phase 11; this phase only reads.
- **Gmail's labels and `X-GM-*` attributes** are Phase 19; Gmail syncs here as
  a plain IMAP server.
- **POP3 and Exchange** are Phases 20 and 21; `MailBackend` leaves their
  message methods as `Unsupported` until then.
