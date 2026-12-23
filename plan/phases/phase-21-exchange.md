# Phase 21: Exchange (EWS and Microsoft Graph)

> Part F: Providers · Previous: [Phase 20](phase-20-pop3.md) · Next: [Phase 22](phase-22-contacts.md)

## Goal and visible result

**Goal:** Add Exchange accounts that sync and send without IMAP. A new
`mrv-exchange` crate holds two protocol clients: EWS (on the `ews` crate) for
on-premises Exchange, and Microsoft Graph (on Thunderbird's `ms_graph_tb` types)
for Microsoft 365 and Outlook.com. Both plug into the sync engine as
`MailBackend`s, and Exchange autodiscover finds the endpoints.

**Visible result:**

1. Run `mrv dev serve-ews --seed exchange-basic`, start the app with the
   `MRV_DEV_HOSTS` line it prints, and add `user@ews.test` with the printed
   password. Autodiscover finds the EWS URL, the folder tree appears,
   and the Inbox fills. Read, flag, move and delete sync back to the fake
   server.
2. Run `mrv dev serve-graph --seed exchange-basic` and add `user@graph.test`
   with "Sign in with Microsoft" (test issuer). The same works over Graph.
3. Write a message from either account and send it: it reaches the fake
   server's sent log, and appears in Sent Items exactly once.
4. With a real Microsoft 365 account (`just smoke-live`), the same steps work
   against Graph.

## Pre-phase checklist

- [ ] Phase 20 is marked done in `plan/README.md`.
- [ ] Read the Phase 6 to 16 files. This file uses their names: `AccountConfig` and `discover` with `first_successful` (6.1, 6.3.5, 6.3.7), `HttpClient` and `src/dns/` in `mrv-net` (6.3.1, 6.3.3), `TokenManager::access_token` and `invalidate_access_token` (7.3.2), `MailBackend` (8.6.1, 11.3.1), `PreparedMessage::from_headers` and `IngestBatch::commit` (4.4.4a, 9.2.5), `PendingOpPayload` and the replayer (11.1.2, 11.3.4), and `PostIngestStage` (16.4.1). From Phases 13 and 14: `save_sent_copy`, the outbox worker (`crates/mrv-sync/src/outbox/outbox_worker.rs`), `OutgoingTransport` and `transport_for` (13.7, 14.4.3). If any name differs, fix this file first.
- [ ] **User action:** if the Microsoft Entra registration deferred in Phase 7.1 (decision 0023 amendment, open question "Microsoft directory") doesn't exist yet, create it inside a directory now with `docs/dev/oauth-providers.md` § Microsoft, run the Microsoft half of `just smoke-live`, then in that registration add the delegated permissions `Office 365 Exchange Online → EWS.AccessAsUser.All` and Microsoft Graph `User.Read`, `MailboxFolder.ReadWrite`, `Mail.ReadWrite`, `Mail.Send`, plus `offline_access`. Agents never register apps or enter secrets.
- [ ] **User decision (in 21.1.3):** confirm the protocol split in decision 0053 (Graph for Exchange Online and Outlook.com, EWS for on-premises Exchange). Microsoft announced EWS retirement for Exchange Online, so check its current status with the user.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 21` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/protocols/exchange/docs/architecture.md` | Client per server, `OperationQueue` runners, `OperationSender` error order (transport → HTTP status → protocol error), the shared `Line` so only one runner handles throttling or re-auth while others wait | **Copy** the error order and the single error line. **Skip** XPCOM bridges and Necko |
| `TB/mailnews/protocols/exchange/src/ExchangeMessageSync.cpp` | Sync listener: ignore duplicate creates, treat update-before-create as create, drop the offline body when an item changes, filter new messages after sync | **Copy** these rules |
| `TB/rust/ews_xpcom/src/client/` | One file per operation: `sync_folder_hierarchy.rs` (distinguished folder map, `IPF.Note` filter), `sync_messages_for_folder.rs` (IdOnly sync, then `GetItem` in batches of 10 with a field list, `Preview` and `Flag` only for 2013+), `send_message.rs` (`CreateItem` with `SendOnly`, Bcc as recipients), `create_message.rs` (`SaveOnly` with `PR_MESSAGE_FLAGS` 3591), `change_read_status.rs`, `change_flag_status.rs` (`PidTagFlagStatus`), `delete_messages.rs` (`HardDelete`, batches of 1000), `copy_move_operations/copy_move_item.rs` (`ReturnNewItemIds` only after 2010), `mark_as_junk.rs`, `create_folder.rs`, `update_folder.rs`, `erase_folder.rs` | **Copy** the operation list and every request shape |
| `TB/rust/ews_xpcom/src/server_version.rs` | Default `Exchange2007_SP1`, version from the `ServerVersionInfo` header, unknown versions mapped to `Exchange2013_SP1`, stored per endpoint | **Copy**, stored in `settings` instead of a pref |
| `TB/rust/ews_xpcom/src/response_parser.rs` | `ErrorServerBusy` with `BackOffMilliseconds`, in a SOAP fault or a response message; HTTP 500 handed to the parser | **Copy** |
| `TB/rust/graph_xpcom/src/client.rs` | `GraphResponseProcessor`: 429 → exponential backoff from 30 s to 3600 s; 410 or `resyncRequired` / `syncStateNotFound` → drop the delta token | **Copy**, and also honor `Retry-After` when present |
| `TB/rust/graph_xpcom/src/client/` | `sync_folder_hierarchy.rs` (`mailFolders/delta`), `sync_messages_for_folder.rs` (`messages/delta` with `$select`, page size, deletion candidates on a full resync), `send_message.rs` (create draft from MIME, PATCH Bcc and DSN, POST send), `move_message.rs`, `copy_message.rs`, `delete_message.rs`, `change_read_status.rs`, `change_flag_status.rs` | **Copy** the flows |
| `TB/rust/ms_graph_tb/` | Generated Graph types and paths; `Operation::build_request` returns `http::Request<Vec<u8>>`; depends only on `http` 0.2, `serde`, `strum`, `thiserror` | **Reuse** by vendoring (decision 0052) |
| `TB/rust/protocol_shared/src/operation_sender.rs` | `send_request` loop: wait while the line is busy, acquire the token to handle an error, sleep then retry | **Copy** the idea as `ThrottleGate` |
| `TB/rust/protocol_shared/src/authentication/` | Basic, NTLM and OAuth2 as `AuthenticationProvider` | **Copy** Basic and OAuth2. **Skip** NTLM (needs a native helper; revisit with the user) |
| `TB/third_party/rust/ews/src/types/` | Operation types in the `ews` crate 0.1.x (`sync_folder_items.rs`, `get_item.rs`, `create_item.rs`, `move_item.rs`, `update_item.rs`, `delete_item.rs`) | **Use** the crate from crates.io |
| `TB/mail/components/accountcreation/modules/ExchangeAutoDiscover.sys.mjs` | `fetchConfigFromExchange`: three URLs plus `_autodiscover._tcp` SRV in parallel, first success wins; `RedirectAddr` up to 2 hops; `AUTODISCOVERY_SAFE_DOMAINS`; confirmation before sending credentials to an untrusted host; OAuth first then Basic; `readAutoDiscoverXML` protocol types `EXCH`/`EXPR`/`EXHTTP` → `EwsUrl` | **Copy** |
| `TB/mailnews/base/src/OAuth2Providers.sys.mjs` | `EWS_SCOPES`, `GRAPH_SCOPES`, `offline_access` | **Copy** the scope strings |
| `TB/mailnews/test/fakeserver/EwsServer.sys.mjs`, `GraphServer.sys.mjs`, `MockServer.sys.mjs` | `RemoteFolder`, change log for sync states, `maxSyncItems`, `busyResponses`, version header, Basic and Bearer auth; Graph `$deltatoken`/`$skiptoken`, rejected delta tokens | **Copy** into `mrv-testkit` |

**Thunderbird tests to port** (all in `TB/mailnews/protocols/exchange/test/unit/`):
`test_syncFolderHierarchy.js`, `test_syncMessagesForFolder.js`,
`test_folder_sync.js`, `test_getMessage.js`, `test_item_operations.js`,
`test_item_operations_exchange_2010.js`, `test_folder_operations.js`,
`test_delete_model_trash_path.js`, `test_send.js`, `test_saveDraft.js`,
`test_server_version.js`, `test_token_invalidation.js`, `test_verifyLogon.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `account-connect` | 21.4.4 | "Exchange found" result, protocol shown, untrusted-host confirmation |
| `oauth-waiting` | 21.4.4 | Microsoft sign-in for Graph and EWS |
| `dialog` | 21.4.4 | "Send your password to autodiscover.example.net?" |
| `sync-status` | 21.5.6 | "Server busy, retrying" and "Resyncing folder" states |
| `settings-row` | 21.5.6 | Protocol, server URL, delete behavior |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 21` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U7** welcome and sign-in (Sign Up, Homepage, Personal Use); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U12** integrations (Connection, Make Integration).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/2101_remote_item_ids.sql`:

```sql
-- Exchange item IDs are long opaque strings, so they can't use message_locations.remote_uid.
CREATE TABLE remote_item_ids (
  folder_id INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
  message_id INTEGER NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
  remote_id TEXT NOT NULL,          -- EWS ItemId or Graph message id
  change_key TEXT,                  -- EWS ChangeKey; NULL for Graph
  PRIMARY KEY(folder_id, remote_id));
CREATE INDEX remote_item_ids_message ON remote_item_ids(message_id);
```

Other state uses existing tables:

- `folders.remote_path` holds the EWS FolderId or Graph folder id.
- `folder_properties`:
  - `distinguished_id` (`inbox`, `deleteditems`, …);
  - `ews_sync_state` or `graph_delta_link` per folder.
- `settings` scope `account:<id>`:
  - `exchange.protocol` (`ews` | `graph`), `exchange.ews_url`,
    `exchange.ews_version`;
  - `exchange.hierarchy_sync_state`;
  - `exchange.delete_model` (`move_to_trash` | `hard_delete`) and
    `exchange.trash_folder`.

`accounts.kind` is `'ews'` or `'graph'`, both already in the Phase 4 comment.

## Sub-phases and steps

### 21.1 Studying Thunderbird's Rust EWS and Graph clients

**Outcome:** The design choices are recorded, `ms_graph_tb` is vendored, and
`mrv-exchange` has its shared HTTP transport with auth and throttling.

- [ ] **21.1.1 Write the study notes.** Write `learn/phase-21/src/03-thunderbird.md`:
  EWS and Graph operations side by side, the error order, the throttling rules
  and the `ExchangeMessageSync.cpp` listener rules. **Check:** every file in
  `TB/rust/ews_xpcom/src/client/` and `TB/rust/graph_xpcom/src/client/` has a
  one-line verdict.
- [ ] **21.1.2 Record decision 0052 (`ms_graph_tb`).** Write
  `plan/decisions/0052-ms-graph-types.md`. Facts: `ms_graph_tb` has no Gecko
  dependencies, uses `rust-version.workspace` and is not set up as a
  standalone published crate. Options: (1) depend on it by git path into the
  Thunderbird repo; (2) vendor it into `vendor/ms_graph_tb/` at a recorded
  Thunderbird commit; (3) write our own Graph types. Choose (2). Keep the
  MPL-2.0 headers and add `vendor/ms_graph_tb/ORIGIN.md` with the commit and the
  update command. The only allowed edit is `Cargo.toml` (a concrete
  `rust-version`, workspace lints removed). Before vendoring, check crates.io
  for a published `ms_graph_tb`; if one exists, choose it instead and say so in
  the record. **Check:** file exists.
- [ ] **21.1.3 Record decision 0053 (protocol split and HTTP stack).** Write
  `plan/decisions/0053-exchange-protocols.md`: Graph for hosts whose OAuth
  issuer is `login.microsoftonline.com` (Exchange Online, Outlook.com); EWS for
  on-premises servers found by autodiscover; `ews` 0.1.x from crates.io; HTTP
  through `mrv-net` (`reqwest`); our own `ThrottleGate` instead of the
  `operation-queue` crate, since tokio is already there and we only need the
  single error line. Ask the user to confirm the split. **Check:** file exists
  with the user's answer.
- [ ] **21.1.4 Vendor `ms_graph_tb`.** Copy `TB/rust/ms_graph_tb/src/` and its
  `Cargo.toml` into `vendor/ms_graph_tb/` and add it as a workspace member. It
  is generated code, so list `vendor/ms_graph_tb/` explicitly in
  `tools/check-file-sizes/allowlist.txt` and leave it out of
  `[workspace.lints]`. **Check:** `cargo build -p ms_graph_tb`.
- [ ] **21.1.5 Create `mrv-exchange` and its transport.** Create
  `crates/mrv-exchange/src/`:
  - `lib.rs` and `error.rs` (`ExchangeError`: `Http`, `Auth`, `Throttled`,
    `Ews(ResponseCode)`, `Graph(code)`, `SyncStateInvalid`, `Parse`).
  - `transport/http_transport.rs`: `send(Request) -> Response` adding Basic
    or Bearer auth from a `Credentials` enum.
  - `transport/throttle_gate.rs`: `ThrottleGate::run(|| request)`. When a
    response says "wait", one caller holds the gate and sleeps while the others
    wait, then all retry (`operation_sender.rs`).
  - `transport/auth_retry.rs`: on 401 with OAuth, refresh the token once
    through a `TokenSource` trait (implemented in `mrv-accounts` over
    `TokenManager`, calling `invalidate_access_token` first), then report
    `Auth`.

  **Check:** `cargo nextest run -p mrv-exchange transport` with
  `tokio::time::pause`.
- [ ] **21.1.6 Commit.** `feat(exchange): add exchange crate, vendored graph types and throttled transport`.

### 21.2 EWS adapter (`ews` crate)

**Outcome:** `EwsClient` performs every operation the backend needs against a
fake EWS server, with version handling and server-busy backoff.

- [ ] **21.2.1 Port the fake EWS server.** Create `crates/mrv-testkit/src/fake_ews/`
  on `axum` (dev-dependency of `mrv-testkit` only):
  - `mailbox.rs` (`RemoteFolder`, items, a change log per folder);
  - `soap.rs` (dispatch by body element name);
  - one handler file per operation, named as in `EwsServer.sys.mjs`;
  - `faults.rs` (`busy_responses`, `max_sync_items`, response `version`);
  - Basic and Bearer auth.

  Add `mrv dev serve-ews --seed <name> [--busy N] [--version <v>]`
  (`crates/mrv-cli/src/commands/dev_serve_ews.rs`) and the seed
  `crates/mrv-testkit/fixtures/exchange-basic/`, shared with the Graph server. **Check:** `cargo nextest run -p mrv-testkit fake_ews`.
- [ ] **21.2.2 Version handling.** `crates/mrv-exchange/src/ews/server_version.rs`:
  `ServerVersionHandler` with default `Exchange2007_SP1`, update from the
  `ServerVersionInfo` header, unknown → `Exchange2013_SP1`; persisted through a
  callback into `settings` key `exchange.ews_version`. Every request sends
  `RequestServerVersion`. **Check:** port `test_server_version.js` to
  `crates/mrv-exchange/tests/test_server_version.rs`.
- [ ] **21.2.3 Response processing.** `crates/mrv-exchange/src/ews/response.rs`:
  `fn process_envelope<R>(body) -> Result<Flow<R>, ExchangeError>` where `Flow`
  is `Done(R)` or `Wait(Duration)`, from `ErrorServerBusy` with
  `BackOffMilliseconds` in a fault or the first response message; HTTP 500 goes
  to this parser (`response_parser.rs`). **Check:** unit tests with the fake
  server's `SERVER_BUSY_RESPONSE` text.
- [ ] **21.2.4 Hierarchy and item sync operations.** In `crates/mrv-exchange/src/ews/ops/`:
  - `sync_folder_hierarchy.rs`: returns created, updated and deleted folders
    plus the new state. Only `IPF.Note` folders and `IPF.Note.*` classes count.
    Distinguished IDs are looked up in one `GetFolder` call.
  - `sync_folder_items.rs`: `IdOnly`, `MaxChangesReturned` 256, loops until
    `IncludesLastItemInRange`.
  - `get_items.rs`: batches of 10 with the header field list from
    `sync_messages_for_folder.rs`; `item:Preview` and `item:Flag` only for
    2013+.
  - `get_mime.rs`: `GetItem` with `IncludeMimeContent`, base64-decoded.

  **Check:** port `test_syncFolderHierarchy.js`, `test_syncMessagesForFolder.js`
  and `test_getMessage.js`.
- [ ] **21.2.5 Item and folder operations.** In `crates/mrv-exchange/src/ews/ops/`:
  - `mark_read.rs`: `UpdateItem IsRead`.
  - `set_flag_status.rs`: extended property `PidTagFlagStatus`.
  - `move_copy_items.rs`: `ReturnNewItemIds` only after `Exchange2010`;
    otherwise report "needs resync".
  - `delete_items.rs`: `HardDelete`, batches of 1000.
  - `mark_as_junk.rs`.
  - `create_item.rs`: `SaveOnly` with `PR_MESSAGE_FLAGS` (3591): read, plus
    unsent for drafts.
  - `create_folder.rs`, `update_folder.rs`, `delete_folder.rs`,
    `empty_folder.rs`.

  **Check:** port `test_item_operations.js`,
  `test_item_operations_exchange_2010.js`, `test_folder_operations.js` and
  `test_saveDraft.js`.
- [ ] **21.2.6 Connectivity check.** `src/ews/ops/check_connectivity.rs`, used by
  login verification. **Check:** port `test_verifyLogon.js`.
- [ ] **21.2.7 Commit.** `feat(exchange): ews client operations with version and busy handling`.

### 21.3 Graph adapter (`ms_graph_tb` ideas)

**Outcome:** `GraphClient` performs the same operation set over Microsoft Graph,
with delta sync, token invalidation and 429 backoff.

- [ ] **21.3.1 Port the fake Graph server.** Create `crates/mrv-testkit/src/fake_graph/`
  (axum):
  - `/me`;
  - `mailFolders/delta()` and `mailFolders/{id}/messages/delta()` with
    `$deltatoken` and `$skiptoken` paging;
  - POST `messages` (MIME as base64 `text/plain`), PATCH message, POST
    `send`, `move`, `copy`, DELETE, GET `$value`;
  - faults: `reject_delta_tokens: n` (410 or `syncStateNotFound`) and
    `throttle_next: n` (429).

  Add `mrv dev serve-graph --seed <name> [--reject-delta-tokens N] [--throttle N]`,
  which also serves `fake_oauth` (7.2.6) as the issuer for `user@graph.test`. **Check:** `cargo nextest run -p mrv-testkit fake_graph`.
- [ ] **21.3.2 Request adapter.** `crates/mrv-exchange/src/graph/request_adapter.rs`:
  `fn to_reqwest(req: http02::Request<Vec<u8>>) -> reqwest::Request` copies
  method, URI, headers and body, so the vendored code stays unchanged.
  **Check:** unit test round-trips a PATCH with a JSON body.
- [ ] **21.3.3 Response processing.** `crates/mrv-exchange/src/graph/response.rs`:
  - 429 → `Wait`, using `Retry-After` if present, otherwise TB's backoff
    (30 s doubling to 3600 s).
  - 410, or an error code `resyncRequired` / `syncStateNotFound` in the error,
    its details or the inner error → `SyncStateInvalid` (`client.rs`).

  **Check:** unit tests for each case.
- [ ] **21.3.4 Delta sync operations.** In `crates/mrv-exchange/src/graph/ops/`:
  - `folders_delta.rs`: removed folders and the well-known folder map.
  - `messages_delta.rs`: on a first run, `$select` the property list from
    `sync_messages_for_folder.rs` plus the message-size extended property, and
    page size 256. `@removed` items become deletions. Returns `NextLink` pages
    until a `DeltaLink`.
  - `get_mime.rs`: `GET /messages/{id}/$value`.

  **Check:** port `test_folder_sync.js` and `test_token_invalidation.js`.
- [ ] **21.3.5 Item and folder operations.** In `crates/mrv-exchange/src/graph/ops/`:
  - `mark_read.rs` and `set_flag.rs`: PATCH `isRead` and `flag`.
  - `move_message.rs` and `copy_message.rs`: return the new id.
  - `delete_message.rs`.
  - `create_message.rs`: MIME draft.
  - `create_folder.rs`, `update_folder.rs`, `delete_folder.rs`,
    `empty_folder.rs`.

  **Check:** Graph variants of the 21.2.5 tests in
  `crates/mrv-exchange/tests/graph_item_operations.rs`.
- [ ] **21.3.6 Commit.** `feat(exchange): graph client with delta sync and throttling`.

### 21.4 Exchange autodiscover

**Outcome:** Typing an Exchange address finds the EWS URL (or chooses Graph for
Microsoft 365) inside the Phase 6 Add Account flow.

- [ ] **21.4.1 Port the request and parser.** Create
  `crates/mrv-accounts/src/autoconfig/exchange/`:
  - `request.rs`: the POX request body; `Content-Type: text/xml; charset=utf-8`
    exactly, because outlook.com requires it.
  - `parse.rs`: `fn read_autodiscover_xml(xml) -> ExchangeConfig`, reading
    `EwsUrl` from `EXCH`, `EXPR` or `EXHTTP` protocols, plus IMAP/SMTP/POP3
    entries, and `RedirectAddr`.

  **Check:** unit tests with captured XML samples in
  `crates/mrv-accounts/tests/fixtures/autodiscover/`.
- [ ] **21.4.2 Race the sources.** `crates/mrv-accounts/src/autoconfig/exchange/discover.rs`:
  `fetch_config_from_exchange(domain, email, creds, confirm)` runs four
  requests in parallel and takes the first success
  (`fetchConfigFromExchange`):
  - `https://autodiscover.<d>/autodiscover/autodiscover.xml`;
  - `https://<d>/autodiscover/autodiscover.xml`;
  - `http://autodiscover.<d>/…`, without credentials, following only an
    https redirect;
  - the `_autodiscover._tcp.<d>` SRV target.

  It uses `first_successful` (6.3.5), adds `crates/mrv-net/src/dns/srv.rs`
  (`SrvResolver` on hickory, sorted by priority then weight), tries OAuth first
  and then Basic, and follows `RedirectAddr` at most twice, authenticating with
  the original address. **Check:** tests with a local HTTP mock for each source
  winning.
- [ ] **21.4.3 Credential safety.** Credentials go to a host from an HTTP
  redirect, an SRV record or an untrusted `RedirectAddr` only after
  `confirm(host)` returns yes. One confirmation is shared per lookup. Hosts in
  `office365.com` and `outlook.com` are trusted
  (`AUTODISCOVERY_SAFE_DOMAINS`). **Check:** test asserts no `Authorization`
  header reaches an unconfirmed host.
- [ ] **21.4.4 Wire into Add Account.** Replace `TODO(phase-21.4.1)` in
  `crates/mrv-accounts/src/autoconfig/discover.rs` (6.3.7) by adding Exchange
  autodiscover to the parallel sources. Results:
  - an EWS URL → an `ews` account;
  - a Microsoft OAuth issuer → a `graph` account.

  The UI shows the protocol, the confirmation dialog, and the Microsoft
  sign-in with the scopes from `OAuth2Providers.sys.mjs` (`EWS_SCOPES` or
  `GRAPH_SCOPES`, with `offline_access`). Port the Exchange cases deferred from
  Phase 6: `test_autoconfigXML.js` `test_ews_exchange_config` and
  `test_graph_exchange_config`, and `test_findConfig.js` `testFindConfigExchange*`
  and `testEWSifyConfig`. **Check:** `account-setup.test.tsx`
  covers both kinds, and `cargo nextest run -p mrv-accounts exchange` runs the ported cases. **Design refs:** `account-connect`, `oauth-waiting`, `dialog`.
- [ ] **21.4.4a Dev host overrides.** So the demo can use autodiscover against
  the fake servers, add `crates/mrv-net/src/dns/dev_hosts.rs`: in debug builds
  only, when `MRV_DEV_HOSTS=host=127.0.0.1:port,…` is set, those names resolve to
  the given address and the `mrv-testkit` test CA is trusted. `mrv dev
  serve-ews` and `serve-graph` print the line to export. **Check:** unit test;
  a release build ignores the variable.
- [ ] **21.4.5 Commit.** `feat(accounts): exchange autodiscover with redirect and credential checks`.

### 21.5 Folder and message sync through the sync engine

**Outcome:** `EwsBackend` and `GraphBackend` (`crates/mrv-sync/src/exchange_backend/ews_backend.rs` and `graph_backend.rs`, the 8.6.1 `imap_backend/` pattern) implement `MailBackend`. Folders,
headers, bodies and every pending op sync both ways.

- [ ] **21.5.1 Add the migration and repository.** Add `2101_remote_item_ids.sql`.
  Create `crates/mrv-store/src/exchange/remote_ids_repo.rs` with
  `link_remote_id`, `message_by_remote_id(folder, id)`,
  `remote_id_for(message, folder)` and `unlink_remote_id`. **Check:**
  `cargo nextest run -p mrv-store remote_ids`.
- [ ] **21.5.2 Folder hierarchy sync.** Create
  `crates/mrv-sync/src/exchange_backend/folder_sync.rs`, shared by both
  backends through a `ExchangeFolderSource` trait. Map distinguished IDs to
  `nsMsgFolderFlags` (inbox, sentitems, drafts, deleteditems, junkemail,
  archive) and store `distinguished_id`. **Check:** test against both fake
  servers.
- [ ] **21.5.3 Message sync.** Create `crates/mrv-sync/src/exchange_backend/message_sync.rs`
  with the `ExchangeMessageSync.cpp` rules:
  - a duplicate create is ignored;
  - an update for an unknown id becomes a create;
  - an update drops the stored body (`body_state = 1`) so it is fetched again;
  - deletes unlink the remote id and remove the location.

  Headers come from `InternetMessageHeaders`, parsed with the Phase 4.3 header
  parser, wrapped with `PreparedMessage::from_headers` and inserted with `IngestBatch::commit` (4.4.4a); read and flag state come from the item. After each sync, run
  the `PostIngestStage` (16.4.1) on new messages, so incoming filters run. **Check:** port
  `test_syncMessagesForFolder.js` scenarios at the backend level in
  `crates/mrv-sync/tests/exchange_message_sync.rs`.
- [ ] **21.5.4 Invalid sync state.** On `SyncStateInvalid`:
  - Clear the folder token.
  - Run a full sync. Ids present locally but not seen again are deleted
    (Graph's deletion candidates).
  - Do the same for EWS `ErrorInvalidSyncStateData`.

  **Check:** `crates/mrv-sync/tests/exchange_token_invalidation.rs`.
- [ ] **21.5.5 Replay pending ops.** `crates/mrv-sync/src/exchange_backend/replay.rs`
  maps each `PendingOpPayload` variant to a client call, called from the
  11.3.4 replayer:
  - set_flags → read and flag;
  - move and copy → relink the new ids, or schedule a folder resync when
    "needs resync";
  - delete → follow `exchange.delete_model`: move to the trash folder
    (default Deleted Items), or `HardDelete` when already in trash or set
    (`test_delete_model_trash_path.js`);
  - append → create_item;
  - folder ops → folder calls;
  - junk → mark_as_junk.

  **Check:** `crates/mrv-sync/tests/exchange_replay.rs` for both backends.
- [ ] **21.5.6 Bodies, status and settings.** Body fetch on demand uses
  `get_mime`. Map `Throttled` waits to `SyncProgress { stage: Throttled }` and
  resyncs to `Resyncing`. Add `features/account-settings/exchange-page/` (Phase 6.7.3 layout) rows:
  protocol (read-only), EWS URL, delete model and trash folder. **Check:**
  component test. **Design refs:** `sync-status`, `settings-row`.
- [ ] **21.5.7 Measure.** `mrv-bench` scenario `exchange_first_sync`: 10k
  messages on the fake EWS server and on the fake Graph server. **Check:** each
  ≤ 60 s; record in `bench/baseline.json`.
- [ ] **21.5.8 Commit.** `feat(sync): ews and graph mail backends`.

### 21.6 Sending through Exchange

**Outcome:** Mail from an Exchange account is sent by the server, saved to Sent
Items once, and goes through the Phase 14 outbox like SMTP mail.

- [ ] **21.6.1 Extend the outgoing transport.** Add `fn saves_to_sent(&self) -> bool { false }`
  to the Phase 14.4.3 `OutgoingTransport` in `crates/mrv-sync/src/outbox/transport.rs`;
  when it returns true the worker skips `save_sent_copy`. Add the Exchange arm
  to `transport_for(account_kind)`. **Check:** existing Phase 14 tests still
  pass.
- [ ] **21.6.2 EWS send.** `ExchangeTransport` for EWS:
  - `CreateItem` with `MessageDisposition::SendOnly`, the MIME base64-encoded,
    Bcc as `BccRecipients`, and the DSN flag (`send_message.rs`).
  - `saves_to_sent()` is false, so the worker's `save_sent_copy` (13.7, 14.4.3) runs as an
    append into Sent Items (`create_item` with `SaveOnly`).

  **Check:** port `test_send.js` for EWS.
- [ ] **21.6.3 Graph send.** `ExchangeTransport` for Graph:
  - create a draft from the MIME;
  - PATCH `bccRecipients` and `isDeliveryReceiptRequested`;
  - POST `send` (Graph's `send_message.rs`).

  `saves_to_sent()` is true, because Graph stores the sent draft in Sent
  Items, so 13.7 is skipped. **Check:** Graph variant of `test_send.js`; assert
  exactly one Sent Items copy.
- [ ] **21.6.4 Errors and retry.** Throttling waits inside the transport. Auth
  failures raise `AccountNeedsAuth` and keep the outbox row. Other errors use
  the outbox retry rules from 14.4. **Check:** fault tests with
  `throttle_next` and a revoked token.
- [ ] **21.6.5 Commit.** `feat(send): send mail through ews and graph`.

## Learning site pages

Site: `learn/phase-21/`. Walkthrough topics:

1. `04-walkthrough/01-thunderbirds-exchange-design.md`: the operation list, error order and the single error line, from `architecture.md`.
2. `04-walkthrough/02-throttle-gate.md`: `ThrottleGate`, EWS `ErrorServerBusy` and Graph 429.
3. `04-walkthrough/03-ews-with-the-ews-crate.md`: building and parsing `SyncFolderItems` and `GetItem`, plus version handling.
4. `04-walkthrough/04-graph-delta-queries.md`: delta paging, delta links and token invalidation.
5. `04-walkthrough/05-vendoring-ms-graph-tb.md`: decision 0052 and the request adapter.
6. `04-walkthrough/06-autodiscover.md`: the four sources, redirects and credential confirmation.
7. `04-walkthrough/07-exchange-as-a-mail-backend.md`: `message_sync.rs`, `replay.rs` and `remote_item_ids`.
8. `04-walkthrough/08-sending-without-smtp.md`: `OutgoingTransport` and the Sent Items rule.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Throttle gate | `crates/mrv-exchange/src/transport/throttle_gate.rs` | One waiter handles, others wait, all retry |
| EWS version | `crates/mrv-exchange/tests/test_server_version.rs` | Default, header update, stored version |
| EWS busy | `crates/mrv-exchange/src/ews/response.rs` | BackOffMilliseconds in fault and message |
| EWS sync and ops | `crates/mrv-exchange/tests/test_sync_*.rs`, `test_item_operations*.rs` | Paging, IPF.Note filter, batches of 10; read, flag, move, copy, delete, junk |
| Graph | `crates/mrv-exchange/src/graph/response.rs`, `tests/test_folder_sync.rs`, `tests/test_token_invalidation.rs` | 429, Retry-After, 410, sync codes; delta paging and reset |
| Autodiscover | `crates/mrv-accounts/tests/exchange_autodiscover.rs` | Sources, redirects, credential safety |
| Backends | `crates/mrv-sync/tests/exchange_message_sync.rs`, `exchange_replay.rs` | Sync rules, op mapping, delete model |
| Send | `crates/mrv-sync/tests/test_send_exchange.rs` | EWS and Graph send, one Sent copy |
| Setup UI | `apps/desktop/src/features/account-setup/account-setup.test.tsx` | Exchange result and confirmation |

Command: `just test` (plus `cargo nextest run -p mrv-exchange -p mrv-sync exchange`)

**Manual checks**

1. `mrv dev serve-ews --seed exchange-basic`, add `user@ews.test` → "Exchange (EWS) found", the folder tree shows Inbox, Drafts, Sent Items, Deleted Items, Junk Email.
2. Mark a message read, flag it, move it to a folder → `mrv dev serve-ews` logs `UpdateItem` and `MoveItem`.
3. Delete a message → it moves to Deleted Items; delete it there → `DeleteItem` with `HardDelete`.
4. Restart the server with `--busy 2` and refresh → `sync-status` shows the retry wait, then success.
5. `mrv dev serve-graph --seed exchange-basic`, add `user@graph.test` → same tree and actions over Graph.
6. Restart the Graph server with `--reject-delta-tokens 1` and refresh → "Resyncing folder", then the same message list with no duplicates.
7. Send a message from each account → it appears once in Sent Items, and the fake server's sent log lists it with the Bcc recipient.
8. With a real Microsoft 365 account (`just smoke-live`) → sync, flag and send work, and Outlook on the web shows the same state.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every Thunderbird test listed above has a ported Rust test that names its source.
- [ ] First sync of 10k messages ≤ 60 s on each fake server; an incremental sync with no changes ≤ 300 ms per folder.
- [ ] Decisions 0052 and 0053 are recorded, and the vendored crate has `ORIGIN.md`.
- [ ] The learning site `learn/phase-21/` builds with `just learn-phase 21`, all 8 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists this phase.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (the `remote_item_ids` table, the `OutgoingTransport` trait, the `vendor/` folder, NTLM in the parking lot).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-21/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 21`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
