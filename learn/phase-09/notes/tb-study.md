# Thunderbird study notes, Phase 9

`TB/` is `../thunderbird-desktop`. Line numbers are from the checkout read on
2026-12-24.

## nsImapProtocol.cpp

**Header field lists** (:104-108): `IMAP_ENV_HEADERS` = `From To Cc Bcc
Subject Date Message-ID`; `IMAP_DB_HEADERS` = `Priority X-Priority References
Newsgroups In-Reply-To Content-Type Reply-To Received`. `Received` is the date
fallback (`test_missingDateUsesReceived.js`). With `gUseEnvelopeCmd` (default
false) only the DB headers go in `HEADER.FIELDS` and ENVELOPE covers the rest.

**Chunk prefs** (:304-355, `mailnews.js:155-159`): `chunk_size` 65536,
`min_chunk_size_threshold` 98304 (1.5 × chunk), `chunk_fast` 2 s,
`chunk_ideal` 4 s, `chunk_add` 8192. Compile-time fallbacks differ (250000 /
16384). The learned size is global and written back to the prefs when dirty.

**`AdjustChunkSize`** (:3530-3559), exactly:

```
delta = now - start (seconds); if delta < 0 return
if delta <= tooFast && curFetchSize >= chunkSize:  chunkSize += add; threshold = chunkSize*1.5 (no max)
else if delta <= ideal:                             keep
else: if chunkSize > startSize: chunkSize = startSize
      else if chunkSize > add*2: chunkSize -= add
      threshold = chunkSize*1.5
```

It runs at the start of the *next* `kEveryThingRFC822` fetch when
`m_trackingTime` is set, so each chunk is timed by the fetch after it. Only
the non-peek path times chunks.

**`FetchTryChunking`** (:3884-3930): chunk when `m_fetchByChunks && tryChunking
&& rev1 && downloadSize > threshold`. The loop saves `bytesFetched =
m_chunkSize` before each `FetchMessage` (which may change the size), then
`startByte += bytesFetched`; it stops on `GetLastFetchChunkReceived()`, on a
0-byte chunk ("message probably expunged"), death or interrupt. Range syntax
`BODY.PEEK[]<start.count>`.

**`FetchMessage` commands** (:3650-3880): whole message `UID fetch %s (UID
RFC822.SIZE BODY[]<s.n>)` (`.PEEK` variant for offline store); headers `UID
fetch %s (UID RFC822.SIZE FLAGS BODY.PEEK[HEADER.FIELDS (<ENV+DB headers>)])`,
with `X-GM-MSGID X-GM-THRID X-GM-LABELS` prepended on Gmail (:3773); flags
`UID fetch %s (FLAGS)` plus an optional ` (CHANGEDSINCE n)`; preview
`kBodyStart` = `UID fetch %s (UID BODY.PEEK[HEADER.FIELDS (Content-Type
Content-Transfer-Encoding)] BODY.PEEK[TEXT]<0.N>)` (:3798-3806).

**`ProcessMailboxUpdate`** (:4224-4524):

1. `needFullFolderSync = !mFolderHighestUID || (flagStateEmpty && !useCS)`.
2. `needFolderSync = ((flagStateEmpty || added == deleted) && (!useCS ||
   (showDeleted && NumberOfMessages() != mFolderTotalMsgCount))) || (useCS &&
   fHighestModSeq != mFolderLastModSeq)`.
3. Either → `1:*` flags; with CONDSTORE and no full sync, `StartCapture()` and
   ` (CHANGEDSINCE <lastModSeq>)`.
4. CHANGEDSINCE sanity check: count UIDs above the high-water mark from the
   top of the flag state (`numNewUIDs`); `expungeHappened ||= numNewUIDs !=
   (numExists - numPrevExists)`. If so: `Reset()`, `SetPartialUIDFetch(false)`,
   full `1:* (FLAGS)` refetch. Else if no new UIDs but a flag change,
   `ResetHighestRecordedUID()`.
