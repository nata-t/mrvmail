# Phase 8: IMAP connection and folder sync

> Part C: Accounts and sync · Previous: [Phase 7](phase-07-oauth2.md) · Next: [Phase 9](phase-09-imap-message-sync.md)

## Goal and visible result

**Goal:** Build `mrv-imap`: TLS and STARTTLS connections, capabilities, ID,
ENABLE, COMPRESS, a per-server connection pool, namespaces, LIST and special-use
detection. Start `mrv-sync` with the `MailBackend` trait and an
`AccountSupervisor` that keeps the local folder tree in line with the server.
Build the full fake IMAP server in `mrv-testkit`.

**Visible result:**

1. `just dovecot-up && tools/docker/seed-folders.sh` creates nested folders, a
   folder with a non-ASCII name and an unsubscribed folder on the local Dovecot.
2. `just dev`. Under **alice@mrv.test** in the sidebar, the real folder tree
   appears: Inbox, Drafts, Sent, Archive, Junk and Trash first, each with its own
   icon, then the other folders, nested, with unread counts.
3. Create a folder on the server (`doveadm mailbox create`) and click the
   account's **Refresh folders** menu item. It appears; delete it on the server
   and refresh again, and it goes away.
4. Toggle **Show unsubscribed folders** in the account menu and the unsubscribed
   folder appears or hides.
5. A Gmail account from Phase 7 shows its `[Gmail]` folders with All Mail, Sent,
   Spam and Trash recognized, and Inbox at the top.

## Pre-phase checklist

- [x] Phase 7 is marked done in `plan/README.md`.
- [x] The local Dovecot from Phase 6.5.7 starts with `just dovecot-up`.
- [x] **User decision (made in 8.1.4):** approve decision 0009 (IMAP library) after reading the spike results.
- [x] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 8` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/imap/src/nsImapCore.h` | The capability bits (`kHasCondStoreCapability`, `kHasEnableCapability`, `kHasCompressDeflateCapability`, `kHasListExtendedCapability`, `kHasSpecialUseCapability`, `kHasXListCapability`, `kGmailImapCapability`, `kHasUTF8AcceptCapability`, …) and the `kImap*` mailbox flags | **Copy** the list into `Capabilities` |
| `TB/mailnews/imap/src/nsImapProtocol.cpp` | `Capability`, `ID`, `EnableCondStore`, `EnableUTF8Accept`, `StartCompressDeflate` and `BeginCompressing` (inflate bytes already buffered), `ProcessAfterAuthenticated` (order: NAMESPACE, COMPRESS after login for proxies, ENABLE, ID, UTF8=ACCEPT), `TryToLogon`, `ChooseAuthMethod`, `DiscoverMailboxList`, `GetListSubscribedIsBrokenOnServer` | **Copy** the order and quirks. **Skip** the thread-per-connection model and the URL queue |
| `TB/mailnews/imap/src/nsImapServerResponseParser.cpp` | `mailbox_list` (attribute parsing: `\Noselect`, `\NonExistent` implies `\Noselect`, `\Noinferiors` implies `\HasNoChildren` with LIST-EXTENDED, the special-use names), the Zimbra UID/MODSEQ quirk, CRLF split across reads | **Copy** the quirk handling; parsing itself comes from the library chosen in 8.1 |
| `TB/mailnews/imap/src/nsImapIncomingServer.cpp` | `GetImapConnection` (reuse a connection already in the right mailbox, prefer one not selected, keep the INBOX connection, create while under the limit), `GetMaximumConnectionsNumber` (`max_cached_connections`: 0 → 5, negative → 1), `ConnectionTimeOut` (29 min), `PossibleImapMailbox` and `OnlineFolderDelete` (trailing delimiter), the Gmail localized INBOX comment | **Copy** |
| `TB/mailnews/imap/src/nsImapNamespace.cpp` | `MailboxMatchesNamespace`, `IsRootMailbox`, `nsImapNamespaceList::GetNamespaceForMailbox` (longest prefix; INBOX is personal) | **Copy** |
| `TB/mailnews/imap/src/nsImapMailFolder.cpp` | `SetBoxFlags`: special-use box flags → folder flags; Trash only if no folder has it yet; All Mail → Archive + AllMail; `mLockedFlags` | **Copy** |
| `TB/mailnews/base/public/nsMsgFolderFlags.idl` | Bit values: `Inbox`, `SentMail`, `Drafts`, `Trash`, `Junk`, `Archive`, `AllMail`, `Templates`, `ImapBox`, `ImapNoselect`, `ImapNoinferiors`, `ImapPersonal`, `ImapPublic`, `ImapOtherUser`, `Virtual`, `SpecialUse` | **Copy** (already mirrored in `mrv-types` in Phase 4) |
| `TB/mailnews/base/src/nsMsgDBFolder.cpp` | Default special folder names (Inbox, Drafts, Trash, Sent, Templates, Archives) | **Copy** as name heuristics |
| `TB/mailnews/base/src/FolderUtils.sys.mjs` | `compareFolders` (sort order, then collator), `getFolderIcon` | **Copy** the ordering; icons come from our set |
| `TB/mailnews/db/panorama/src/FolderDatabase.cpp` | `Reconcile` (delete children not in the list except `Virtual`, insert missing ones), `SaveOrdinals`, the NFC TODO | **Copy**, keyed by full remote path |
| `TB/mailnews/db/panorama/test/xpcshell/test_reconcile.js` | Insert, keep and delete cases with a non-ASCII name | **Copy** as a test |
| `TB/mailnews/test/fakeserver/Imapd.sys.mjs` | `ImapDaemon`, `ImapMailbox`, `ImapMessage`, `IMAP_RFC3501_handler` (`_enabledCommands` per state), `mixinExtension`, the `*_extension` objects, `configurations` profiles | **Copy** the design into Rust (8.1a, 8.7) |
| `TB/mailnews/test/fakeserver/Maild.sys.mjs` | Line reading, `startCompression`, STARTTLS switch, transaction logging | **Simplify** into the server loop and the transcript recorder |

