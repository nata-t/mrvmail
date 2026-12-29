# Glossary

Terms from every phase, merged here when a phase is finished. Each phase site
has its own glossary page too.

## Phase 1

**Anchor**: a `// ANCHOR: name` … `// ANCHOR_END: name` pair in source code that
a learning-site page pulls in with mdBook's `#include` directive, naming the
file and the anchor.

**Bindings**: `bindings.ts`, the TypeScript generated from the Rust commands by
tauri-specta. Never edited by hand.

**Core**: the `mrv-core` facade. The one entry point for everything mail; it
knows nothing about Tauri.

**CoreEvent**: a notice from the core that something changed. Phase 1 has
`Started`.

**Data folder**: where the database, blobs and logs live. Tauri's app data
folder, or `MRV_DATA_DIR`.

**Feature**: a folder under `apps/desktop/src/features/` in the standard layout.
Other code reaches it only through its `index.ts`.

**Migration**: a numbered SQL file (`PPNN_<name>.sql`) that moves the schema
forward. Never edited once committed.

**Panorama**: Thunderbird's new single-database design, the model for ours.

**Transport**: the interface the UI uses to reach the core. `TauriTransport`
in the app, `MockTransport` in the browser and in tests.

**WAL**: SQLite's write-ahead log mode, which lets readers and the writer work
at the same time.

## Phase 2

**Accepted difference**: a way a built part knowingly differs from its
reference, with the reason, recorded per surface in `catalog.md`.

**Baseline**: a stored screenshot the visual tests compare against. Rewritten
only on purpose, with `just e2e-visual --update-snapshots`.

**Bridge**: `shadcn-bridge.css`, which maps shadcn's variable names
(`--primary`, `--muted-foreground`, …) onto our role tokens.

**Density**: `data-density` (compact, normal, relaxed), which changes row
heights and spacing tokens, as Thunderbird's UI density does.

**design-ref line**: the first line of every UI `.tsx`, naming the surfaces and
references it was built from. Lint fails without it.

**Difference mode**: the overlay mode that blends the reference with the live
UI so matching pixels turn black and differences glow.

**Forced state**: hover or focus held on with `.force-hover` or `.force-focus`,
so the preview and the baselines can show them without a pointer.

**Missing reference**: a surface or state with no capture to compare with. The
nearest reference is used and the gap is marked `missing-reference`.

**Moment**: a named situation an illustration is drawn for (`inbox-zero`,
`sync-error`, …), mapped to a Club drawing in `illustration-uses.ts`.

**Primitive token**: a raw value sampled from a reference
(`--stone-600: #706f6c`). Components never use these directly.

**Role token**: a value with a meaning (`--text-muted`), defined for light and
dark from primitive tokens. Components use only these.

**Surface**: a named piece of the UI (`list-header`, `inbox-row`, …), listed in
`12-design-surfaces.md`. References, catalogue entries and `design-ref` lines
all name surfaces.

**Usage map**: `design/references/usage-map.md`, rows U1 to U22 saying which
library entries serve which surfaces, and what to take from each.

## Phase 3

**Command**: something the app can do, with an id, a title and a group, plus
`run` and an optional `isEnabled`. Keys, the palette and the shortcut sheet
all go through commands.

**Context** (shortcuts): where a shortcut works: `global`, the active tab's
type (`mail`, `message`), or the focused part (`list`, `tree`).

**Demo source**: the in-memory mailbox (2 accounts, 14 folders, 2,000
messages) that answers the view contract until Phase 4.

**Handler slot**: a place a mounted component puts its handler so a command can
reach React state, such as the visible list's selection. A hidden tab's list
never answers.

**Invalidation rule**: a feature's statement of which queries an event makes
stale, registered in its `*.queries.ts`.

**Keymap**: the list of key bindings a new profile starts with, each naming the
Thunderbird key it copies.

**Opener**: the tab a tab was opened from. Closing a tab goes back to its
opener when it can, as in Thunderbird.

