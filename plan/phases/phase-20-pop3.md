# Phase 20: POP3 accounts

> Part F: Providers · Previous: [Phase 19](phase-19-gmail-m365.md) · Next: [Phase 21](phase-21-exchange.md)

## Goal and visible result

**Goal:** Add POP3 accounts. A new `mrv-pop3` crate speaks the protocol with
Thunderbird's behavior (CAPA first, auth fallback, UIDL state, leave on server,
delete after N days, server quirks). Downloaded mail is delivered into the
account's local folders and runs through the Phase 16 filters.

**Visible result:**

1. Run `mrv dev serve-pop3 --seed pop3-basic` and add the account it prints
   (choose POP3 when the Add Account flow offers IMAP or POP3). The account
   appears in the sidebar with a local Inbox, and the five seed messages arrive.
2. In account settings, turn on **Leave messages on server** and **Delete after
   2 days**. Run `mrv dev pop3-clock --advance 3d` and click "Get mail": the
   server transcript shows `DELE` for the old messages only.
3. A filter "From: billing@ → move to Receipts" created in Phase 16 moves the
   matching POP3 message on arrival.
4. With "Download headers only for messages over 50 KB", a large message shows a
   **Download the rest** banner in the reader; clicking it fetches the full body.

## Pre-phase checklist

- [ ] Phase 19 is marked done in `plan/README.md`.
- [ ] Read the Phase 6, 8, 9, 10, 11 and 16 files. This file uses their names: `AccountService::create_account` (6.1.5), `MailBackend` in `crates/mrv-sync/src/backend/` (8.6.1, 11.3.1), `prepare_message` and `IngestBatch::commit` (4.4.4, 4.4.4a), `supervisor/sync_loop.rs` and `classify` (9.9.1, 10.2.4, 10.3.2), `ActionService::perform` (11.2.4), and `PostIngestStage` with `IncomingFilterRunner::run` (16.4.1, 16.4.2). Each backend lives in its own `crates/mrv-sync/src/<kind>_backend/` module, like `imap_backend/` (8.6.1); Phases 21 and 33 follow the same pattern. If any name changed, fix this file first.
- [ ] Decision 0051 (POP3 client implementation) is recorded in 20.1.1 before any client code.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 20` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/local/src/Pop3Client.sys.mjs` | `_actionCapa` / `_actionCapaResponse` (`USER` → `USERPASS`, `SASL` list); `_actionChooseFirstAuthMethod` (preferred × supported, the XOAUTH2-not-in-CAPA fallback, STLS required but missing aborts); `_actionAuthResponse` (try next method, prompt only for password methods); `_onClose` (socket closed while authenticating = failed auth); `_actionUidlResponse` (status `k`/`d`/`b`/`f`, cutoff timestamp, invalid UIDL characters per RFC 1939 §7, stale UIDLs dropped); `_actionNoUidl`; `_actionHandleMessage` (write state every 20 messages); `_actionTop` (TOP n 0 for headers-only, 20 otherwise); `_actionRetrResponse` (keep or DELE after RETR); `_parse` (no status parsing while inside a multi-line reply); `_sendNoopIfInactive`; `_startCommandTimeout` (tcptimeout + 10 s); APOP timestamp in the greeting | **Copy** the state machine as small async functions. **Simplify**: state in SQLite instead of `popstate.dat` |
| `TB/mailnews/local/src/Pop3IncomingServer.sys.mjs` | `deferredToAccount` (global inbox), `addUidlToMark` and `markMessages` (delete on server when deleted locally), `createDefaultMailboxes` | **Copy** mark-on-delete. **Skip** deferred accounts (parking lot) |
| `TB/mailnews/local/src/nsPop3Sink.cpp` | `IncorporateComplete`, where filters run on each delivered message, `ApplyForwardAndReplyFilter`; the `X-UIDL` header written into partial messages | **Copy** "filters run per message on delivery". **Skip** the `X-UIDL` header: our `pop3_uidl.message_id` link replaces it |
| `TB/mailnews/test/fakeserver/Pop3d.sys.mjs` | `Pop3Daemon`, `POP3_RFC1939_handler`, `POP3_RFC2449_handler` (`kCapabilities`, `CAPA`, `STLS`), `POP3_RFC5034_handler` (`AUTH PLAIN/LOGIN/CRAM-MD5`), `POP3_OAUTH2_handler` | **Copy** into `mrv-testkit` |

