# Overview

Phase 8 is the first time mrvmail talks to a real mail server. It builds
`mrv-imap`, the IMAP client: TLS and STARTTLS, capabilities, the login
mechanisms, ID, ENABLE and COMPRESS, a per-server connection pool,
namespaces, LIST and special-use detection. On top of it, `mrv-sync` starts:
a `MailBackend` trait, a reconciler that keeps the local `folders` table
equal to the server's list, and one supervisor per account. The sidebar
then shows each account's real folder tree, with icons, nesting and unread
counts, and an account menu to refresh it.

![Two accounts' real folder trees in the sidebar](images/folder-tree.png)

## What we built

- **The library** (8.1): a spike of two IMAP crates against the local
  Dovecot and the quirk fixtures; decision 0009 picks `imap-codec` and
  `imap-next`.
- **A fake IMAP server** (8.1a, 8.7): a port of Thunderbird's `Imapd.sys.mjs`
  into `mrv-testkit`, with its extensions (IDLE, MOVE, UIDPLUS, CONDSTORE,
  QRESYNC, LIST-EXTENDED, Gmail's), server profiles (Cyrus, UW, Dovecot,
  Zimbra, Exchange, Gmail) and fault injection, so every quirk test runs
  without Docker.
- **Connections** (8.2, 8.3): connect, STARTTLS, the capability list, the
  login order from `ChooseAuthMethod`, the session setup, COMPRESS after the
  login, Thunderbird's inactivity timeouts, and a pool that keeps one
  connection for INBOX and expires idle ones after 29 minutes.
- **Folders** (8.4, 8.5): namespaces, LIST per namespace with LSUB-only names
  kept as `\Noselect`, modified UTF-7 and UTF8=ACCEPT, the Zimbra and Gmail
  rules, and the special-use flags from attributes with a name fallback.
- **Reconciliation** (8.6): the server is the source of truth (decision 0026);
  a pure planner, a writer that keeps client-owned flags and sort order,
  counts from LIST-STATUS or STATUS, and a supervisor with backoff that
  reports online, offline and needs-sign-in.
- **The UI** (8.8): `features/folder-tree/` on real rows, the account menu
  (Refresh folders, Show unsubscribed folders), the status dot, the folder
  pickers in the copies settings, and a message list that says when a
  folder's messages aren't downloaded yet.

![The account menu](images/account-menu.png)

Three real servers run in CI's `integration` job: Dovecot, Stalwart and
GreenMail, each seeded with nested, non-ASCII and unsubscribed folders.

## Not in this phase

- **Messages.** A synced folder shows the server's count and "Messages for
  this folder haven't been downloaded yet" until Phase 9 syncs headers.
- **Folder actions** (create, rename, delete, subscribe) come with Phase 11;
  this phase only mirrors the server.
- **Gmail's `\Important` and `\Flagged` folders** show as plain folders, as
  in Thunderbird.