**Session**: the saved tabs (`ui.tabs`): each tab's type and state, and which
one was selected. A session that can't be read falls back to one mail tab.

**Setting**: a JSON value in the core's `settings` table, under a scope (`app`
or an account) and a key such as `ui.theme`.

**Tab type**: a `TabTypeDefinition`: how a kind of tab renders, titles itself,
saves and restores its state, and how many may be open.

**View contract**: `ViewSpec`, `ViewOptions` and windows of `ViewRow`s, the
shape in which the core hands the list its rows.

## Phase 4

**Backoff**: how long a failed job waits before it is tried again: 2, 4, 8…
seconds, doubling with each attempt, so a broken import doesn't spin.

**Blob**: one raw message stored as a file named by its content hash. Two
identical messages share one blob.

**Budget**: a performance limit with an ID (B1–B17), measured on the benchmark
corpus and recorded in `bench/baseline.json`.

**Claim**: a worker taking the next queued job in one write, so no two workers
run the same job.

**Container** (threading): JWZ's node for one Message-ID. It holds a message,
or nothing if the message was only referenced: a placeholder.

**Corpus**: the generated benchmark mailbox. The same seed writes the same
bytes on every machine.

**Frame sampler**: the perf page's timer of the gaps between
`requestAnimationFrame` callbacks. It stands in for the long-animation-frame
API WebKitGTK lacks.

**Ingest**: turning raw messages into stored ones: parse on many threads,
write blobs, then commit rows and threads in one transaction per chunk.

**JWZ**: Jamie Zawinski's threading algorithm, which links messages through
`References` and `In-Reply-To`. Thunderbird and mrvmail follow it.

**Live view**: an open, ordered list of rows the core keeps for the UI: a
filter, a sort, threading or groups, and the keys in order.

**Local Folders**: the account that holds imported and local-only mail, as in
Thunderbird. It always exists.

**Mbox**: one file holding many messages, each starting with a `From ` line;
`>From` in a body is unescaped on reading.

**Prefix** (live views): the first 200 keys a date-sorted folder view opens
with, before its full order is built in the background.

**Read pool**: the read-only database connections that serve views and
queries while the writer writes.

**Row key**: one entry in a view's order: a message, a thread or a group
heading.

**`.sbd`**: the folder Thunderbird keeps a folder's subfolders in, beside its
mbox file.

**Window**: a slice of a view's rows by position, such as rows 5,000 to 5,099.
The list fetches windows of 100.

**Writer actor**: the one thread that owns the database's write connection.
Every write is queued to it and runs in order.

**Attribution line**: the "On Tuesday, Ana wrote:" line a mail program puts
above the message it quotes.

**`cid:` URL**: how an HTML body points at an image carried in the same
message, by its `Content-ID` (RFC 2392).

**CSP (Content Security Policy)**: the rules a page's response carries about
what it may load and run. Each body gets its own.

**format=flowed**: plain text whose soft line breaks may be rewrapped
(RFC 3676).

**Opaque origin**: the origin a sandboxed frame without `allow-same-origin`
gets; it shares nothing with the app.

**Part number**: a MIME part's address in the tree, such as `1.2` or `2$.1`,
as jsmime numbers them.

**Quoted history**: the copy of earlier messages a reply carries under its
own text.

**Remote content**: anything a message would load from the web (images,
fonts, styles), which tells the sender you read it.

## Phase 5

**Attribution line**: the "On Tuesday, Ana wrote:" line a mail program puts
above the message it quotes.

**`cid:` URL**: how an HTML body points at an image carried in the same
message, by its `Content-ID` (RFC 2392).

**CSP (Content Security Policy)**: the rules a page's response carries about
what it may load and run. Each body gets its own.

**format=flowed**: plain text whose soft line breaks may be rewrapped
(RFC 3676).

**Opaque origin**: the origin a sandboxed frame without `allow-same-origin`
gets; it shares nothing with the app.

**Part number**: a MIME part's address in the tree, such as `1.2` or `2$.1`,
as jsmime numbers them.

