# Thunderbird inspiration

What this phase took from Thunderbird (`../thunderbird-desktop`), what it
simplified and what it left out. The study notes are in
`learn/phase-09/notes/tb-study.md`.

## Copied

| Thunderbird | What we took |
|---|---|
| `nsImapProtocol.cpp` `FolderHeaderDump`, `FolderMsgDumpLoop`, `IMAP_DB_HEADERS` | One `UID FETCH` per batch of UIDs; the header field list, minus `Newsgroups` and `Received` |
| `nsImapProtocol.cpp` `kBodyStart` preview fetch | `HEADER.FIELDS (CONTENT-TYPE CONTENT-TRANSFER-ENCODING)` plus `BODY.PEEK[TEXT]<0.N>`, parsed as a small message, for the list snippet |
| `nsImapProtocol.cpp` `AdjustChunkSize`, `mailnews.js` chunk prefs | `AdaptiveSize::record`, line for line, with 64 KiB / 8 KiB for bytes and 500 / 250 for header UIDs |
| `nsImapProtocol.cpp` `ProcessMailboxUpdate` | The CONDSTORE path (`CHANGEDSINCE`, the expunge test against `EXISTS`) and the plain path (`highest+1:*`, flag re-read), in 9.4 and 9.5 |
| `nsImapMailFolder.cpp` `UpdateImapMailboxInfo` | A `SELECT` without `[UIDNEXT]` keeps the stored value |
| `nsImapMailFolder.cpp` `HandleUidInvalidation` | A UIDVALIDITY change forgets MODSEQ and every location, then refetches (9.6) |
| `nsImapMailFolder.cpp` `NotifyMessageFlags`, `nsImapCore.h` | The flag table: Seen, Answered, Flagged, Deleted, `$Forwarded`, `$MDNSent`; other keywords are tags |
| `nsAutoSyncManager.cpp`, `nsAutoSyncState.cpp` | The prefetch order (≤ 60 KB first, newest first), 2 MB groups, 3 retries, 10 s idle, in 9.8 |
| `test_missingDateUsesReceived.js` | A message without `Date` takes the server's arrival date |

## Simplified

- **The UID and flag cache.** `nsImapFlagAndUidState` keeps two parallel
  arrays per connection and rebuilds them on every `SELECT`. The
  `message_locations` table already holds a UID and a MODSEQ per message
  and folder, so `known_uids`, `flags_by_uid` and `remove_uids` are the
  cache, and an interrupted sync needs no bookkeeping of its own.
- **The date fallback.** Thunderbird fetches the `Received` header to date
  a message with no `Date`. `INTERNALDATE` comes free with every fetch and
  says the same thing, so `Received` is left out of the field list.
- **`ENVELOPE` instead of the first half of the header list.** The server
  has parsed those fields already; we print them back into header lines
  and run the Phase 4 parser once over everything.
- **CONDSTORE on by default** (decision 0027). Thunderbird's
  `mail.server.default.use_condstore` is still false from 2010; a per-folder
  `imap.condstore_broken` flag covers the servers that caused it.
- **The reset is a transaction**, not a summary-file rebuild.

## Skipped

- **QRESYNC** has no Thunderbird counterpart; 9.3 follows RFC 7162 §3.2.
- **The global learned chunk size** written back to the prefs: ours is kept
  per account in memory and starts over with the app.
- **Gmail's `X-GM-*` fetch items** wait for Phase 19.
- **The `Newsgroups` header** waits for Phase 33.