**Thunderbird tests to port** (all in `TB/mailnews/local/test/unit/`):
`test_pop3Client.js`, `test_pop3AuthMethods.js`, `test_pop3GetNewMail.js`,
`test_pop3Download.js`, `test_pop3ApopTimestamp.js`, `test_pop3StartTLS.js`,
`test_pop3PasswordFailure_rfc1939.js`, `test_pop3PasswordFailure_rfc2449.js`,
`test_pop3PasswordFailure_rfc5034.js`, `test_pop3ServerBrokenCRAMDisconnect.js`,
`test_pop3ServerBrokenCRAMFail.js`, `test_pop3ServerDisconnect.js`,
`test_pop3StalePartial.js`, `test_pop3Filters.js`, `test_pop3MoveFilter.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `account-connect` | 20.5.1 | IMAP / POP3 choice when both are found |
| `settings-row` | 20.5.2 | Switches and number inputs for the server rules |
| `settings-modal` | 20.5.2 | Account settings page, "Server" section |
| `remote-content-banner` | 20.5.3 | Shape reference for the "Download the rest" banner |
| `sync-status` | 20.5.4 | "Checking mail", "Downloading 3 of 12", errors |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 20` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U7** welcome and sign-in (Sign Up, Homepage, Personal Use); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U12** integrations (Connection, Make Integration).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/2001_pop3_uidl.sql`:

```sql
-- Replaces Thunderbird's popstate.dat. One row per message seen on the server.
CREATE TABLE pop3_uidl (
  account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  uidl TEXT NOT NULL,                              -- RFC 1939 §7 unique-id, 0x21-0x7E
  status TEXT NOT NULL CHECK (status IN ('k','d','b','f')),  -- keep, delete, too big (partial), fetch body
  received_at INTEGER,                             -- Unix ms when first downloaded
  message_id INTEGER REFERENCES messages(id) ON DELETE SET NULL,
  PRIMARY KEY(account_id, uidl));
