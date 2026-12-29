# Glossary

- **UID**: a message's number inside one folder, stable while the folder's
  UIDVALIDITY stays the same (RFC 9051 §2.3.1.1).
- **UIDVALIDITY**: a folder's generation number; when it changes, every
  stored UID is meaningless and the folder is synced again (9.6).
- **UIDNEXT**: the UID the next new message will get; a cheap "anything
  new?" check.
- **MODSEQ / HIGHESTMODSEQ**: a per-message change counter and the folder's
  highest one (RFC 7162, CONDSTORE); "what changed since n" questions use it.
- **CONDSTORE**: the extension that adds MODSEQ, `CHANGEDSINCE` fetches and
  `UNCHANGEDSINCE` stores.
- **QRESYNC**: the extension that lets one `SELECT` replay every expunge
  (`VANISHED`) and flag change since a MODSEQ.
- **VANISHED (EARLIER)**: the UIDs expunged since the MODSEQ a QRESYNC
  `SELECT` named.
- **Sequence set**: the wire form of a set of numbers, `1:5,8,10:12`; a
  `UidSet` prints to one and parses from one.
- **Initial sync**: the first fetch of a folder's headers, newest first, in
  adaptive batches.
- **Strategy**: which incremental path a sync takes: QRESYNC, CONDSTORE or
  plain IMAP (decision 0027).
- **Header-only message**: `body_state = 1`, a row with no blob; the body
  is fetched when opened (9.7) or by the prefetch job (9.8).
- **Snippet**: the first 200 characters of a body shown in the list; for
  header-only messages it comes from a preview fetch (9.2.6).
- **Adaptive size**: a request size that grows while requests are fast and
  full and falls back when they drag (`AdjustChunkSize`).
- **Sync progress**: the "Syncing Inbox — 12,400 of 50,000" event.
