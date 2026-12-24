# Thunderbird inspiration

What this phase took from Thunderbird (`../thunderbird-desktop`), what it
simplified and what it left out. The full study notes are in
`learn/phase-08/notes/tb-study.md`.

## Copied

| Thunderbird | What we took |
|---|---|
| `nsImapProtocol.cpp` `ProcessAfterAuthenticated` | The setup order: NAMESPACE, COMPRESS after the login, ENABLE, ID |
| `nsImapProtocol.cpp` `ChooseAuthMethod`, `TryToLogon` | Mechanism order, each tried with a fresh exchange; an `OK` without a challenge isn't a login |
| `nsImapProtocol.cpp` `BeginCompressing` | Inflating the bytes already read after the `OK` to COMPRESS |
| `nsImapProtocol.cpp` `LoadImapUrlInternal` | Inactivity timeouts: 160 s to connect, 100 s, 20 s for APPEND, longer for large copies |
| `nsImapProtocol.cpp` `DiscoverMailboxList`, `GetListSubscribedIsBrokenOnServer` | LIST per namespace, LSUB-only names kept as Noselect, INBOX always listed, the Zimbra version rule |
| `nsImapServerResponseParser.cpp` | Attributes read from every reply; `\NonExistent` is `\Noselect`; XLIST `\Inbox` is `INBOX`; the Zimbra `UID 5MODSEQ` fix; a bare `* ID` |
| `nsImapIncomingServer.cpp` `GetImapConnection`, `GetMaximumConnectionsNumber`, `ConnectionTimeOut` | Pool choice order, the INBOX connection kept for INBOX, 0 → 5 and negative → 1, 29-minute expiry |
| `nsImapNamespace.cpp` | Longest prefix with ties to the later namespace, INBOX personal, namespace roots |
| `nsImapMailFolder.cpp` `SetBoxFlags` | Attribute → flag mapping, one Trash, All Mail = Archive + AllMail |
| `MailboxDiscoveryFinished` | Creating a missing Trash (decision 0090) |
| `Imapd.sys.mjs` | The fake server's design: daemon, mailboxes, `_enabledCommands`, `mixinExtension` |

## Simplified

- **The fake server's account** is a map keyed by full name, not a tree with
  parent pointers.
- **Capabilities** are matched by name into our own flags, not Thunderbird's
  bit values. We add QRESYNC, BINARY, LITERAL-, SASL-IR, LIST-STATUS and
  IMAP4rev2.
- **Namespaces** come from the server only. There are no pref overrides yet,
  and `imap.namespaces` is stored as JSON, so a comma in a prefix is no
  problem (`test_imapNamespaceComma.js`).
- **One ENABLE** with QRESYNC, CONDSTORE and UTF8=ACCEPT, where Thunderbird
  sends two and keeps CONDSTORE off by default. Phase 9 syncs with QRESYNC.

## Different on purpose

- **Every folder is listed**, subscribed or not. Thunderbird lists only
  subscribed folders when it uses subscriptions. We keep the subscription
  with each folder, so "Show unsubscribed folders" is a filter.
- **More special-folder names.** Thunderbird matches only Inbox and Trash by
  name. We also look for Sent, Drafts, Junk, Archive and Templates under
  their usual names.
- **Gmail gets 10 connections** and a folder free for over 5 minutes gets a
  NOOP before reuse. Neither is in Thunderbird.

## Skipped

- The thread-per-connection model and the URL queue (`nsImapProtocol` runs
  each URL on its own thread). We use async tasks and the pool.
- NTLM and GSSAPI logins.
- The subscribe dialog's `DiscoverAllAndSubscribedBoxes` (Phase 18).
- MYRIGHTS and ACLs (Phase 18).