CREATE INDEX pop3_uidl_message ON pop3_uidl(message_id);
```

Server rules live in `settings` scope `account:<id>` (no new table). Keys and
defaults follow `Pop3Client.sys.mjs`: `pop3.leave_on_server` (false),
`pop3.delete_by_age` (false), `pop3.days_on_server` (7),
`pop3.delete_when_deleted_locally` (false), `pop3.headers_only` (false),
`pop3.limit_size` (false), `pop3.max_size_kb` (50). The check interval is the
shared account key `server.check_every_minutes` (10, Phase 6.7.1).

## Sub-phases and steps

### 20.1 POP3 client

**Outcome:** `mrv-pop3` connects, negotiates CAPA and TLS, authenticates with
fallback, and runs every POP3 command against a fake server.

- [ ] **20.1.1 Record decision 0051.** Write `plan/decisions/0051-pop3-client.md`.
  Options: an existing POP3 crate vs our own client on `tokio` with `mrv-net`
  TLS. Choose our own: the protocol is small, and we need Thunderbird's exact
  fallback and quirk handling plus a transcript hook for tests. **Check:** file exists.
- [ ] **20.1.2 Port the fake POP3 server.** Create `crates/mrv-testkit/src/fake_pop3/`:
  `daemon.rs` (`Pop3Daemon` with `set_messages`, deleted marks, a fake clock),
  `rfc1939.rs` (USER, PASS, STAT, LIST, UIDL, TOP, RETR, DELE, NOOP, RSET, QUIT),
  `rfc2449.rs` (CAPA with a configurable list, STLS), `rfc5034.rs` (AUTH PLAIN,
  LOGIN, CRAM-MD5), `oauth2.rs` (XOAUTH2), plus `faults.rs`:
  - close the connection on a bad password;
  - `-ERR` on a chosen AUTH mechanism, with or without closing (the
    `CRAMFail_handler` pattern);
  - drop the connection after N bytes.

  Reuse the transcript recorder (`fake_imap/transcript.rs`, 8.1a.3; promote it
  to `crates/mrv-testkit/src/transcript.rs` now that two servers use it). Add
  `mrv dev serve-pop3 --seed <name> [--fault <name>] [--log-transcript]` in
  `crates/mrv-cli/src/commands/dev_serve_pop3.rs` and the seed
  `crates/mrv-testkit/fixtures/pop3-basic/`. **Check:**
  `cargo nextest run -p mrv-testkit fake_pop3`.
- [ ] **20.1.3 Create the crate and the line layer.** Create `crates/mrv-pop3`
  with `src/lib.rs`, `src/error.rs` (`Pop3Error`: `Io`, `Tls`, `Server(String)`,
  `AuthFailed`, `AuthMechUnsupported`, `StlsUnavailable`, `Timeout`), and
  `src/connection/`:
  - `line_reader.rs`: CRLF lines, multi-line replies ending in `.`, with
    dot-unstuffing.
  - `response.rs`: `parse_status_line`, which never parses status inside a
    multi-line body (`_parse`).
  - `connect.rs`: plain, TLS or STLS through `mrv-net`.
  - `watchdog.rs`: per-command timeout = socket timeout + 10 s
    (`_startCommandTimeout`).

  **Check:** unit tests, including a body line starting with `+OK` and a body
  line that is a single `..`.
- [ ] **20.1.4 CAPA and the greeting.** `src/session/capa.rs`:
  `async fn read_capabilities(conn) -> Capabilities`. Send `CAPA` first; `USER`
  becomes `USERPASS`; `SASL a b` adds mechanisms; `-ERR` means none known.
  `src/session/greeting.rs` reads the APOP timestamp `<…@…>` from the greeting.
  If the security setting is STARTTLS and `STLS` is missing, fail with
  `StlsUnavailable` right after CAPA (`test_pop3Client.js`); after STLS, send
  CAPA again. **Check:** port `test_pop3StartTLS.js` and the STARTTLS case of
  `test_pop3Client.js` into `crates/mrv-pop3/tests/test_pop3_starttls.rs`.
- [ ] **20.1.5 Choose the auth methods.** `src/auth/choose.rs`:
  `fn auth_order(pref: AuthPref, caps: &Capabilities, apop: bool) -> Vec<Mech>`.
  Copy `_preferredAuthMethods` and `_actionChooseFirstAuthMethod`:
  - Password (clear): PLAIN, LOGIN, then USERPASS.
  - Password (encrypted): CRAM-MD5, or APOP when the greeting has a timestamp.
  - OAuth2: XOAUTH2 even when CAPA does not list it, because some servers omit
    it.
  - When nothing matches, return a hint error ("switch to encrypted password",
    and the reverse) as Thunderbird does.

  **Check:** table test with every row of `test_pop3AuthMethods.js`.
- [ ] **20.1.6 Auth mechanisms.** One file each in `src/auth/`:
  - `user_pass.rs`, `plain.rs`, `login.rs`, `cram_md5.rs`, `apop.rs` (MD5 of
    timestamp + password), `xoauth2.rs` (`user=…\x01auth=Bearer …\x01\x01`).
  - `src/auth/run.rs` tries mechanisms in order and moves to the next on `-ERR`.
  - A connection closed during auth counts as a failed attempt (`_onClose`). The
    next mechanism then needs a fresh connection.

  **Check:** port `test_pop3ServerBrokenCRAMDisconnect.js`,
  `test_pop3ServerBrokenCRAMFail.js` and `test_pop3ApopTimestamp.js`.
- [ ] **20.1.7 Bad password handling.** When every password mechanism fails,
  return `AuthFailed` with the server text. Never retry in a loop: the caller
  (20.4) maps it to `RetryClass::NeedsAuth` through `classify` (10.3.2), which
  raises `CoreEvent::AccountNeedsAuth`. An XOAUTH2 failure refreshes the
  token once (Phase 7.3) before failing. **Check:** port the three
  `test_pop3PasswordFailure_rfc*.js` files as one parameterized test
  `crates/mrv-pop3/tests/test_pop3_password_failure.rs`.
- [ ] **20.1.8 Transaction commands.** `src/commands/`: `stat.rs`, `list.rs`
  (`Vec<(u32, u64)>`), `uidl.rs` (drop entries with characters outside
  0x21–0x7E, with a warning), `top.rs`, `retr.rs` (streams the body into a
  `Vec<u8>` with a size cap), `dele.rs`, `noop.rs`, `quit.rs`.
  `src/session/keepalive.rs` sends `NOOP` between messages after 60 s of
  inactivity (`_sendNoopIfInactive`). **Check:** port `test_pop3GetNewMail.js`
  and `test_pop3Download.js` command transcripts.
- [ ] **20.1.9 Commit.** `feat(pop3): add pop3 client with capa, auth fallback and fake server`.

### 20.2 UIDL state

**Outcome:** A pure planner decides what to fetch and delete from the server
list and the stored UIDL state, and the state survives errors mid-download.

- [ ] **20.2.1 Add the migration and repository.** Add `2001_pop3_uidl.sql`.
  Create `crates/mrv-store/src/pop3/uidl_repo.rs` with `load_uidl_state(account)
  -> HashMap<String, UidlEntry>`, `save_uidl_entries(account, &[UidlEntry])`
  and `replace_uidl_state(account, entries)`. **Check:** `cargo nextest run -p mrv-store pop3`.
- [ ] **20.2.2 Write the session planner.** Create
  `crates/mrv-pop3/src/planning/plan.rs` with
  `fn plan_session(server: &[ServerMsg], state: &UidlState, policy: &ServerPolicy, now: Timestamp) -> SessionPlan`.
  It follows `_actionUidlResponse`:
  - known `k` that is past the cutoff or not left on server → `Delete`;
  - known `d` → `Delete`;
  - known `f` → `FetchBody`;
  - unknown → `FetchBody`, or `FetchHeaders` when headers-only or over the
    size limit.

  `SessionPlan` also holds the new state with stale UIDLs dropped.
  **Check:** table tests, one per rule, plus property test
  `crates/mrv-pop3/tests/prop_plan.rs`: a UIDL never appears in two actions.
- [ ] **20.2.3 No-UIDL fallback.** `src/planning/no_uidl.rs`, following
  `_actionNoUidl`:
  - `UIDL` failed but CAPA lists it → temporary error, fetch nothing.
  - UIDL is missing and leave-on-server, headers-only or a size limit is on →
    a permanent configuration error naming those settings.
  - Otherwise RETR and DELE every message.

  **Check:** unit tests for the three branches.
- [ ] **20.2.4 Save state while downloading.** In
  `crates/mrv-sync/src/pop3_backend/run_session.rs`, write the UIDL rows after
  every 20 handled messages and on any error, putting unhandled messages back as
  `_writeUidlState` does. A crash after message 25 of 40 re-downloads at most 5.
  **Check:** fault test drops the connection after message 25 and asserts that
  the next run fetches only the missing ones.
- [ ] **20.2.5 Commit.** `feat(pop3): uidl state table and session planner`.

### 20.3 Leave-on-server rules

**Outcome:** Leave on server, delete after N days, delete when deleted locally,
and partial downloads all work as in Thunderbird.

- [ ] **20.3.1 Read the policy.** `crates/mrv-sync/src/pop3_backend/policy.rs`:
  `fn load_policy(settings, account) -> ServerPolicy` from the keys in "Data
  model changes". The cutoff is `now - days_on_server` only when both
  `delete_by_age` and `days_on_server` are set (Pop3Client constructor).
  **Check:** unit tests with a fake clock.
- [ ] **20.3.2 Delete after N days.** After `RETR` with leave-on-server, store
  `k` with `received_at = now`; without it, send `DELE` at once
  (`_actionRetrResponse`). The planner deletes `k` entries older than the
  cutoff on the next run. `load_policy` takes `now` from a `PolicyClock`; in
  debug builds it adds the `app` setting `dev.pop3_clock_offset_ms`, which
  `mrv dev pop3-clock --advance <dur>` (`crates/mrv-cli/src/commands/dev_pop3_clock.rs`)
  increases. Release builds ignore the setting. **Check:**
  `crates/mrv-sync/tests/pop3_delete_after_days.rs`.
- [ ] **20.3.3 Delete on server when deleted locally.** When
  `delete_when_deleted_locally` is on, deleting a POP3 message locally through
  `ActionService::perform` (11.2.4) writes status `d` for its UIDL
  (`addUidlToMark`, `markMessages`). The
  next session sends `DELE`. Emptying Trash counts as a delete; moving to Trash
  does not. **Check:** test deletes locally, runs a session and asserts `DELE`.
- [ ] **20.3.4 Partial messages.** For `FetchHeaders`, send `TOP n 0` when
  headers-only, otherwise `TOP n 20` (`_actionTop`). If TOP fails, fall back to
  RETR for the rest of the session. Store the message with `body_state = 2`
  (partial) and status `b`. Add `Pop3Service::fetch_rest(message_id)`: it sets
  `f` and runs a session for that one UIDL (`fetchBodyForUidl`). If the UIDL is
  gone from the server, show "No longer on the server" and drop the partial
  message (`test_pop3StalePartial.js`). **Check:** port `test_pop3StalePartial.js`
  and the TOP/RETR case of `test_pop3Client.js`.
- [ ] **20.3.5 Commit.** `feat(pop3): leave on server, delete after days and partial downloads`.

### 20.4 Delivery to local folders and filters

**Outcome:** A POP3 account is a `MailBackend` whose folders are local. New mail
lands in its Inbox, filters run, and the supervisor checks on a schedule.

- [ ] **20.4.1 Create local folders for POP3 accounts.** On account creation
  (`AccountService::create_account`, 6.1.5), create Inbox, Drafts, Sent, Trash and Junk as
  local folders with the matching `nsMsgFolderFlags` bits
  (`createDefaultMailboxes`). **Check:** `cargo nextest run -p mrv-accounts pop3_folders`.
- [ ] **20.4.2 Implement `MailBackend` for POP3.** Create
  `crates/mrv-sync/src/pop3_backend/pop3_backend.rs` with `Pop3Backend` (the 8.6.1 `imap_backend/imap_backend.rs` pattern):
  - `list_folders` returns the local tree.
  - `sync_folder(Inbox)` runs one session (20.2.4).
  - Body fetch on demand calls `fetch_rest`.
  - Flag, move, copy and folder ops are local only, and are marked done at
    once in `pending_ops`.

  **Check:** `cargo nextest run -p mrv-sync pop3_backend`.
- [ ] **20.4.3 Deliver each message.** `crates/mrv-sync/src/pop3_backend/deliver.rs`:
  `fn deliver(tx, account, raw: Vec<u8>, uidl) -> MessageId` writes the blob,
  ingests into Inbox with `prepare_message(raw)`, `IngestBatch::push` and
  `IngestBatch::commit` (4.4.4, 4.4.4a; emitting
  `CoreEvent::MessagesIngested`) with `MessageFlags::NEW` set, and links
  `pop3_uidl.message_id`. **Check:**
  delivered messages appear in the Inbox live view in a test.
- [ ] **20.4.4 Run filters on arrival.** After each batch of deliveries, run
  the `PostIngestStage` (16.4.1), whose first hook calls
  `IncomingFilterRunner::run(account, new_ids)` (16.4.2), as `nsPop3Sink.cpp`
  does in `IncorporateComplete`. POP3 deliveries never count as a first sync,
  so filters always run on them. Add two POP3-only filter actions in
  `crates/mrv-filters/src/actions/pop3.rs`: `DeleteFromPop3Server` (status `d`)
  and `FetchBodyFromPop3Server` (status `f`). **Check:** port
  `test_pop3Filters.js` and `test_pop3MoveFilter.js` into
  `crates/mrv-sync/tests/test_pop3_filters.rs`.
- [ ] **20.4.5 Schedule checks.** In the supervisor sync loop (`crates/mrv-sync/src/supervisor/sync_loop.rs`, 9.9.1 and 10.2.4), run a POP3
  session every `server.check_every_minutes` (6.7.1) and on "Get mail". Only one session per
  account runs at a time; a second request joins the running one. New messages
  trigger the Phase 10.4 notification. **Check:** test with `tokio::time::pause`.
- [ ] **20.4.6 Server disconnect.** A connection dropped mid-session ends the
  run with `NetInterrupted`, saves state (20.2.4), and leaves no half-written
  message. **Check:** port `test_pop3ServerDisconnect.js`.
- [ ] **20.4.7 Commit.** `feat(sync): pop3 backend with delivery, filters and scheduled checks`.

### 20.5 POP3 account UI

**Outcome:** Users can add a POP3 account, set its server rules, and fetch the
rest of partial messages.

- [ ] **20.5.1 Choose POP3 in Add Account.** When autoconfig (Phase 6.3) returns
  both IMAP and POP3, `features/account-setup/` shows a two-option choice with
  IMAP preselected and a one-line explanation of each. Manual setup gets a
  protocol select. Login verification (6.5) uses `mrv-pop3` CAPA + auth + QUIT.
  Replace `TODO(phase-20.5.1)` in `crates/mrv-accounts/src/guess/` and port the POP3
  cases deferred from Phase 6: `test_guessConfig.js` `testSocketUtilPOP3`, `…POP3StartTLS`,
  `…POP3Secure`, `testHostDetectorGivenValuesPOP3*`, `testHostDetectorAutoPOP3`,
  `testHostDetectorAlternateHostnamePOP3`, the POP3 part of `test_autoconfigXML.js`
  `test_readFromXML_config1`, and the POP3 rows of `test_autoconfigUtils.js`
  `getIncomingTryOrder` (listed in `learn/phase-06/src/03-thunderbird.md`).
  **Check:** `account-setup.test.tsx` covers the choice, and `cargo nextest run -p mrv-accounts pop3` runs the ported cases. **Design refs:** `account-connect`.
- [ ] **20.5.2 Server rules settings.** Create
  `features/account-settings/pop3-page/` (next to Phase 6.7.3's `server-page/`), with rows
  for every key in "Data model changes". Dependent rows are disabled when their
  parent is off. Writes go through `settings.set` with scope `account:<id>`.
  **Check:** component test toggles each row and checks the stored value.
  **Design refs:** `settings-modal`, `settings-row`.
- [ ] **20.5.3 Download the rest banner.** In `features/reader/partial-banner/`,
  show "Only the first part of this message was downloaded (N KB)" with a
  **Download the rest** button calling `pop3.fetchRest(messageId)`, and loading
  and error states. **Check:** component test. **Design refs:** `remote-content-banner`.
- [ ] **20.5.4 Status and errors.** Map POP3 session stages to `SyncProgress`
  (`Connecting`, `Authenticating`, `Downloading { done, total }`,
  `Deleting`). Configuration errors from 20.1.5 and 20.2.3 show as account
  errors with a "Open settings" action. **Check:** component test with
  fixtures. **Design refs:** `sync-status`.
- [ ] **20.5.5 Commit.** `feat(ui): pop3 account setup, server rules and partial messages`.

## Learning site pages

Site: `learn/phase-20/`. Walkthrough topics:

1. `04-walkthrough/01-pop3-in-one-page.md`: the command flow CAPA → AUTH → STAT → LIST → UIDL → RETR/TOP → DELE → QUIT, with `line_reader.rs`.
2. `04-walkthrough/02-choosing-auth.md`: `auth_order` and the XOAUTH2-not-in-CAPA rule, from `_actionChooseFirstAuthMethod`.
3. `04-walkthrough/03-when-the-server-hangs-up.md`: bad-password disconnects and broken CRAM-MD5, with the ported tests.
4. `04-walkthrough/04-uidl-state.md`: `pop3_uidl`, `plan_session` and the four statuses, compared with `popstate.dat`.
5. `04-walkthrough/05-leave-on-server.md`: the cutoff, mark-on-delete and partial messages.
6. `04-walkthrough/06-delivery-and-filters.md`: `deliver`, `IncomingFilterRunner::run` and the POP3 filter actions.
7. `04-walkthrough/07-the-fake-pop3-server.md`: handlers by RFC and fault injection.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Line reader and status parse | `crates/mrv-pop3/src/connection/` | Dot-unstuffing, `+OK` inside a body |
| Auth order | `crates/mrv-pop3/src/auth/choose.rs` | Every `test_pop3AuthMethods.js` row |
| STARTTLS | `crates/mrv-pop3/tests/test_pop3_starttls.rs` | STLS required but missing aborts after CAPA |
| Broken CRAM | `crates/mrv-pop3/tests/test_pop3_broken_cram.rs` | Fallback after `-ERR` and after disconnect |
| APOP | `crates/mrv-pop3/tests/test_pop3_apop.rs` | Timestamp from greeting |
| Password failure | `crates/mrv-pop3/tests/test_pop3_password_failure.rs` | RFC 1939, 2449, 5034 handlers |
| Planner | `crates/mrv-pop3/src/planning/plan.rs`, `tests/prop_plan.rs` | Statuses, cutoff, stale UIDLs |
| Resume after drop | `crates/mrv-sync/tests/pop3_resume.rs` | State saved every 20 messages |
| Delete after days | `crates/mrv-sync/tests/pop3_delete_after_days.rs` | Cutoff with fake clock |
| Stale partial | `crates/mrv-sync/tests/test_pop3_stale_partial.rs` | Partial dropped when gone from server |
| Filters | `crates/mrv-sync/tests/test_pop3_filters.rs` | Move filter, DELE and fetch-body actions |
| Server disconnect | `crates/mrv-sync/tests/test_pop3_server_disconnect.rs` | No half-written message |
| UI | `apps/desktop/src/features/account-settings/pop3-page/*.test.tsx`, `features/reader/partial-banner/*.test.tsx` | Settings rows, banner |

Command: `just test` (plus `cargo nextest run -p mrv-pop3 -p mrv-sync pop3`)

**Manual checks**

1. `mrv dev serve-pop3 --seed pop3-basic`, add the account and choose POP3 → five messages in the account's Inbox.
2. Click "Get mail" again → no duplicates; the transcript shows `UIDL` and no `RETR`.
3. Turn on Leave on server and Delete after 2 days, `mrv dev pop3-clock --advance 3d`, Get mail → the transcript shows `DELE` for the old messages only.
4. Turn on Delete when deleted locally, delete a message and empty Trash, Get mail → the transcript shows `DELE` for that message.
5. Turn on the 50 KB limit, add a 200 KB message to the server, Get mail → the reader shows the banner; click **Download the rest** → full body and attachments.
6. Start the server with `--fault close-on-bad-password` and type a wrong password → one clear "password rejected" error, no retry loop.
7. Create a filter "Subject contains invoice → move to Receipts", Get mail → the matching message is in Receipts.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every Thunderbird test listed above has a ported Rust test that names its source.
- [ ] Downloading 1,000 messages of 20 KB from the fake server takes ≤ 10 s, and the 1,001st session with no new mail takes ≤ 200 ms.
- [ ] Decision 0051 is recorded.
- [ ] The learning site `learn/phase-20/` builds with `just learn-phase 20`, all 7 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (the `pop3_uidl` table; the two POP3 filter actions; `deferred_to_account` added to the parking lot).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-20/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 20`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