**Thunderbird tests to port:** from `TB/mailnews/imap/test/unit/`:
`test_imapStartTLS.js`, `test_starttlsFailure.js`, `test_imapPreAuthUntaggedIgnored.js`,
`test_imapPasswordFailure.js`, `test_imapCramMD5NoChallenge.js`,
`test_imapAuthStaleChallenge.js`, `test_imapID.js`, `test_imapIDNoParenGroup.js`,
`test_imapCompress.js`, `test_imapNamespaceComma.js`,
`test_imapNamespaceRootMailbox.js`, `test_listSubscribed.js`, `test_lsub.js`,
`test_ignoreSubscription.js`, `test_imapMailboxNameRoundTrip.js`,
`test_imapTrashDiscovery.js`, `test_folderNamesImap.js`, `test_mailboxes.js`,
`test_imapDeleteFolderDotDelimiter.js`, `test_dontStatNoSelect.js`,
`test_imapLongLine.js`, `test_imapHugeFetchIndex.js`, `test_imapOutOfStepResponse.js`;
and `TB/mailnews/db/panorama/test/xpcshell/test_reconcile.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `folder-tree` | 8.8.2, 8.8.3 | Nesting, expand/collapse, special-folder icons |
| `sidebar`, `sidebar-section`, `sidebar-item` | 8.8.2–8.8.4 | Account section header, folder rows, counts, selected and hover |
| `dropdown-menu` | 8.8.4 | Account menu: Refresh folders, Show unsubscribed folders |
| `empty-state` | 8.8.3 | A folder whose messages aren't downloaded yet |
| `sync-status` | 8.8.5 | Minimal online, offline and needs-sign-in indicator |
| `settings-row` | 8.8.6 | Folder pickers in the copies settings |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 8` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/0801_folder_remote_path.sql`:

```sql
-- One local folder per server mailbox. UNIQUE(account_id, parent_id, name) from 0401
-- doesn't cover top-level folders, because SQLite treats NULL parent_ids as distinct.
CREATE UNIQUE INDEX folders_remote_path ON folders(account_id, remote_path) WHERE remote_path IS NOT NULL;
```

No new tables. Per-folder IMAP data goes in `folder_properties`: `imap.subscribed`
(0/1), `imap.attributes` (raw LIST attributes, space-separated). Per-account data
goes in `settings` scope `account:<id>`: `imap.server_id` (the ID response, for
quirks), `imap.namespaces` (JSON), `imap.use_compress` (true), `imap.use_condstore`
(true).

## Sub-phases and steps

### 8.1 IMAP library spike and decision

**Outcome:** Decision 0009 names the IMAP library, backed by measured extension
coverage, quirk tests and maintenance data.

- [x] **8.1.1 Build two spike clients.** `spikes/imap-compare/` (listed in the
  root `Cargo.toml` `exclude`): `bin/next.rs` uses `imap-codec` + `imap-next`
  (sans-IO), `bin/async.rs` uses `async-imap`. Each connects to the local Dovecot
  over TLS, logs in, runs `CAPABILITY`, `ENABLE QRESYNC`, `SELECT INBOX (QRESYNC (…))`,
  `UID FETCH 1:* (FLAGS) (CHANGEDSINCE 1)`, `IDLE` for 5 s, and `COMPRESS DEFLATE`.
  **Check:** `cargo run --manifest-path spikes/imap-compare/Cargo.toml --bin next` and `--bin async` both finish.
- [x] **8.1.2 Fill the coverage table** in the draft decision: for each library,
  supported / partial / missing for CONDSTORE and QRESYNC (`HIGHESTMODSEQ`,
  `MODSEQ` fetch item, `CHANGEDSINCE`, `VANISHED (EARLIER)`, SELECT parameters),
  IDLE, MOVE, UIDPLUS (`APPENDUID`, `COPYUID`), ENABLE, ID, NAMESPACE,
  LIST-EXTENDED and SPECIAL-USE (`RETURN (SUBSCRIBED SPECIAL-USE)`), XLIST,
  COMPRESS=DEFLATE, literals (synchronizing, LITERAL+, `literal8` for BINARY),
  UTF8=ACCEPT, SASL-IR, BINARY. Note how a missing item would be added.
  **Check:** every cell is filled with a source link or a spike result.
- [x] **8.1.3 Run the quirk fixtures** through both parsers: a response split in
  the middle of CRLF and of a literal, Zimbra's `UID 5MODSEQ (7)` without a space,
  an untagged `ID NIL` (`test_imapIDNoParenGroup.js`), a FETCH with a huge
  sequence number (`test_imapHugeFetchIndex.js`), a 100 kB line
  (`test_imapLongLine.js`). Also rate testability (can we drive it with byte
  fixtures, and can the same codec parse commands for the fake server?) and
  maintenance (releases in the last year, open issues, MSRV, license).
  **Check:** results recorded in the draft decision.
- [x] **8.1.4 Write decision 0009** (`plan/decisions/0009-imap-library.md`) and
  get the user's approval. Delete `spikes/imap-compare/` in the same commit.
  **Check:** the decision is Accepted.
- [x] **8.1.5 Commit.** `docs(decisions): choose the imap library (0009)`.

### 8.1a Fake IMAP server core

Added sub-phase: 8.2 to 8.6 need a full fake server to test against, so its core
moves ahead of 8.7. 8.7 still adds profiles, fault injection and the remaining
extensions.

**Outcome:** The Phase 6 auth-only `fake_imap` becomes a working IMAP4rev1 server
with mailboxes, messages and an extension mechanism.

- [x] **8.1a.1 Add the mailbox model.** `crates/mrv-testkit/src/fake_imap/model/`:
  `daemon.rs` (`FakeDaemon { mailboxes: BTreeMap<String, FakeMailbox>, delimiter, namespaces }`),
  `mailbox.rs` (`FakeMailbox { name, attributes, subscribed, uid_validity, uid_next, highest_modseq, messages }`),
  `message.rs` (`FakeMessage { uid, flags, internal_date, raw, modseq }`), from
  `ImapDaemon`, `ImapMailbox`, `ImapMessage`. **Check:** `cargo nextest run -p mrv-testkit fake_imap::model`.
- [x] **8.1a.2a Move the server onto the codec.** `fake_imap/handler/`:
  `reader.rs` reads commands with `imap_codec::CommandCodec`, answering its
  `LiteralFound` with a `+` continuation for synchronizing literals;
  `session.rs` runs them and writes response lines as text, so the fault
  injection of 8.7.3 can change any byte;
  `state.rs` lists the commands allowed per state (not authenticated,
  authenticated, selected; LOGOUT closes), as `_enabledCommands` does. The Phase 6
  commands (CAPABILITY, STARTTLS, LOGIN, AUTHENTICATE, NOOP, LOGOUT) move onto
  it unchanged, and `fake_imap_tests.rs` keeps passing.
  **Check:** `cargo nextest run -p mrv-testkit fake_imap`.
- [x] **8.1a.2b Add the mailbox commands.** `handler/mailbox_cmds.rs`: SELECT
  and EXAMINE (FLAGS, EXISTS, RECENT, `[UIDVALIDITY]`, `[UIDNEXT]`,
  `[UNSEEN]`, `[PERMANENTFLAGS]`, `[READ-WRITE]`/`[READ-ONLY]`), CREATE,
  DELETE, RENAME, SUBSCRIBE, UNSUBSCRIBE, LIST and LSUB (`*` and `%`, the
  `LIST "" ""` delimiter query, names in modified UTF-7), STATUS. LSUB
  replies carry no attributes, as in `Imapd.sys.mjs`.
  **Check:** `cargo nextest run -p mrv-testkit fake_imap::handler`.
- [x] **8.1a.2c Add the message commands.** `handler/message_cmds.rs` and
  `handler/fetch.rs`: FETCH with UID, FLAGS, INTERNALDATE, RFC822.SIZE,
  BODY[…] and BODY.PEEK[…] (partial `<n.m>` too; a non-PEEK fetch sets
  `\Seen`); STORE (`+FLAGS`, `-FLAGS`, `FLAGS`, `.SILENT`); SEARCH (ALL,
  UID, SEEN/UNSEEN, DELETED, HEADER, SINCE/BEFORE); EXPUNGE; CLOSE; APPEND;
  COPY; the UID prefix. **Check:** `cargo nextest run -p mrv-testkit fake_imap::handler`.
- [x] **8.1a.2d Add ENVELOPE and BODYSTRUCTURE.** `handler/structure.rs`
  builds both from the raw message with `mail-parser`, including multipart
  and `message/rfc822` parts (`_FETCH_BODYSTRUCTURE`, RFC 3501 §7.4.2).
  **Check:** `cargo nextest run -p mrv-testkit fake_imap::handler`.
- [x] **8.1a.3 Add extensions and the transcript.** `fake_imap/extensions/mod.rs`:
  `#[async_trait] trait ImapExtension { fn capabilities(&self) -> Vec<String>; async fn handle(&self, cmd: &Command, ctx: &mut SessionCtx) -> io::Result<Option<Flow>>; }`
  (async, because COMPRESS, IDLE and SASL read and write the connection) and
  `FakeImap::default().extension(…)` (`mixinExtension`). Move the
  Phase 7 OAuth code into `extensions/oauth2.rs`. `fake_imap/transcript.rs`:
  records every `C:` and `S:` line; `TranscriptGuard` prints it when the test
  panics. **Check:** `cargo nextest run -p mrv-testkit fake_imap::extensions`.