5. No sync needed: fetch `<highestRecordedUID+1>:*` flags ("only new messages
   please"); with CONDSTORE and no recorded UID, use `mFolderHighestUID`.
6. `UpdateImapMailboxInfo` → `GetMsgHdrsToDownload` → `FolderHeaderDump` →
   wait for bodies to fetch → `FolderMsgDump(kEveryThingRFC822Peek)`.

`FolderMsgDumpLoop` (:4602) builds UID strings with `AllocateImapUidString`
(`nsImapUtils.cpp:243`), which bridges gaps using the flag state unless the
fetch was partial.

**Parser** (`nsImapServerResponseParser.cpp`): `lastChunk = !chunk ||
numberOfCharsInThisChunk != GetCurFetchSize()` (:2339), so any short literal
ends the download; a truncated literal (`origin + chunk < fTotalDownloadSize`)
calls `AbortMessageDownLoad()` (:1806); a CRLF split across chunks is repaired
(:2384-2420).

## nsImapMailFolder.cpp

- `UpdateImapMailboxInfo` (:2423-2578): UIDVALIDITY change →
  `HandleUidInvalidation` then re-add everything; empty flag state → delete
  every local key; else `FindUidsToDelete` and, unless `kJustExpunged`,
  `FindUidsToAdd`. Partial fetch → trust only STATUS's unseen count.
  **Missing UIDNEXT** (:2569-2575): "some servers don't return UIDNEXT on
  SELECT - don't crunch existing values": `if (nextUID != 0) m_nextUID = nextUID`.
- `HandleUidInvalidation` (:2585-2655): back up and recreate the DB, set the
  new UIDVALIDITY, clear the MODSEQ property and the high-water UID.
- `NotifyMessageFlags` (:4756): Read←Seen, Replied←Answered, Marked←Flagged,
  IMAPDeleted←Deleted, Forwarded←`$Forwarded` (if supported), MDNSent←
  `$MDNSent` (if supported); other keywords via `HandleCustomFlags`.

## Flag bits

`nsImapCore.h:44-59`: Seen 0x01, Answered 0x02, Flagged 0x04, Deleted 0x08,
Draft 0x10, Recent 0x20, Forwarded 0x40, MDNSent 0x80, CustomKeyword 0x100.
`nsMsgMessageFlags.idl`: Read 0x1, Replied 0x2, Marked 0x4, Forwarded 0x1000,
IMAPDeleted 0x200000, MDNReportSent 0x800000 (already in `MessageFlags`).

## nsImapFlagAndUidState.cpp

Two parallel arrays (`fUids`, `fFlags`) by sequence number, plus per-UID
keyword hashes and a lazy UID index. `AddUidFlagPair` rejects UID 0 and caps
the index at 1<<24; `fStartCapture` counts additions during a CHANGEDSINCE
reply (`GetNumAdded`). `ExpungeByIndex` shifts later sequence numbers.
**Simplified** in mrvmail: `message_locations` is the cache (`known_uids`,
`flags_by_uid`, `remove_uids`).

## Autosync (nsAutoSyncManager, nsAutoSyncState)

Constants: `kFirstPassMessageSize` 60 KB, `kIdleTimeInSec` 10,
`kGroupRetryCount` 3, `kDefaultGroupSize` 2000×1024, `kFirstGroupSizeLimit`
60 KB (when the user isn't idle), update interval 10 min, 250 headers per
timer tick (400 ms). Default download model: chained.

`nsDefaultAutoSyncMsgStrategy::Sort`: ≤ 60 KB before > 60 KB; small ones newest
first, ties smaller first; large ones smaller first. `IsExcluded`: `maxAge > 0
&& date < cutoff(maxAge)`. Folder order: open DB first, then INBOX > DRAFTS >
SUBFOLDERS > TRASH; virtual and orphan folders excluded.
`DoesMsgFitDownloadCriteria` excludes IMAPDeleted and already-offline messages.

`GetNextGroupOfMessages` (:204-298): sort the pending tail, skip missing,
offline, excluded and zero-size messages; a single message ≥ limit is taken
alone; stop when `actual + size > limit`. `TryCurrentGroupAgain(n)`: retry
counter > n → give up, else roll back the offset. `Pause` on sleep/offline,
`Resume` restarts the timer and clears `mUpdateInProgress` (a workaround for
`OnStopRunningUrl` never firing). `DownloadMessagesForOffline` fails with
NOT_AVAILABLE on zero count or size so an empty folder can't block the queue.

## Tests to port (TB/mailnews/imap/test/unit/)

| Test | Scenario | Assertion |
|---|---|---|
| `test_imapChunks.js` | RFC822.SIZE under-reported by 100 bytes, chunk 1000 | saved content equals the original |
| `test_chunkLastLF.js` | size under-reported by 55, chunk boundary on a line end | streamed bytes equal the original after CRLF→LF |
| `test_imapTruncatedOfflineBody.js` | 46 KB message cut at 20000 bytes | the truncated message has no Offline flag; the whole one does |
| `test_imapAutoSync.js` | startup + idle, a CheckNew target folder, a move | every target header Offline, 2 messages, queues empty |
| `test_autosync_date_constraints.js` | `autosync_max_age_days` 4; ages 2, 8, 10 days | old headers `pendingRemoval`; expunged bytes counted once |
| `test_autosync_stops.js` | 20 folders, then delete all and remove the account | timer stops < 2 s, discovery and update queues empty |
| `test_syncChanges.js` | server deletes and expunges the only message | local count 0 |
| `test_imapFlagChange.js` | server flips `$Forwarded`, `\Seen`, `\Answered`, keywords, NonJunk | each maps to the right local bit, keyword or junk score |
| `test_imapHighWater.js` | offline dummy headers with huge keys | `highWater` equals the largest real key |
| `test_missingDateUsesReceived.js` | no Date, two Received, INTERNALDATE 2026 | `received` fetched; date = topmost Received (946684800) |
| `test_downloadOffline.js` | over-reported size, then a corrupt store token | all Offline; corrupt copy re-downloaded |

## Porting takeaways

- Persist per folder: UIDVALIDITY, HIGHESTMODSEQ, UIDNEXT (kept when the
  server omits it); the high-water UID is `known_uids().max()`.
- CHANGEDSINCE sanity: when new UIDs don't explain the EXISTS change, find
  the expunges (we use `UID SEARCH ALL` rather than a full flag refetch).
- UIDVALIDITY change: forget MODSEQ and locations in one transaction, refetch.
- Bodies: chunk above the threshold; a short chunk is EOF whatever
  RFC822.SIZE says; never mark offline when fewer octets arrived than the
  size; repair a CRLF split across chunks.
- Autosync: small-newest-first, 2 MB groups, 3 retries, age limit only when
  > 0, skip zero-size messages.
