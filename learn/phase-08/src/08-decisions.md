# Decisions

- **[0009: IMAP library](../../../plan/decisions/0009-imap-library.md).**
  `imap-codec` and `imap-next`, pinned exactly. The comparison spike measured
  extension coverage, quirk handling, parser speed and maintenance for both
  candidates against the local Dovecot.
- **[0026: Folder reconciliation](../../../plan/decisions/0026-folder-reconciliation.md).**
  The server is the source of truth. Folders match on the server path; a
  folder the server no longer lists is deleted with its messages; the
  client-owned flags survive; a failed listing changes nothing; the sort
  order follows Thunderbird's `compareFolders` with a numeric collator.