**Quoted history**: the copy of earlier messages a reply carries under its
own text.

**Remote content**: anything a message would load from the web (images,
fonts, styles), which tells the sender you read it.

## Phase 6

**Autoconfig**: an XML file (`config-v1.1.xml`) listing a provider's servers,
served by the provider or by Thunderbird's ISPDB.

**CRAM-MD5**: a SASL mechanism that proves the password with an HMAC of a
server challenge, so the password never crosses the wire.

**Credential ref**: the name of a keychain entry
(`imap://user@host:993`), the only trace of a password in the database.

**ISPDB**: Thunderbird's public database of provider configs at
`live.thunderbird.net/autoconfig/v1.1/`.

**MX record**: the DNS record naming a domain's mail server; its provider may
publish the config the domain itself doesn't.

**Pinning**: trusting one certificate, by its SHA-256 fingerprint, for one
server, instead of trusting its issuer.

**SASL**: the framework IMAP and SMTP use to sign in (PLAIN, LOGIN,
CRAM-MD5, XOAUTH2 and OAUTHBEARER).

**Secret Service**: the D-Bus keychain API that GNOME Keyring and KWallet
offer.

**STARTTLS**: a connection that starts in plain text and is upgraded to TLS,
as opposed to SSL/TLS from the first byte.

## Phase 7

**Access token**: a short-lived bearer token (about an hour) that logs in to
IMAP and SMTP.

**Grant**: what a sign-in leaves behind: a refresh token and the scope it
covers.

**Issuer**: an authorization server (`accounts.google.com`).

**Loopback redirect**: the provider sends the browser back to a one-shot web
server on `127.0.0.1`, where the app reads the code (RFC 8252).

**OAUTHBEARER**: the standard SASL mechanism for a bearer token (RFC 7628).

**PKCE**: a secret verifier whose hash goes with the sign-in, so a stolen code
is useless without it (RFC 7636).

**Refresh token**: a long-lived token in the keychain that gets new access
tokens without the browser.

**Scope**: what a token may be used for (`https://mail.google.com/`).

**State**: a random value the redirect must echo, tying it to this sign-in.

**XOAUTH2**: Google's pre-standard SASL mechanism for a bearer token.

## Phase 8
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

## Phase 9

**UID**: a message's number inside one folder, stable while the folder's UIDVALIDITY stays the same (RFC 9051 §2.3.1.1).

**UIDVALIDITY**: a folder's generation number; when it changes, every stored UID is meaningless and the folder is synced again (9.6).

**UIDNEXT**: the UID the next new message will get; a cheap "anything new?" check.

**MODSEQ / HIGHESTMODSEQ**: a per-message change counter and the folder's highest one (RFC 7162, CONDSTORE); "what changed since n" questions use it.

**CONDSTORE**: the extension that adds MODSEQ, `CHANGEDSINCE` fetches and `UNCHANGEDSINCE` stores.

**QRESYNC**: the extension that lets one `SELECT` replay every expunge (`VANISHED`) and flag change since a MODSEQ.

**VANISHED (EARLIER)**: the UIDs expunged since the MODSEQ a QRESYNC `SELECT` named.

**Sequence set**: the wire form of a set of numbers, `1:5,8,10:12`; a `UidSet` prints to one and parses from one.

**Initial sync**: the first fetch of a folder's headers, newest first, in adaptive batches.

**Strategy**: which incremental path a sync takes: QRESYNC, CONDSTORE or plain IMAP (decision 0027).

**Header-only message**: `body_state = 1`, a row with no blob; the body is fetched when opened (9.7) or by the prefetch job (9.8).

**Snippet**: the first 200 characters of a body shown in the list; for header-only messages it comes from a preview fetch (9.2.6).

**Adaptive size**: a request size that grows while requests are fast and full and falls back when they drag (`AdjustChunkSize`).

**Sync progress**: the "Syncing Inbox — 12,400 of 50,000" event.