- [x] **8.1a.4 Commit.** `test(testkit): grow the fake imap server into a full imap4rev1 server`.

### 8.2 Connection, TLS and capabilities

**Outcome:** `ImapConnection` connects, secures, authenticates and sets up a
session the way Thunderbird does.

- [x] **8.2.1 Create `crates/mrv-imap` and connect.** Layout from 03-repo-layout.
  `connection/connect.rs`: `ImapConnection::connect(&impl Dialer, &Endpoint, TlsPolicy) -> Result<ImapConnection, ImapError>`
  (the `Dialer` lets tests route names to fake servers), driven by
  `connection/driver.rs` over `connection/transport.rs`; `connection/command.rs`
  runs one command (`execute`, `execute_ok`, `Completed`)
  with TLS and STARTTLS from `mrv-net` (STARTTLS required but not offered fails,
  `test_imapStartTLS.js`, `test_starttlsFailure.js`); greeting `OK`, `PREAUTH` or
  `BYE`; untagged data that doesn't apply before login is ignored
  (`test_imapPreAuthUntaggedIgnored.js`). `error.rs`: `ImapError::{Network, Tls, StartTlsUnavailable, No { text }, Bad { text }, Bye, Auth, Protocol, Timeout}`.
  **Check:** `cargo nextest run -p mrv-imap connect`.
