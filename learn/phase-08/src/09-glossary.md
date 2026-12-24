# Glossary

**Capability**: a word in the server's `CAPABILITY` reply naming what it
speaks (`IDLE`, `MOVE`, `UTF8=ACCEPT`). The client checks before using one.

**COMPRESS**: RFC 4978, deflate on the whole connection. Started after the
login, as Thunderbird does, so the login itself isn't compressed.

**Connector**: how the pool opens one authenticated connection; the account
connector signs in with the keychain's credential and records the session
facts.

**Fault**: a misbehavior armed on the fake server (a split CRLF, a dropped
connection, a missing UIDNEXT) to test how the client copes.

**Hierarchy delimiter**: the character between a folder and its child
(`/` or `.`), per namespace.

**LIST-STATUS**: RFC 5819, counts returned with the LIST itself instead of
one STATUS per folder.

**MailBackend**: the trait `mrv-sync` talks to a server through; IMAP is its
first implementation.

**Modified UTF-7**: IMAP's old encoding for non-ASCII folder names
(`Caf&AOk-`); replaced by `UTF8=ACCEPT` on servers that have it.

**Namespace**: RFC 2342, a prefix the server reserves for personal, other
users' or shared folders.

**Noselect**: a LIST attribute for a name that groups children but can't be
opened, such as Gmail's `[Gmail]`.

**Pool**: the per-server set of open connections, with Thunderbird's limits:
one kept for INBOX, at most five, idle ones closed after 29 minutes.

**Profile**: a preset of the fake server that behaves like one real server
(Cyrus, UW, Dovecot, Zimbra, Exchange, Gmail).

**Reconcile**: making the local folder list equal to the server's: insert,
update, delete, as Panorama's `Reconcile` does.

**Remote path**: the server's name for a mailbox, the key folders match on.

**Session facts**: what one login learned (capabilities, namespaces, the
delimiter, the server ID) and the next command needs.

**Special use**: RFC 6154 attributes (`\Sent`, `\Trash`, `\Junk`, `\Archive`,
`\Drafts`, `\All`) that give a folder its role; names stand in when a server
has none.

**Supervisor**: the task that owns one account's sync, reconnects with
backoff and reports its status.