- [x] **8.2.2 Add capabilities.** `connection/capabilities.rs`: `Capabilities`
  (bitflags) for IMAP4rev1, IMAP4rev2, STARTTLS, LOGINDISABLED, the `AUTH=` set,
  SASL-IR, ID, NAMESPACE, ENABLE, CONDSTORE, QRESYNC, IDLE, MOVE, UIDPLUS,
  LIST-EXTENDED, LIST-STATUS, SPECIAL-USE, XLIST, X-GM-EXT-1, COMPRESS=DEFLATE,
  UTF8=ACCEPT, LITERAL+, LITERAL-, BINARY, CHILDREN, QUOTA, ACL (`nsImapCore.h`).
  Read from `CAPABILITY` and `[CAPABILITY …]` codes; refresh after STARTTLS and
  after login. **Check:** `cargo nextest run -p mrv-imap capabilities`.
- [x] **8.2.3 Authenticate.** `auth/login.rs`: `ImapConnection::authenticate(&Login { username, auth, credential })`
  uses `mrv_net::sasl::mechanisms_for` in `ChooseAuthMethod` order, skipping
  failed mechanisms; OAuth tokens come through the `AccessTokens` trait
  (`auth/credential.rs`), which 8.6.5 implements on the Phase 7 `TokenManager`
  so `mrv-imap` never depends on the store, with recovery step 1 (one fresh
  token). `connection/rectify.rs` (pulled forward from 8.7.4) rewrites the
  lines the codec can't read: a status with no text, Zimbra's `UID 5MODSEQ`,
  `XLIST`, a bare `* ID`. Port `test_imapCramMD5NoChallenge.js`, `test_imapAuthStaleChallenge.js`
  and the wrong-password case of `test_imapPasswordFailure.js`.
  **Check:** `cargo nextest run -p mrv-imap auth`.
- [x] **8.2.4a Set up the session.** `connection/session_setup.rs`:
  `ImapConnection::after_authenticated(&AccountImapSettings) -> SessionInfo` in
  `ProcessAfterAuthenticated` order: NAMESPACE (kept raw for 8.4.1), then the
  place for COMPRESS (8.2.4b), `ENABLE QRESYNC CONDSTORE UTF8=ACCEPT` (only
  what is advertised; `imap.use_condstore` turns the first two off),
  `ID ("name" "mrvmail" "version" "<ver>")` (RFC 2971), its reply kept as
  written for `imap.server_id`. A refusal of any of them is logged, not fatal.
  Add fake extensions `id.rs`, `enable.rs` and `advertise.rs` (capability
  names only). Port `test_imapID.js`, `test_imapIDNoParenGroup.js`.
  **TB study note:**
  Thunderbird sends `ENABLE CONDSTORE` and `ENABLE UTF8=ACCEPT` as two
  commands with ID between them, and its `use_condstore` defaults to false.
  One combined ENABLE with CONDSTORE and QRESYNC on is a deliberate departure
  for Phase 9's QRESYNC sync; write it down in the walkthrough. NAMESPACE runs
  before UTF8=ACCEPT, so namespace prefixes are decoded as modified UTF-7.
  Dovecot sends the first DEFLATE bytes in the same packet as the `OK` to
  COMPRESS. **Check:** `cargo nextest run -p mrv-imap session_setup`.
- [x] **8.2.4b Add COMPRESS.** COMPRESS DEFLATE (RFC 4978) when advertised and
  `imap.use_compress`, right after NAMESPACE: raw DEFLATE both ways with a
  sync flush on every write, and the bytes already read after the `OK`
  inflated first, as `BeginCompressing` does for Dovecot. The driver hands
  the client one line or literal at a time so those bytes are still raw.
  Fake extension `compress.rs`, which sends its first DEFLATE block with the
  `OK` as Dovecot does. Port `test_imapCompress.js`, and run the whole setup
  against the local Dovecot in `crates/mrv-imap/tests/real_dovecot_session.rs`.
  **Check:** `cargo nextest run -p mrv-imap compress`.
- [x] **8.2.5 Add timeouts.** `connection/timeouts.rs`: inactivity limits
  (time since the last byte read or written), as `nsImapProtocol.cpp` sets
  them on the socket: 160 s to connect, 100 s per command
  (`mailnews.tcptimeout`), 20 s for APPEND (`gAppendTimeout`, a fifth of it,
  because APPEND should answer at once), `max(100, count / 40)` s for a COPY
  or MOVE of more than 2400 messages. Also a dropped connection when a tagged
  reply doesn't match the command in flight (`test_imapOutOfStepResponse.js`);
  a timeout drops it too. Tests pause the clock once the session is up (a
  paused clock jumps ahead while sockets wait).
  **Check:** `cargo nextest run -p mrv-imap timeouts` with paused time.
- [x] **8.2.6 Commit.** `feat(imap): connect, authenticate and set up sessions`.

### 8.3 Connection pool

**Outcome:** Each account opens a bounded number of connections and reuses them
by Thunderbird's rules.

- [x] **8.3.1 Add the pool.** `connection/pool.rs`: `ImapPool::new(impl Connector, limit)`
  and `ImapPool::checkout(Purpose) -> PooledConn` where `Purpose::{Mailbox(name), AnyAuthenticated}`;
  `Connector` opens a signed-in connection (8.6.5 implements it). Order from
  `GetImapConnection` (`connection/pool_state.rs`): a free connection already
  selected on that mailbox; wait if a busy one is; open a new one while under
  the limit (for a mailbox even when a free one exists, so the other stays
  selected); else a free one, preferring no selected mailbox; else wait in a
  FIFO queue, handed the connection directly. When the limit is above 1, the
  INBOX connection is kept for INBOX (for IDLE in Phase 10). A broken
  connection is never given back. **Check:** `cargo nextest run -p mrv-imap pool`.
- [x] **8.3.2 Set the limits.** `connection/pool_limits.rs` (`PoolLimits::from_setting`, passed to `ImapPool::new`): limit from
  `imap.max_connections` (0 → 5, negative → 1, as `GetMaximumConnectionsNumber`);
  Gmail (`X-GM-EXT-1`) defaults to 10, below Google's limit of about 15 per
  account shared with other clients. Drop connections idle for 29 minutes
  (`ConnectionTimeOut`) and send `NOOP` before reusing one idle for over 5
  minutes. **TB study note:** the Gmail default of 10 (an answered user
  decision) and the NOOP before reuse are mrvmail additions; Thunderbird uses
  5 for every server and only drops connections after 29 minutes.
  **Check:** `cargo nextest run -p mrv-imap pool_limits` with paused time.
- [x] **8.3.3 Commit.** `feat(imap): add a per-server connection pool`.

### 8.4 Namespaces and LIST

**Outcome:** The client lists every mailbox under every namespace, with
subscription state, decoded names and the right delimiter.

- [x] **8.4.1 Parse namespaces.** `folders/namespace.rs`: parse the NAMESPACE
  response (RFC 2342) into `NamespaceList`; `for_mailbox(name)` returns the
  longest matching prefix, INBOX maps to personal, and a namespace's root mailbox
  matches too (`GetNamespaceForMailbox`, `IsRootMailbox`). Without NAMESPACE, use
  personal `""` and the delimiter from `LIST "" ""`. `SessionInfo::namespaces`
  carries the parsed list; prefixes are decoded as modified UTF-7
  (`folders/mutf7.rs`). Fake extension `namespace.rs`.
  Port `test_imapNamespaceComma.js`, `test_imapNamespaceRootMailbox.js`.
  **Check:** `cargo nextest run -p mrv-imap namespace`.
- [x] **8.4.2 List mailboxes.** `folders/list.rs`: `ImapConnection::list_mailboxes(&ListPlan) -> Vec<RemoteMailbox>`.
  Per namespace, `<prefix>*` with LIST-EXTENDED as
  `LIST "" "<prefix>*" RETURN (SUBSCRIBED SPECIAL-USE)` (SPECIAL-USE only when
  advertised), except on servers where `GetListSubscribedIsBrokenOnServer` is
  true (Zimbra before 7.2.3, and 8.0.0 to 8.0.2, read from `imap.server_id`;
  `folders/zimbra.rs`), which get a plain LIST; `XLIST` only when XLIST is
  advertised and SPECIAL-USE isn't; plain LIST otherwise. Then `LSUB` on the
  same pattern: it marks subscriptions without LIST-EXTENDED, and a
  subscribed name LIST didn't report becomes a `\NonExistent` `\Noselect`
  entry, as Thunderbird keeps it (`test_listSubscribed.js`, `test_lsub.js`).
  Then `LIST "" INBOX` on its own (`DiscoverMailboxList`). Each name once,
  in server order. These forms go out through `ImapConnection::execute_raw`,
  since `imap-types` has no `RETURN` options (decision 0009).
  `ImapConnection::hierarchy_delimiter` asks `LIST "" ""` for servers without
  NAMESPACE. Decode modified UTF-7 (RFC 3501 §5.1.3) unless UTF8=ACCEPT
  is on; keep the raw name for commands; drop a trailing delimiter
  (`PossibleImapMailbox`). Fake extension `list_extended.rs`, through a new
  `ImapExtension::handle_unparsed` hook for lines the codec can't parse. Port
  `test_listSubscribed.js`, `test_lsub.js`, `test_ignoreSubscription.js`,
  `test_imapMailboxNameRoundTrip.js`. Special-use attributes are read from
  every LIST, LSUB and XLIST reply, advertised or not.
  **Check:** `cargo nextest run -p mrv-imap list`.
- [x] **8.4.3 Build the tree.** `folders/tree.rs`:
  `build_folder_tree(Vec<RemoteMailbox>, &NamespaceList) -> Vec<RemoteFolder>` (`RemoteFolder` in `mrv-types`, pulled forward from 8.6.1)
  splits names on the delimiter, adds missing parents as `\Noselect`, treats
  `\NonExistent` as `\Noselect`, and names INBOX `INBOX` whatever its case.
  **Check:** `cargo nextest run -p mrv-imap folders::tree`.
- [x] **8.4.4 Commit.** `feat(imap): list mailboxes across namespaces`.

### 8.5 Special-use folders

**Outcome:** Inbox, Drafts, Sent, Archive, Junk, Trash and All Mail are found by
SPECIAL-USE, XLIST or name, and mapped to Thunderbird's folder flag bits.

- [x] **8.5.1 Map attributes to flags.** `folders/special_use.rs`:
  `folder_flags_for(&RemoteMailbox, NamespaceKind) -> FolderFlags`: `\Inbox` →
  Inbox, `\Drafts` → Drafts, `\Sent` → SentMail, `\Trash` → Trash, `\Junk` and
  `\Spam` → Junk, `\Archive` → Archive, `\All` and `\AllMail` → Archive | AllMail,
  `\Noselect` → ImapNoselect, `\Noinferiors` → ImapNoinferiors, always Mail |
  ImapBox, and ImapPersonal, ImapPublic or ImapOtherUser by namespace
  (`mailbox_list`, `SetBoxFlags`). Fake extension `special_use.rs`.
  **Check:** `cargo nextest run -p mrv-imap special_use`.
- [x] **8.5.2 Fall back to names.** `folders/special_names.rs`:
  `assign_special_roles(&mut [RemoteFolder], &NamespaceList, &RoleChoices)`: for
  each role with no attribute match, look at top-level mailboxes (inside the
  personal prefix) case-insensitively: `Drafts`; `Sent`, `Sent Items`, `Sent Messages`; `Trash`,
  `Deleted Items`, `Deleted Messages`; `Junk`, `Spam`, `Junk E-mail`; `Archive`,
  `Archives`; `Templates` (`nsMsgDBFolder.cpp` defaults), one folder per role
  found by name. Roles from attributes stay as the server gave them, except
  Trash, which goes to the first folder only (`SetBoxFlags`; Archives and All
  Mail both keep Archive in `test_folderNamesImap.js`). Folders chosen in the
  identity's copies settings (`RoleChoices`) win. `folders/trash.rs`:
  `ImapConnection::ensure_trash`. **TB study note:** Thunderbird only matches Inbox and Trash (the
  `trash_folder_name` pref) by name; the other names come from the display
  aliases in `GetLocalizedNameInternal`, so this list is an mrvmail extension.
  When no folder has the Trash role and the account deletes by moving to
  Trash, create `Trash` in the personal namespace and subscribe it, as
  Thunderbird does (decision 0090; `test_imapTrashDiscovery.js` expects one
  CREATE on the first discovery and none on the second).
  Port `test_imapTrashDiscovery.js`, `test_folderNamesImap.js`.
  **Check:** `cargo nextest run -p mrv-imap special_names`.
- [x] **8.5.3 Keep Gmail's INBOX selectable.** A mailbox with `\Inbox` under a
  localized name keeps `remote_path = "INBOX"` for SELECT
  (`nsImapIncomingServer.cpp`), set in `RemoteMailbox::from_reply`. Phase 19
  does the rest of Gmail; this step only keeps Gmail working. Tested against
  an XLIST-only Gmail built from the fake's `Xlist` extension (pulled forward
  from 8.7.1) until 8.7.2 adds the Gmail profile.
  **Check:** `cargo nextest run -p mrv-imap gmail_inbox` with the Gmail profile.
- [x] **8.5.4 Commit.** `feat(imap): detect special-use folders`.

### 8.6 Folder reconciliation

**Outcome:** `mrv-sync` exists, and each account's supervisor keeps the local
`folders` table equal to the server's folder list.

- [x] **8.6.1 Create `crates/mrv-sync` with `MailBackend`.**
  `src/backend/mail_backend.rs`: `#[async_trait] pub trait MailBackend: Send + Sync { async fn list_folders(&self) -> Result<Vec<RemoteFolder>, BackendError>; async fn folder_status(&self, path: &str) -> Result<FolderStatus, BackendError>; }`
  (Phase 9 adds the message methods). `src/imap_backend/imap_backend.rs`:
  `ImapBackend` on top of `ImapPool`. `RemoteFolder { remote_path, name, parent_path, delimiter, flags, subscribed }`
  is defined in `mrv-types`. (Plan change: 02-architecture created `mrv-sync` in
  Phase 9.) **Check:** `cargo nextest run -p mrv-sync backend`.
- [x] **8.6.2 Plan the reconcile.** `src/folder_sync/reconcile.rs`:
  `plan_reconcile(local: &[LocalFolder], remote: &[RemoteFolder]) -> ReconcilePlan { inserts, updates, deletes }`,
  keyed by NFC-normalized `remote_path`. Never delete `Virtual` or local-only
  (`remote_path IS NULL`) folders; update flags, subscription, delimiter and
  parent; keep user-chosen special roles (`mLockedFlags`) (`FolderDatabase::Reconcile`).
  Pure function, run only on a complete listing: a failed or cut-off
  discovery never deletes folders (`test_imapOutOfStepResponse.js`).
  Port `test_reconcile.js`, `test_mailboxes.js`,
  `test_imapDeleteFolderDotDelimiter.js`. Write
  `plan/decisions/0026-folder-reconciliation.md`: the server is the source of
  truth for IMAP folders; a server-side rename shows as delete plus insert until
  Phase 18 matches renames. **Check:** `cargo nextest run -p mrv-sync reconcile`.
- [x] **8.6.3 Apply the plan.** `src/folder_sync/apply.rs`:
  `apply_reconcile(store, account, plan)` in one writer transaction, parents
  before children, deletes last. `sort_order` follows `compareFolders`: Inbox,
  Drafts, Templates, Sent, Archive, Junk, Trash, then names by ICU collation
  (`icu_collator`). Emit `CoreEvent::FolderTreeChanged { account }`.
  **Check:** `cargo nextest run -p mrv-sync folder_sync::apply`.
- [x] **8.6.4 Fetch counts.** `src/folder_sync/counts.rs`: `STATUS (MESSAGES UNSEEN UIDNEXT UIDVALIDITY)`,
  or `LIST … RETURN (STATUS (…))` with LIST-STATUS (RFC 5819), for selectable
  folders only (`test_dontStatNoSelect.js`); write `total_count` and
  `unread_count` (Phase 9 recomputes them from local data after a sync) and emit
  `FolderCountsChanged`. **Check:** `cargo nextest run -p mrv-sync counts`.
- [x] **8.6.5 Add the supervisor skeleton.** `src/supervisor/account_supervisor.rs`:
  one tokio task per account that owns the `ImapPool`, refreshes folders on start
  and on `SyncCommand::RefreshFolders`, restarts with backoff (1 s doubling to
  5 min) and reports `SupervisorState::{Connecting, Online, Offline, NeedsAuth}`
  as `CoreEvent::AccountStatusChanged`. `crates/mrv-core/src/sync_service.rs`:
  `Core::sync()` with `start_all()` (called by the app at launch, as `Core::open`
  runs outside a runtime; it replaces the Phase 7.4.3a startup check,
  `Core::check_logins`, and follows `AccountsChanged` so new and removed
  accounts start and stop their supervisors) and `refresh_folders(account)`.
  For an `OAuth2` account the supervisor also starts `mrv_accounts::spawn_refresher`
  on the account's token manager (7.3.3) and cancels it when the account is
  removed; Phase 7 built and tested the refresher but nothing runs it yet. CLI:
  `mrv sync folders <account-id>`. **Check:** `cargo nextest run -p mrv-sync supervisor` (paused time, fake server restarts).
- [x] **8.6.6 Commit.** `feat(sync): reconcile folders through the account supervisor`.

### 8.7 Fake IMAP server in mrv-testkit

**Outcome:** The fake server covers every extension later phases need, mimics
real server profiles, injects faults and records transcripts. Real-server tests
run in CI.

- [x] **8.7.1 Add the remaining extensions** in `fake_imap/extensions/`:
  `idle.rs` (RFC 2177), `move_.rs` (RFC 6851), `uidplus.rs` (RFC 4315,
  `APPENDUID`, `COPYUID`), `children.rs`, `condstore.rs` and `qresync.rs` (from
  RFC 7162, because `Imapd.sys.mjs` has neither: `HIGHESTMODSEQ`, per-message
  `MODSEQ`, `CHANGEDSINCE`, `VANISHED (EARLIER)`, SELECT parameters), `binary.rs`
  (RFC 3516), `xlist.rs` and `gmail.rs` (`X-GM-EXT-1`; labels are stubbed for
  Phase 19). **Check:** `cargo nextest run -p mrv-testkit fake_imap::extensions`.
- [x] **8.7.2 Add server profiles.** `fake_imap/profiles.rs`: `Profile::{Cyrus, Uw, Dovecot, Zimbra, Exchange, Gmail}`
  with the extension sets from `configurations`, plus `ModernDovecot` (CONDSTORE,
  QRESYNC, SPECIAL-USE, LIST-EXTENDED, MOVE, UIDPLUS, COMPRESS, ID, ENABLE, IDLE).
  **Check:** `cargo nextest run -p mrv-testkit profiles`.
- [x] **8.7.3 Add fault injection.** `fake_imap/faults.rs`:
  `Fault::{DropAfterBytes(usize), Delay(Duration), SplitCrlf, SplitLiteral, RespondNo(&str), RespondBad(&str), OmitUidNext, TrailingDelimiter, ZimbraUidModseq}`
  applied in the writer. **Check:** `cargo nextest run -p mrv-testkit faults`.
- [x] **8.7.4 Port the quirk tests.** `crates/mrv-imap/tests/quirks_framing.rs`
  (CRLF and literal split across reads, `nsImapServerResponseParser.cpp`; long
  lines; huge sequence numbers), `quirks_zimbra.rs` (no `LIST (SUBSCRIBED)` for
  old versions), `quirks_trailing_delimiter.rs`, `quirks_gmail_inbox.rs`.
  **Check:** `cargo nextest run -p mrv-imap --test 'quirks_*'`.
- [x] **8.7.5 Add real-server CI.** `tools/docker/compose.integration.yml` runs
  Dovecot (6.5.7), Stalwart and GreenMail; `tools/docker/seed-folders.sh` creates
  the folder set from the visible result. `crates/mrv-sync/tests/real_folders.rs`
  refreshes folders against each server. Add the `integration` job to
  `.github/workflows/ci.yml` (04-tooling-and-ci). **Check:** `cargo nextest run --profile integration -p mrv-sync`.
- [x] **8.7.6 Commit.** `test(testkit): add imap profiles, faults and real-server tests`.

### 8.8 Folder tree UI on real data

**Outcome:** The sidebar shows each account's real folder tree with icons,
counts, expand state and subscription filtering.

- [x] **8.8.1 Expose folders.** `src-tauri/src/features/folders/commands.rs`:
  `folders_tree(account_id) -> Vec<FolderNodeDto { id, parent_id, name, flags, total, unread, subscribed, selectable }>`,
  `sync_refresh_folders(account_id)`; forward `FolderTreeChanged`,
  `FolderCountsChanged` and `AccountStatusChanged`; fixtures for a Dovecot-like
  and a Gmail-like tree. **Check:** `just bindings && just test-web`.
- [x] **8.8.2 Create `features/folder-tree/`** in the standard feature layout:
  `folder-tree.logic.ts` (`buildNestedTree(rows)` by `sort_order`),
  `folder-icon.logic.ts` (flags → icon names: inbox, drafts, sent, archive, junk,
  trash, templates, all mail, folder), `use-folder-tree.ts` (query per account,
  invalidated by events), `folder-tree.store.ts` (collapsed IDs, saved in
  `settings` key `ui.folder_tree.collapsed`, so new folders start open), `folder-node/folder-node.tsx`
  (indent, chevron, icon, name, unread `count-badge`, not clickable when not
  selectable). **Design refs:** `folder-tree`, `sidebar-item`. **Check:** `pnpm -C apps/desktop vitest run folder-tree`.
- [x] **8.8.3 Put the tree in the sidebar.** Each account in `accounts-section`
  (6.6.8) becomes a `sidebar-section` with its tree. Clicking a folder opens the
  message list for it, which shows "Messages for this folder haven't been
  downloaded yet" until Phase 9. **Design refs:** `sidebar`, `sidebar-section`,
  `folder-tree`, `empty-state`. **Check:** component test.
- [x] **8.8.4 Add the account menu.** `accounts-section/account-menu.tsx`:
  **Refresh folders** and **Show unsubscribed folders** (`imap.use_subscription`).
  Subscribing and unsubscribing come in Phase 18. **Design refs:** `dropdown-menu`,
  `sidebar-section`. **Check:** component test.
- [x] **8.8.5 Show the account status.** `accounts-section/account-status-dot.tsx`
  shows online, offline or needs-sign-in from `AccountStatusChanged`, with a
  tooltip for the last error. The full sync status comes in 9.9. **Design refs:**
  `sync-status`. **Check:** component test.
- [x] **8.8.6 Enable the folder pickers** in `features/account-settings/copies-page/`
  (6.7.3 TODO): `folder-picker.tsx` lists the account's selectable folders.
  **Design refs:** `settings-row`. **Check:** component test.
- [x] **8.8.7 Add the e2e test and commit.** `apps/desktop/e2e/folder-tree.spec.ts`
  (fixtures: expand, collapse, unsubscribed toggle, Gmail tree). Commit
  `feat(folder-tree): show the real imap folder tree`. **Check:** `just e2e`.

## Learning site pages

Site: `learn/phase-08/`. Walkthrough topics:

1. `04-walkthrough/01-choosing-the-imap-library.md`: the spike, the coverage table and decision 0009.
2. `04-walkthrough/02-the-fake-imap-server.md`: model, handler, `ImapExtension`, profiles, faults, transcripts.
3. `04-walkthrough/03-connect-and-capabilities.md`: `ImapConnection::connect`, STARTTLS and `Capabilities`.
4. `04-walkthrough/04-session-setup.md`: `after_authenticated` and why COMPRESS waits until after login.
5. `04-walkthrough/05-connection-pool.md`: `ImapPool::checkout` rules, limits and idle expiry.
6. `04-walkthrough/06-namespaces-and-list.md`: `NamespaceList`, `list_mailboxes`, modified UTF-7 and the Zimbra rule.
7. `04-walkthrough/07-special-use.md`: `folder_flags_for` and the name fallback.
8. `04-walkthrough/08-reconciliation.md`: `plan_reconcile` and `apply_reconcile`, compared with Panorama's `Reconcile`.
9. `04-walkthrough/09-supervisor-and-mail-backend.md`: `MailBackend`, `ImapBackend` and `AccountSupervisor`.
10. `04-walkthrough/10-folder-tree-ui.md`: `buildNestedTree`, icons and the expand store.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Connect and STARTTLS | `crates/mrv-imap/src/connection/connect.rs` | Ported StartTLS and pre-auth tests |
| Auth | `crates/mrv-imap/src/auth/login.rs` | Mechanism order, CRAM-MD5 quirks |
| Session setup | `crates/mrv-imap/src/connection/session_setup.rs` | ENABLE, ID, COMPRESS |
| Pool | `crates/mrv-imap/src/connection/pool.rs` | Reuse rules, limits, idle expiry |
| Namespaces and LIST | `crates/mrv-imap/src/folders/` | Ported namespace and LIST tests, UTF-7 |
| Special use | `crates/mrv-imap/src/folders/special_use.rs`, `special_names.rs` | Attributes, names, Trash rule |
| Quirks | `crates/mrv-imap/tests/quirks_*.rs` | CRLF split, Zimbra, trailing delimiter, Gmail INBOX |
| Reconcile | `crates/mrv-sync/src/folder_sync/reconcile.rs` | Ported `test_reconcile.js`, `test_mailboxes.js` |
| Supervisor | `crates/mrv-sync/src/supervisor/account_supervisor.rs` | Backoff, states |
| Real servers | `crates/mrv-sync/tests/real_folders.rs` | Dovecot, Stalwart, GreenMail |
| Folder tree UI | `apps/desktop/src/features/folder-tree/**/*.test.ts(x)` | Nesting, icons, expand state |
| E2E | `apps/desktop/e2e/folder-tree.spec.ts` | Sidebar tree with fixtures |

Command: `just test` (plus `just dovecot-up && cargo nextest run --profile integration`)

**Manual checks**

1. Seed Dovecot and start the app → the tree matches `doveadm mailbox list -u alice@mrv.test`, with special folders first and their icons.
2. Create `Projects/2027` on the server, then **Refresh folders** → it appears under Projects.
3. Delete it on the server and refresh → it disappears.
4. Toggle **Show unsubscribed folders** → the unsubscribed folder hides and shows.
5. The non-ASCII folder name shows correctly (not as `&AOk-` style modified UTF-7).
6. Stop Dovecot → the account's status dot turns to offline; start it → back online within the backoff time.
7. A Gmail account → `[Gmail]` sub-folders with All Mail, Sent, Spam and Trash recognized; Inbox first.

## Done criteria

- [x] The visible result works as described, checked by hand.
- [x] Every step above is ticked.
- [x] `just ci` passes (lint, sizes, tests, bindings fresh), and the `integration` job passes.
- [x] Every Thunderbird test listed above has a ported Rust test with a source comment.
- [x] Decisions 0009 and 0026 (folder reconciliation rules) are recorded.
- [x] A folder refresh of 500 folders on the fake server finishes in under 1 s, and on the local Dovecot with 100 folders in under 500 ms (`mrv-bench` scenario `folder_refresh`).
- [x] The learning site `learn/phase-08/` builds with `just learn-phase 08`, every walkthrough page above exists, and all includes resolve.
- [x] The hub lists this phase.

## Post-phase checklist

- [x] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [x] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (8.1a added; `mrv-sync` created in 8.6 instead of 9).
- [x] Update `design/references/catalog.md` (accepted differences, missing references).
- [x] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [x] Take demo screenshots into `learn/phase-08/src/images/` and fill `00-overview.md`.
- [x] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [x] Mark the phase done in `plan/README.md`.
- [x] Commit: `docs(plan): complete phase 8`.
- [x] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
