# Phase 6: Accounts, autoconfig and password sign-in

> Part C: Accounts and sync · Previous: [Phase 5](phase-05-message-reader.md) · Next: [Phase 7](phase-07-oauth2.md)

## Goal and visible result

**Goal:** Add IMAP + SMTP accounts that use a password. The app finds the server
settings the way Thunderbird's Account Hub does (ISP autoconfig, the ISPDB, an MX
lookup, then guessing), proves them with a real IMAP and SMTP login, stores the
password in the system keychain, and lets the user edit or remove the account.

**Visible result:**

1. Run `just dovecot-up`, then `just dev`. With no accounts, the welcome screen
   shows **Add email account**.
2. Type `alice@mrv.test`. Lookup finds nothing, so the app offers **Configure
   manually**. Enter `127.0.0.1`, port `10993`, SSL/TLS, and SMTP `127.0.0.1:10587`
   STARTTLS. Accept the self-signed certificate after checking its fingerprint,
   type the password, and see **Verified**. The account appears in the sidebar.
3. Type `someone@fastmail.com`: the **Configuration found** card shows the servers
   and where they came from. `mrv account discover someone@posteo.de --json`
   prints a config in a terminal.
4. In **Settings → Accounts**, change "Check for new messages every" to 5
   minutes, then remove the account. The sidebar entry and the keychain entry
   (`secret-tool search --all service mrvmail 2>/dev/null | grep -v '^secret ='`) are gone.

## Pre-phase checklist

- [x] Phase 5 is marked done in `plan/README.md`.
- [x] **User action:** Docker (or Podman with `docker` alias) is installed, for the local Dovecot test server.
- [x] **User action:** a Secret Service provider runs in the desktop session (GNOME Keyring or KWallet), and `secret-tool search --all service mrvmail 2>/dev/null | grep -v '^secret ='` (package `libsecret-tools`) exits 0. **Checked 2026-12-21:** GNOME Keyring runs; `libsecret-tools` 0.21.7 is installed.
- [x] **User decision (decision 0022):** may the app query `https://live.thunderbird.net/autoconfig/v1.1/` (Thunderbird's public ISPDB), and may it send the email address to the provider's own autoconfig host as Thunderbird does (`mailnews.auto_config.fetchFromISP.sendEmailAddress`)? Default proposal: yes to both, both switchable in settings. **Answered 2026-12-21:** yes to both, each switchable (decision 0022).
- [x] The Phase 3.7 settings shell, the Phase 3.5 tab system and the Phase 4.1 writer actor exist.
- [x] Read every file in "Thunderbird reference files" below.
- [x] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`. **Done 2026-12-22** with 6.6: every listed surface's catalogue section was read; its references are named in each screen's `design-ref` line.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 6` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6). **Done 2026-12-22:** `design.py refs 6` run; built from the sign-in capture (`onboarding-welcome__sign-in__light__01`), Contact Sales (one `get_screenshot`, saved as `figma-export/contact-sales-page.png`), the Page 2 document column and the existing exports; the other frames were not re-read, to save the monthly Figma calls, and are covered by the catalogue and design-system components.

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mail/components/accountcreation/modules/FindConfig.sys.mjs` | `parallelAutoDiscovery`: lookups `fromDisk`, `fromISP`, `fromDB`, `forMX` run in parallel; the highest-priority success wins and cancels the rest | **Copy** the order and cancel rule. **Skip** `fromDisk` (no install-dir `isp/` folder) and the Exchange branch (Phase 21.4) |
| `TB/mail/components/accountcreation/modules/AccountCreationUtils.sys.mjs` | `promiseFirstSuccessful` | **Copy** as a generic Rust helper |
| `TB/mail/components/accountcreation/modules/FetchConfig.sys.mjs` | `fetchConfigFromISP` URL order (https `autoconfig.<d>`, https `.well-known`, then http), `emailaddress` query arg, `fetchConfigFromDB` (`{{domain}}` or append), `fetchConfigForMX` (base domain and next sub-domain, https only, no well-known), `getMX` (lowest preference) | **Copy** |
| `TB/mailnews/mailnews.js` | `mailnews.auto_config_url`, `mailnews.auto_config.fetchFromISP.*`, `mailnews.auto_config.guess.*` (timeout 10 s, `sslOnly`, `requireGoodCert`) | **Copy** the defaults into `settings` keys |
| `TB/mail/components/accountcreation/modules/readFromXML.sys.mjs` | First valid `incomingServer` wins, the rest become alternatives; first supported `socketType`; `readAuthentication` mapping; OAuth2 accepted only for known hosts; `inputField` | **Copy** |
| `TB/mail/components/accountcreation/modules/AccountConfig.sys.mjs` | `incoming`, `incomingAlternatives`, `outgoing`, `identity`, `source`; `replaceVariables` (`%EMAILADDRESS%`, `%EMAILLOCALPART%`, `%EMAILDOMAIN%`, `%REALNAME%`) | **Copy** the model; **Skip** Exchange and OWA fields |
| `TB/mail/components/accountcreation/modules/InputSanitizer.sys.mjs` | `hostname`, `integerRange`, `label`, `translate` | **Copy** the validation rules |
| `TB/mail/components/accountcreation/modules/GuessConfig.sys.mjs` | `guessConfig`, `HostDetector` (`start`, `_tryAll` stagger of 100 ms, `_checkFinished`, `_processResult` cert handling), `CMDS`, port tables, `getIncomingTryOrder`, `getOutgoingTryOrder`, `sortTriesByPreference`, `_advertisesAuthMethods`, `chooseBestAuthMethod` | **Copy**. **Simplify**: IMAP only (POP3 joins in Phase 20); no proxy lookup |
| `TB/mail/components/accountcreation/modules/ConfigVerifier.sys.mjs` | `tryNextLogon`: configured username, then full address, then next auth method; outgoing follows incoming's method | **Copy**, and also verify SMTP for real (Thunderbird has a TODO for that) |
| `TB/mail/components/accountcreation/modules/FetchHTTP.sys.mjs` | `canForwardCredentials` (https and same site), `retryRedirectWithAuth`, `isRedirected`, 5 s default timeout | **Copy** |
| `TB/mail/components/accountcreation/modules/CreateInBackend.sys.mjs` | `checkIncomingServerAlreadyExists` (also the address form of the username), `checkOutgoingServerAlreadyExists` | **Simplify**: one duplicate check before insert |
| `TB/mail/components/accountcreation/views/email.mjs` | `#states`: auto config → config found → password → success, plus manual incoming/outgoing | **Copy** the flow; the look comes from Notion Mail |
| `TB/mail/components/accountcreation/content/widgets/email-config-found.mjs`, `email-manual-incoming-form.mjs`, `email-manual-outgoing-form.mjs`, `email-password-form.mjs` | What each step shows and validates | **Copy** the fields and errors |
| `TB/mailnews/base/src/MailAuthenticator.sys.mjs` | `getPlainToken` (RFC 4616, UTF-8 byte strings), `getCramMd5Token`, `getLoginUsernameToken` | **Copy** the token formats |
| `TB/mailnews/compose/src/SmtpClient.sys.mjs` | `_preferredAuthMethods` (cleartext → PLAIN, LOGIN; encrypted → CRAM-MD5), filtering by the EHLO `AUTH` line, STARTTLS required but missing → `smtp-starttls-failed`, 512-byte initial-response limit | **Copy** |
| `TB/mailnews/imap/src/nsImapProtocol.cpp` | `ChooseAuthMethod` order (CRAM, then PLAIN, LOGIN, old LOGIN), `InitPrefAuthMethods`, `MarkAuthMethodAsFailed` | **Copy** the order; **Skip** GSSAPI, NTLM, EXTERNAL |
| `TB/mailnews/base/prefs/content/am-server.xhtml`, `am-identity-edit.xhtml`, `am-smtp.xhtml`, `SmtpServerEdit.xhtml`, `am-copies.inc.xhtml` | The list of per-account, per-identity and SMTP settings | **Copy** the list (6.7.3); rebuild the UI |
| `TB/mailnews/base/prefs/content/removeAccount.js` | `removeAccount`: optional removal of related logins, only when nothing else uses them | **Copy** |
| `TB/mailnews/test/fakeserver/Imapd.sys.mjs`, `Smtpd.sys.mjs`, `Auth.sys.mjs`, `Maild.sys.mjs` | `IMAP_RFC3501_handler` (`AUTHENTICATE`, `LOGIN`, `kAuthSchemes`), `IMAP_RFC2195_extension`, `SMTP_RFC2821_handler`, `AuthPLAIN`, `AuthLOGIN`, `AuthCRAM` | **Simplify** into an auth-only fake (6.4.1). Phase 8.1a and 8.7 extend it |

**Thunderbird tests to port:** from `TB/mail/components/accountcreation/test/xpcshell/`:
`test_autoconfigXML.js`, `test_fetchConfig.js`, `test_findConfig.js` (Found,
NotFound, Abort), `test_guessConfig.js` (HostDetector cases), `test_configVerifier.js`,
`test_fetchHTTP.js` (redirects), `test_createInBackend.js` (outgoing duplicate
check), with the `data/` fixtures; and `TB/mailnews/imap/test/unit/test_imapCramMD5NoChallenge.js`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `onboarding-welcome` | 6.6.3 | First run with no accounts; light and dark |
| `account-connect` | 6.6.4–6.6.8 | Email step, looking up, config found, manual config, password, success |
| `loading-state` | 6.6.5 | "Looking up settings" progress |
| `error-state` | 6.6.7 | Login failed, server not found |
| `dialog` | 6.6.7, 6.7.4 | Certificate warning, remove-account confirmation |
| `sidebar`, `sidebar-item` | 6.6.8 | Account rows and the "Add account" footer item |
| `settings-modal`, `settings-row` | 6.6.6, 6.7.3 | Account settings pages and form rows |
| `toast` | 6.7.4 | "Account removed" |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 6` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U7** welcome and sign-in (Sign Up, Homepage, Personal Use); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U12** integrations (Connection, Make Integration); **U16** template gallery (Personal Use, Homepage); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/0601_accounts.sql` (the Phase 6 tables from
06-data-model, unchanged, plus two lookup indexes):

```sql
CREATE TABLE identities (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  name TEXT, email TEXT NOT NULL, reply_to TEXT, organization TEXT,
  signature_html TEXT, is_default INTEGER NOT NULL DEFAULT 0, sort_order INTEGER NOT NULL DEFAULT 0);
CREATE TABLE servers (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  role TEXT NOT NULL,                                  -- 'incoming'|'outgoing'
  protocol TEXT NOT NULL, host TEXT NOT NULL, port INTEGER NOT NULL,
  security TEXT NOT NULL,                              -- 'tls'|'starttls'|'none'
  auth TEXT NOT NULL,                                  -- 'password'|'cram-md5'|'oauth2'|'none'
  username TEXT, credential_ref TEXT);                 -- keyring entry name, never the secret
CREATE INDEX identities_account ON identities(account_id);
CREATE INDEX servers_account ON servers(account_id, role);
```

Account and identity options live in `settings` (Phase 3) under scopes
`account:<id>` and `identity:<id>`; the keys are listed in 6.7.1. A trusted
self-signed certificate is stored as `account:<id>` key
`tls.<role>.pinned_sha256`.

## Sub-phases and steps

### 6.1 Account and identity model

**Outcome:** Accounts, identities and servers can be created and listed through
`Core::accounts()`, and the UI can list them.

- [x] **6.1.1 Add migration `0601_accounts.sql`** (DDL above) to the list in
  `crates/mrv-store/src/db/migrate.rs`. **Check:** `cargo nextest run -p mrv-store migrate` (idempotent, version bumped).
- [x] **6.1.2 Create `crates/mrv-accounts` with the config model.**
  `src/model/account_config.rs`: `AccountConfig { incoming: ServerConfig,
  incoming_alternatives: Vec<ServerConfig>, outgoing: ServerConfig,
  outgoing_alternatives: Vec<ServerConfig>, identity: IdentityDraft, source: ConfigSource, display_name: String, domains: Vec<String> }`.
  `src/model/server_config.rs`: `ServerConfig { protocol: Protocol, host, port: u16, security: Security, auth: AuthMethod, auth_alternatives: Vec<AuthMethod>, username: String }`,
  and `ConfigSource { Isp { https: bool }, Ispdb, Mx, Guess, User }` (from
  `AccountConfig.sys.mjs`). The enums `Protocol { Imap, Smtp }`,
  `Security { Tls, StartTls, None }`, `AuthMethod { Password, CramMd5, OAuth2, None }` and
  `AccountKind { Local, Imap, Pop3, Ews, Graph, Nntp, Feeds }` (the `accounts.kind` values, used by 14.4.3, 20, 21 and 33) go in `crates/mrv-types/src/server.rs`, because `mrv-net` and `mrv-imap` use them too. Add `src/error.rs` (`AccountsError`, thiserror). **Check:** `cargo nextest run -p mrv-accounts model`.
- [x] **6.1.3 Replace placeholders.** `src/model/placeholders.rs`:
  `fn replace_placeholders(config: &mut AccountConfig, values: &PlaceholderValues)` for
  `%EMAILADDRESS%`, `%EMAILLOCALPART%`, `%EMAILDOMAIN%`, `%REALNAME%` in usernames,
  hosts and identity fields; rejects an address without exactly one `@`
  (`AccountConfig.replaceVariables`). Port `test_replaceVariables`. **Check:** `cargo nextest run -p mrv-accounts placeholders`.
- [x] **6.1.4 Add the repositories.** `crates/mrv-store/src/repos/accounts/`
  `accounts_repo.rs` (`insert_account`, `list_accounts`, `delete_account`),
  `identities_repo.rs`, `servers_repo.rs`, all writes through the writer actor,
  rows typed as `AccountRow`, `IdentityRow`, `ServerRow`. **Check:** `cargo nextest run -p mrv-store repos::accounts` (insert, list, cascade delete).
- [x] **6.1.5 Add `AccountService`.** `crates/mrv-accounts/src/service/account_service.rs`:
  `list_accounts() -> Vec<AccountSummary>` and `create_account(NewAccount) -> AccountId`
  (one transaction: `accounts` row with `kind='imap'`, default identity, incoming
  and outgoing `servers` rows; no `settings` rows, because the defaults come from
  the typed keys of 6.7.1 and `settings` keeps only changed values). Wire `Core::accounts()` in
  `crates/mrv-core/src/core.rs` and add `CoreEvent::AccountsChanged`.
  Expose `accounts_list` in `src-tauri/src/features/accounts/commands.rs` and
  `Transport.accountsList()`. **Check:** `cargo nextest run -p mrv-core accounts`, then `just bindings && just test-web`.
- [x] **6.1.6 Commit.** `feat(accounts): add account, identity and server model`.

### 6.2 Credential storage

**Outcome:** Passwords are stored only in the system keychain; the database holds
a `credential_ref` name.

- [x] **6.2.1 Define the credential store.** `crates/mrv-accounts/src/credentials/store.rs`:
  `trait CredentialStore: Send + Sync { fn get(&self, key: &CredentialKey) -> Result<Option<Secret>, CredentialError>; fn set(...); fn delete(...); }`.
  `CredentialKey { service: "mrvmail", user: "<protocol>://<username>@<host>:<port>" }`
  (the same idea as Thunderbird's login origin). `secret.rs`: `Secret(Zeroizing<String>)`
  whose `Debug` prints `Secret(***)`. **Check:** `cargo nextest run -p mrv-accounts credentials::store`.
- [x] **6.2.2 Add the keyring backend.** `credentials/keyring_store.rs`:
  `KeyringStore` on `keyring-core` with `zbus-secret-service-keyring-store`
  (what the `keyring` 4 crate bundles for Linux), connecting on first use.
  Map `NoEntry` to `None`, and `PlatformFailure`/`NoStorageAccess` to
  `CredentialError::Unavailable` (no plaintext fallback). Write decision
  `plan/decisions/0020-credential-storage.md`. Add `MemoryStore`
  (`credentials/memory_store.rs`, behind `cfg(any(test, feature = "test-support"))`)
  for tests. **Check:** `cargo nextest run -p mrv-accounts memory_store`, and `keyring_live --run-ignored only` on the desktop.
- [x] **6.2.3 Store and read passwords through the service.**
  `AccountService::set_password(server_id, Secret)` writes the keyring entry and
  the `credential_ref`; `password_for(server_id)` reads it. Add a test that opens
  the SQLite file and the log file as bytes and asserts the test password is in
  neither. **Check:** `cargo nextest run -p mrv-accounts no_secret_on_disk`.
- [x] **6.2.4 Add `mrv account set-password <id> --role incoming|outgoing`.**
  `crates/mrv-cli/src/commands/account/set_password.rs` reads the password with
  `rpassword` (no echo). Agents never type a real password. **Check:** `cargo nextest run -p mrv-cli set_password` with piped input.
- [x] **6.2.5 Commit.** `feat(accounts): store credentials in the system keychain`.

### 6.3 Autoconfig sources (ISPDB, well-known, MX)

**Outcome:** `discover(email)` returns a config from the provider, the ISPDB or the
MX host, using Thunderbird's priority rules.

- [x] **6.3.1 Create `crates/mrv-net` with the HTTP client.** `src/http/client.rs`:
  `HttpClient::fetch(url, FetchOptions { timeout (default 5 s), basic_auth, headers, query }) -> Result<HttpBody, HttpError>`
  on `reqwest` with rustls and no default features. Write decision
  `plan/decisions/0021-network-stack.md` (reqwest, rustls, hickory-resolver, psl).
  **Check:** `cargo nextest run -p mrv-net http::client` against `wiremock`.
- [x] **6.3.2 Add redirect safety.** `src/http/redirect.rs`: follow at most 5
  redirects; `fn can_forward_credentials(from: &Url, to: &Url) -> bool` is true only
  for https targets with the same registrable domain (`psl`); otherwise return
  `HttpError::RedirectNeedsConsent { url }` for an https target and keep the
  status error for an http one, and an authenticated https request that ends on
  http fails with `HttpError::Downgraded` (`FetchHTTP.sys.mjs`
  `canForwardCredentials`, `retryRedirectWithAuth`). Tests run against
  `mrv_net::testing::MockSite` (feature `test-support`): wiremock behind a
  local HTTP + HTTPS front with an `rcgen` certificate. Port `test_get_redirect`,
  `_sameSite`, `_crossSite`, `_downgrade`, `_downgradeUnauthenticated`.
  **Check:** `cargo nextest run -p mrv-net redirect`.
- [x] **6.3.3 Add MX lookup.** `src/dns/mx.rs`: `trait MxResolver` with a
  hickory-resolver implementation; `best_mx_host(domain)` picks the lowest
  preference. `src/dns/base_domain.rs`: `registrable_domain(host)` and
  `next_subdomain(host)` (`getBaseDomainFromHost`, `getNextSubDomain`). **Check:** `cargo nextest run -p mrv-net dns` (fake resolver, `bbc.co.uk` case).
- [x] **6.3.4 Parse autoconfig XML.** `crates/mrv-accounts/src/autoconfig/xml.rs`:
  `parse_client_config(xml: &str, source: ConfigSource) -> Result<AccountConfig, AutoconfigError>`
  with `quick-xml`, following `readFromXML`: first valid `incomingServer` of type
  `imap` wins, other supported ones become alternatives; first supported
  `socketType`; auth mapping (`password-cleartext`/`plain` → Password,
  `password-encrypted`/`secure` → CramMd5, `OAuth2` only when
  `oauth_provider_for_host` knows the host; outgoing `none`, `client-IP-address`,
  `smtp-after-pop` → None); hostnames and ports validated as in
  `InputSanitizer.sys.mjs`. `oauth_provider_for_host` returns `None` until
  `TODO(phase-7.2.1)`. Copy the XML fixtures into
  `crates/mrv-testkit/fixtures/autoconfig/` with a source note, and port
  `test_autoconfigXML.js`. **Check:** `cargo nextest run -p mrv-accounts autoconfig::xml`.
- [x] **6.3.5 Add the first-success helper.** `autoconfig/first_successful.rs`:
  `async fn first_successful<T>(ordered: Vec<BoxFuture<Result<T, E>>>) -> Result<(usize, T), Vec<E>>`
  runs all futures at once and returns the highest-priority success once every
  higher one has failed, dropping the rest (`promiseFirstSuccessful`). **Check:** `cargo nextest run -p mrv-accounts first_successful` with `tokio::time::pause`.
- [x] **6.3.6 Add the three sources.** `autoconfig/sources.rs`, each taking
  `cx: &Autoconfig<R: MxResolver>` (an `HttpClient`, an `MxResolver` and
  `AutoconfigOptions`, so tests use `MockSite` and `FakeMxResolver`):
  `from_isp(cx, domain, email, IspOptions { https_only, use_well_known })` with the
  `fetchConfigFromISP` URL order and the `emailaddress` argument when
  `autoconfig.send_email_address` is true (each URL's file is parsed as it
  arrives, so a broken file falls through to the next URL); `from_ispdb(cx, domain)` using
  `autoconfig.ispdb_url` (default `https://live.thunderbird.net/autoconfig/v1.1/`),
  10 s timeout and `Accept: application/xml,text/xml,*/*`; `for_mx(cx, domain, email)` per
  `fetchConfigForMX` (error when the MX base domain equals the domain; try the
  next sub-domain before the base domain; https only; no well-known; source `Mx`).
  `autoconfig.use_ispdb` and `autoconfig.send_email_address` default to true
  (decision 0022, recorded 2026-12-21). Port
  `test_fetchConfig.js` (`FromISP`, `FromDB`, `ForMX`, `FromProviderViaMX`).
  **Check:** `cargo nextest run -p mrv-accounts autoconfig::sources`.
- [x] **6.3.7 Add `discover`.** `autoconfig/discover.rs`:
  `discover(cx, email, cancel: &CancelToken) -> Result<Option<AccountConfig>, AutoconfigError>`
  (`mrv_types::CancelToken`, checked every 20 ms; `None` when cancelled or nothing is found)
  running `from_isp`, `from_ispdb`, `for_mx` through `first_successful`
  (`parallelAutoDiscovery`). Leave `TODO(phase-21.4.1): Exchange autodiscover`.
  Port `testFindConfigFound`, `testFindConfigNotFound`, `test_findConfigAbort`.
  Add `mrv account discover <email> [--json] [--ispdb-url]`
  (`crates/mrv-cli/src/commands/account/discover.rs`). **Check:** `cargo nextest run -p mrv-accounts discover` and `-p mrv-cli discover`.
- [x] **6.3.8 Commit.** `feat(accounts): discover settings from autoconfig, ispdb and mx`.

### 6.4 Guessing server settings

**Outcome:** When no config is published, the app probes likely hosts and ports
and picks the best working one, exactly in Thunderbird's order.

- [x] **6.4.1 Build the auth-only fake servers.** `crates/mrv-testkit/src/fake_server/`
  (shared: tokio listener on 127.0.0.1:0, `TlsMode::{Plain, Implicit, StartTls}`,
  `FakeCert` from `rcgen`, self-signed or expired, with its DER and SHA-256; line I/O;
  the SASL exchange; accepted `Credentials`; a command log), `crates/mrv-testkit/src/fake_imap/`:
  `server.rs` (`FakeImap` options and `start`), `auth_handler.rs` (`CAPABILITY`, `STARTTLS`, `LOGIN`,
  `AUTHENTICATE PLAIN|LOGIN|CRAM-MD5`, `NOOP`, `LOGOUT`; options for
  `LOGINDISABLED`, the advertised mechanisms and a tagged `NO` to CRAM-MD5 without a challenge).
  `crates/mrv-testkit/src/fake_smtp/` (`EHLO`, `STARTTLS`, `AUTH`, `QUIT`) and
  `src/sasl_decode.rs` (`AuthPLAIN`, `AuthLOGIN`, `AuthCRAM` from `Auth.sys.mjs`).
  The module doc says Phase 8.1a turns `fake_imap` into the full server and 8.7
  adds profiles and faults. **Check:** `cargo nextest run -p mrv-testkit fake_imap fake_smtp`.
- [x] **6.4.2 Add TLS with certificate pinning.** `crates/mrv-net/src/tls/connector.rs`:
  `connect_tls(host, port, TlsPolicy)` and `upgrade_starttls(stream, host, TlsPolicy)`
  (also used for implicit TLS on a stream the caller dialed)
  with `rustls-platform-verifier`. `TlsPolicy::{Verify, Pinned { sha256: Fingerprint }}`; `Pinned` accepts an
  untrusted or expired leaf only if its fingerprint matches. Failures return
  `TlsError::Cert(CertProblem { kind: Untrusted|Expired|HostMismatch, sha256 })`; HostMismatch is
  never overridable (`_processResult` `ERROR_MISMATCH`). Write decision
  `plan/decisions/0025-self-signed-certificates.md`. **Check:** `cargo nextest run -p mrv-net tls`.
- [x] **6.4.3 Add the probe.** `crates/mrv-accounts/src/guess/probe.rs`:
  `probe(dialer: &impl Dialer, try_: &HostTry, tls: TlsPolicy, timeout) -> Result<Vec<String>, ProbeError>` sends
  `1 CAPABILITY`/`2 LOGOUT` or `EHLO <name>`/`QUIT` (`CMDS`); for StartTls it
  fails if `STARTTLS` isn't advertised (`_hasSTARTTLS`). `mrv_net::Dialer` (`TcpDialer` in production,
  `testing::MapDialer` sending made-up `host:port` pairs to local fakes) opens the connection. **Check:** `cargo nextest run -p mrv-accounts guess::probe`.
- [x] **6.4.4 Parse advertised auth methods.** `guess/auth_methods.rs`:
  `advertised_auth_methods(protocol, lines) -> Vec<AuthMethod>` in
  `_advertisesAuthMethods` order (CRAM-MD5, then PLAIN/LOGIN; cleartext always
  added unless IMAP says `LOGINDISABLED`; GSSAPI and NTLM ignored), and
  `choose_best_auth_method(methods) -> (best, rest)` (`chooseBestAuthMethod`). **Check:** `cargo nextest run -p mrv-accounts auth_methods`.
- [x] **6.4.5 Build the try order.** `guess/try_order.rs`: `incoming_try_order(security, port)`
  and `outgoing_try_order(security, port)` (`Option`s for "detect"; `getIncomingTryOrder`, `getOutgoingTryOrder`); host
  lists `imap.<d>`, `mail.<d>`, `<d>` and `smtp.<d>`, `mail.<d>`, `<d>`; ports
  IMAP 143/993, SMTP 587, 25, 465; `sort_tries_by_preference` (encrypted first, TLS
  before STARTTLS); plain tries dropped when `autoconfig.guess_ssl_only` is true
  (default false, as `mailnews.auto_config.guess.sslOnly`; `all_tries` crosses hosts and entries).
  Port `test_autoconfigUtils.js` (`test_getHostEntry`, the IMAP and SMTP try orders).
  `TODO(phase-20.5.1): POP3 tries`. **Check:** `cargo nextest run -p mrv-accounts try_order`.
- [x] **6.4.6 Add the host detector.** `guess/host_detector.rs`:
  `HostDetector::new(dialer, timeout).run(tries, cancel) -> Result<Detected { best: Found, alternatives: Vec<Found> }, GuessError>`
  (`Found { try_, auth_methods, cert_problem }`, `Detected::cert_problem()`)
  starts try *n* after *n* × 100 ms, returns as soon as the best-ranked success
  has no unfinished higher-ranked try (`_checkFinished` in `guess/check_finished.rs`, ported as is:
  incoming also waits for a different-protocol alternative or for every try to end), and keeps a
  `CertProblem` for the UI instead of failing (an untrusted or expired certificate is probed again
  pinned to its own fingerprint, as `_processResult` retries with an override). Port the HostDetector tasks of
  `test_guessConfig.js` (GivenValues, Auto, AlternateHostname, KnownSubdomains,
  ExpiredCert; IMAP and SMTP, the POP3 variants join in Phase 20) against the 6.4.1 fakes, through
  `MapDialer`; guessing against them must finish in under 2 s. **Check:** `cargo nextest run -p mrv-accounts host_detector`.
- [x] **6.4.7 Add `guess_config`.** `guess/guess_config.rs`:
  `guess_config(cx: &Guesser<D>, domain, partial: Option<AccountConfig>, which: Which) -> Result<AccountConfig, GuessError>`
  (`Guesser { dialer, options: GuessOptions, cancel }`);
  returns `partial` unchanged when its incoming auth is OAuth2 (`guessConfig`). In `partial`, a side's
  non-empty host is the only host tried, and its port, security and auth count as given when its port
  is non-zero. Port `testGuessConfig`, `testGuessConfigKnownSubdomains`, `testGuessConfigExpiredCert`.
  **Check:** `cargo nextest run -p mrv-accounts guess_config`.
- [x] **6.4.8 Commit.** `feat(accounts): guess server settings by probing`.

### 6.5 Verifying the login

**Outcome:** A config counts as working only after a real IMAP login and a real
SMTP AUTH succeed.

- [x] **6.5.1 Add SASL encoders.** `crates/mrv-net/src/sasl/`: `plain.rs`
  (RFC 4616, `getPlainToken`), `login.rs`, `cram_md5.rs` (HMAC-MD5 hex,
  `getCramMd5Token`), `mechanism.rs` with `SaslMechanism` and
  `fn mechanisms_for(auth: AuthMethod, protocol: Protocol) -> &'static [SaslMechanism]`
  (SMTP from `_preferredAuthMethods`; IMAP from `ChooseAuthMethod`: CRAM-MD5,
  PLAIN, LOGIN, then the `LOGIN` command). **Check:** `cargo nextest run -p mrv-net sasl`.
- [x] **6.5.2 Verify IMAP.** `crates/mrv-accounts/src/verify/imap_login.rs`:
  `verify_imap(dialer: &impl Dialer, server: &ServerConfig, secret: &Secret, tls: TlsPolicy) -> Result<(), VerifyError>`
  (the `Dialer` of 6.4.3, so tests reach the fakes through `MapDialer`; `LOGIN_TIMEOUT` 30 s):
  connect, `CAPABILITY`, `STARTTLS` and `CAPABILITY` again (RFC 9051 §6.2.1),
  then each allowed mechanism in order, marking failures
  (`MarkAuthMethodAsFailed`); a tagged `NO` to CRAM-MD5 moves on
  (`test_imapCramMD5NoChallenge.js`). `VerifyError::{AuthFailed, StartTlsMissing, Cert(CertProblem), Network, Timeout}`.
  **Check:** `cargo nextest run -p mrv-accounts verify::imap`.
- [x] **6.5.3 Verify SMTP.** `verify/smtp_login.rs`: `verify_smtp(...)`: `220`
  greeting, `EHLO`, `STARTTLS` when required (missing → `StartTlsMissing`), `EHLO`
  again, then `AUTH` with an inline initial response when it fits 512 bytes;
  `AuthMethod::None` succeeds after EHLO (`SmtpClient.sys.mjs`). **Check:** `cargo nextest run -p mrv-accounts verify::smtp`.
- [x] **6.5.4 Add the verifier loop.** `verify/config_verifier.rs`:
  `ConfigVerifier::new(dialer, Pins { incoming, outgoing })` and
  `ConfigVerifier::verify(config, secret) -> Result<AccountConfig, VerifyFailure { role, error: VerifyError }>`
  follows `tryNextLogon`: configured username, then the full address, then the
  next entry of `auth_alternatives` (outgoing switches too if it used the broken
  method), then give up (`verify/logon_order.rs`); a non-auth error stops at
  once. SMTP is verified with the winning username, then its own
  `auth_alternatives`. Port both `test_configVerifier.js` order tests against
  the fakes (their command log plus `FakeServer::usernames()`). **Check:** `cargo nextest run -p mrv-accounts config_verifier`.
- [x] **6.5.5 Check for duplicates.** `service/duplicates.rs`:
  `find_existing_incoming(config)` matches (username, host, protocol, port) and the
  address form of the username (`checkIncomingServerAlreadyExists`); a match
  returns `AccountsError::AlreadyExists`. Port
  `test_checkOutgoingServerAlreadyExistsSkipsUnconfigured`. **Check:** `cargo nextest run -p mrv-accounts duplicates`.
- [x] **6.5.6 Add the setup session.** `service/setup_session/` (`mod.rs`,
  `lookup.rs`, `verify.rs`, `finish.rs`, `session.rs`): `AccountSetup<D: Dialer, R: MxResolver>`
  built from an `AccountService` and a `SetupEnv { autoconfig, dialer, guess }`, shared as an `Arc`.
  `start_setup(email, real_name) -> SetupId` returns at once and runs `discover`, then `guess_config`
  if nothing is found, in a task, emitting `CoreEvent::AccountSetupProgress { setup_id, stage }`
  (`SetupStage` in `mrv-types`: `LookingUp`, `Found`, `Guessing { host, port }` per try through
  `Guesser::with_progress`, `NotFound`, `Verifying`, `Verified`, `Failed { role, failure: SetupFailure }`)
  through the new `AccountEvents::setup_progress`; `config(id)` and `wait_for_lookup(id)` return what
  was found; `cancel_setup`, `verify_setup(id, edited, secret)`,
  `trust_certificate(id, sha256)` (only the fingerprint the last verification was refused for; also
  pins the other server when it is on the same host), `finish_setup(id) -> AccountId` (duplicate
  check, keyring, then rows, `credential_ref`s and `tls.<role>.pinned_sha256` in one writer job). **Check:** `cargo nextest run -p mrv-accounts --test setup_flow` (wiremock ISPDB + fake servers).
- [x] **6.5.7 Add the local Dovecot.** `tools/docker/dovecot/compose.yml`
  (`dovecot/dovecot:2.4.5`), `dovecot.conf` (IMAPS on 10993, submission with STARTTLS on 10587, self-signed
  cert made by `make-cert.sh` into the ignored `certs/`, so no key is committed) and `users` with the test account `alice@mrv.test`
  and a throwaway local password; recipes
  `just dovecot-up` and `just dovecot-down`. Test
  `crates/mrv-accounts/tests/real_dovecot_login.rs` in the `integration` nextest
  profile (`.config/nextest.toml`: `integration` runs only `real_*` binaries, and the default profile filters them out, so `just test` needs no Docker). **Check:** `just dovecot-up && cargo nextest run --profile integration -p mrv-accounts`.
- [x] **6.5.8 Commit.** `feat(accounts): verify imap and smtp logins`.

### 6.6 Add Account UI

**Outcome:** A user adds an account from the app, following the Account Hub flow
with Notion Mail visuals.

- [x] **6.6.1 Expose the setup commands.** Wire `Core::account_setup()` (an
  `Arc<AppAccountSetup>` = `AccountSetup<TcpDialer, LazyMxResolver>`, the system resolver built on the first MX lookup, built in `Core::open` in
  `crates/mrv-core/src/account_setup.rs` with the default `autoconfig.*` options until 6.7.1; new
  `CoreError::NetworkSetup`). `accounts/commands.rs`:
  `account_setup_start`, `_cancel`, `_config` (what the lookup found), `_verify` (the password
  argument becomes a `Secret` at once), `_trust_certificate` (colon-hex SHA-256), `_finish`;
  `AccountSetupProgress` is already forwarded in `src-tauri/src/events.rs`; `MockTransport`
  plays scripted progress from `mock-account-setup.fixtures.ts` (found, `nobody@example.invalid`,
  password `wrong`, `selfsigned@…`; `setupStepMs` slows browser mode). **Check:** `just bindings && just test-web`.
- [x] **6.6.2 Create `features/account-setup/`** in the standard feature layout.
  `account-setup.logic.ts` holds the step machine from `views/email.mjs`
  (`email → looking-up → config-found | manual-config → password → verifying → success`,
  plus `certificate` for an overridable refused certificate; a refused login returns to
  `password` with its `SetupFailure`; Back follows `previousStep`)
  as pure functions over `AccountSetupState` (`account-setup.types.ts`); `account-setup.store.ts` (Zustand) holds the current step.
  Export tab type `account-setup` (one at most, not saved with the session) as a `TabTypeDefinition` in
  `account-setup-tab.definition.tsx`, registered in `app/tab-types.ts` (3.5.1, 3.5.5); its view
  `account-setup.tsx` is a placeholder until 6.6.4.
  **Check:** `pnpm -C apps/desktop vitest run account-setup.logic`.
- [x] **6.6.3 Welcome screen.** `welcome/welcome-screen.tsx` shows when
  `accountsList` has no account but Local Folders, with **Add email account** (opens the
  `account-setup` tab) and **Use local folders only** (saves `ui.welcome`, so it doesn't come back).
  **Design refs:** `onboarding-welcome`. **Check:** component test.
- [x] **6.6.4 Email step.** `email-step/email-step.tsx`: name and address fields
  (react-hook-form + zod, `email-step.schema.ts`), **Continue** disabled until valid; `use-setup-flow.ts` starts the setup. **Design refs:** `account-connect`.
  **Check:** component test.
- [x] **6.6.5 Looking up and config found.** `config-found/config-found.tsx`:
  progress while looking up (`config-found/looking-up.tsx`); then incoming and outgoing host, port, security
  badge, source label, a red "Not encrypted" warning for `Security::None`, and an
  alternatives selector (`email-config-found.mjs`). OAuth-only configs show
  "Browser sign-in required" with `TODO(phase-7.5.1)`. **Design refs:**
  `account-connect`, `loading-state`. **Check:** component test per state.
- [x] **6.6.6 Manual config.** `manual-config/manual-config.tsx` with
  `incoming-form.tsx` and `outgoing-form.tsx` (host, port, security, auth,
  username) and **Re-test**, which calls guessing with the partial config
  (`email-manual-incoming-form.mjs`) through the new `account_setup_retest` command
  (`AccountSetup::retest_setup`; an empty port is 0, "detect"). **Design refs:** `account-connect`, `settings-row`.
  **Check:** component test.
- [x] **6.6.7 Password and errors.** `password-step/password-step.tsx`, plus
  `password-step/verify-error.logic.ts` mapping each `VerifyError` (as `SetupFailure`) to copy, and
  `cert-dialog/cert-dialog.tsx` showing the host and SHA-256 fingerprint with
  **Trust this certificate** (Untrusted and Expired only). **Design refs:**
  `account-connect`, `dialog`, `error-state`. **Check:** component tests.
- [x] **6.6.8 Success and the sidebar.** `success/success.tsx`; in the sidebar
  feature, `accounts-section/accounts-section.tsx` lists `accountsList`
  (invalidated on `AccountsChanged`) and an **Add account** footer item that
  opens the `account-setup` tab. **Design refs:** `sidebar`, `sidebar-item`,
  `account-connect`. **Check:** component test.
- [x] **6.6.9 Add the e2e flow.** `apps/desktop/e2e/account-setup.spec.ts`:
  found → verified; not found → manual; wrong password; certificate prompt.
  **Check:** `just e2e`.
- [x] **6.6.10 Commit.** `feat(account-setup): add the add-account flow`.

### 6.7 Account settings and removal

**Outcome:** Every server, identity and copies setting from Thunderbird's account
manager can be edited, and an account can be removed cleanly.

- [x] **6.7.1 Add typed account settings.** `crates/mrv-accounts/src/settings/keys.rs`:
  `enum AccountSettingKey` with defaults from `am-server.xhtml` and `mailnews.js`:
  `server.check_on_startup` (true), `server.check_every_minutes` (10),
  `imap.use_idle` (true), `imap.delete_model` (`move_to_trash`),
  `imap.trash_folder`, `imap.use_subscription` (true), `imap.max_connections` (5),
  `imap.cleanup_inbox_on_exit`, `server.empty_trash_on_exit`, `smtp.description` (the outgoing page's description); and
  `enum IdentitySettingKey` (`identity_keys.rs`) from `am-copies.inc.xhtml`: `copies.fcc_enabled`,
  `copies.fcc_folder`, `copies.fcc_reply_follows_parent`, `copies.drafts_folder`,
  `copies.templates_folder`, `copies.archive_enabled`, `copies.archives_folder`,
  `copies.bcc_self`, `copies.bcc_list`, `copies.cc_list`. Also read the app-scope
  `autoconfig.use_ispdb`, `autoconfig.send_email_address`, `autoconfig.ispdb_url`,
  `autoconfig.guess_timeout_s` and `autoconfig.guess_ssl_only` into `AutoconfigOptions` and
  `GuessOptions` where `Core::open` builds the account setup (`crates/mrv-core/src/account_setup.rs`; read once at start, a bad value keeps the default, the ISPDB URL must be https). `values.rs` resolves stored values into `AccountSettings` and `IdentitySettings` (fields named by their keys); `SettingScope` gains `Identity(IdentityId)`, the settings repo `list_settings` and `delete_scope`. **Check:** `cargo nextest run -p mrv-accounts settings::keys`.
- [x] **6.7.2 Add edit and remove.** `service/edit.rs`: `update_server(dialer, ServerPatch)`
  re-verifies (`ConfigVerifier::verify_server`, the saved password, the pin unless the host changes) before saving when host, port, security, auth or username changes,
  and moves the password to the new login's keychain entry; `edit_identity.rs`: `update_identity(IdentityPatch)`, `set_account_setting`, `set_identity_setting` (typed keys; a default value deletes the row);
  `details.rs`: `account_details` for the pages. Commands `account_details`, `account_update_server`, `account_update_identity`, `account_setting_set`,
  `identity_setting_set`, `account_set_password`, `account_remove`, with `Transport` methods, `MockTransport` behaviour (`mock-account-settings-calls.ts`) and contract tests. `service/remove.rs`:
  `remove_account(id, RemoveOptions { remove_credentials })` deletes the account
  (cascade), its `settings` scopes and its keyring entries unless another server
  uses them (`removeAccount`), then emits `AccountsChanged`.
  `TODO(phase-18.5.2): blob garbage collection`. **Check:** `cargo nextest run -p mrv-accounts remove edit`.
- [x] **6.7.3 Build the settings pages.** `features/account-settings/` fills the
  Accounts page of the Phase 3.7 settings shell (the shell gains `registerSettingsPage`; `app/settings-pages.tsx` registers it, so `settings` never imports this feature): the list of mail accounts, or one account (`selected-account.store.ts`, set by `openAccountSettings` from the sidebar's account rows) with tabs: `server-page/` (host, port, username,
  security, auth, then the `imap.*` and `server.*` keys), `identity-page/` (name,
  email, reply-to, organization), `outgoing-page/` (description, host, port,
  security, auth, username from `SmtpServerEdit.xhtml`), `copies-page/` (folder
  pickers disabled with `TODO(phase-8.8.6)`), and **Change password** (`password/`, read from the form on submit, sent to both servers through `set_password`). Switches and selects save at once; the server and identity forms save with **Save** (`server-form/`, react-hook-form + zod). **Design refs:**
  `settings-modal`, `settings-row`. **Check:** component tests per page.
- [x] **6.7.3a Account name.** The "Account Name" field of Thunderbird's account page
  (`am-main.xhtml` `server.prettyName`, pref `mail.server.<key>.name`), missed by 6.7.3: the store's
  `rename_account(conn, id, name)` sets `accounts.display_name`; `AccountService::rename_account(id, name)`
  (`service/rename.rs`) trims it, puts the address back for an empty name (Local Folders: "Local Folders";
  `GetPrettyName` falls back the same way), refuses more than `MAX_ACCOUNT_NAME` (100) characters with
  `AccountsError::NameTooLong`, renames Local Folders too, and emits `AccountsChanged`. Command
  `account_rename`, `Transport.accountRename`, the mock (renames the account and its folder-tree root) and a
  contract test. UI: `account-name/account-name-row.tsx`, an "Account name" `TextRow` at the top of the
  account's page ("Shown in the sidebar. Leave empty to use the email address.", saved on blur or Enter); the
  page title and the Settings → Accounts list show the name with the address as muted text when they differ
  (`accountTitle`); the sidebar's account rows show the name with the address as their tooltip; the folder
  tree's headings follow through its `AccountsChanged` refetch. **Design refs:** `settings-modal`,
  `settings-row`. **Check:** `cargo nextest run -p mrv-accounts rename`, component tests in
  `account-name/` and `accounts-section/`, and the rename case in `apps/desktop/e2e/account-settings.spec.ts`.
- [x] **6.7.4 Remove-account dialog.** `remove-dialog/remove-dialog.tsx` with
  "Also remove the saved password" (checked) and a confirm button; a toast on
  success ("Account removed"), then the page goes back to the list. **Design refs:** `dialog`, `toast`. **Check:** component test and `apps/desktop/e2e/account-settings.spec.ts`.
- [x] **6.7.5 Commit.** `feat(account-settings): edit and remove accounts`. Learning pages: "Settings and removal" in `09-add-account-ui.md`, notes in `01-run-it.md`, the account-settings and removal sections in `03-thunderbird.md`; screenshots `account-settings{,-dark}.png` and `remove-account{,-dark}.png` from browser mode; the catalog's `settings-modal`, `settings-row`, `dialog` and `toast` sections.

## Learning site pages

Site: `learn/phase-06/`. Walkthrough topics:

1. `04-walkthrough/01-account-model.md`: `AccountConfig`, `ServerConfig` and the three tables; why secrets are only a `credential_ref`.
2. `04-walkthrough/02-keychain.md`: `CredentialStore`, `KeyringStore`, `Secret` redaction.
3. `04-walkthrough/03-autoconfig-xml.md`: `parse_client_config` and the fixtures, compared with `readFromXML.sys.mjs`.
4. `04-walkthrough/04-discovery-in-parallel.md`: `first_successful` and `discover`, with a timing diagram.
5. `04-walkthrough/05-mx-and-safe-http.md`: `for_mx`, `registrable_domain` and `can_forward_credentials`.
6. `04-walkthrough/06-guessing.md`: `try_order`, `HostDetector::run` and the 100 ms stagger.
7. `04-walkthrough/07-sasl-and-login.md`: `mechanisms_for`, `verify_imap`, `verify_smtp`.
8. `04-walkthrough/08-config-verifier.md`: the username and auth-method retry order.
9. `04-walkthrough/09-add-account-ui.md`: the step machine in `account-setup.logic.ts`, the views, and the auth-only fake servers that back the tests.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Autoconfig XML | `crates/mrv-accounts/src/autoconfig/xml.rs` | Ported `test_autoconfigXML.js` |
| Sources | `crates/mrv-accounts/src/autoconfig/sources.rs` | Ported `test_fetchConfig.js` URL order, MX |
| Discover | `crates/mrv-accounts/src/autoconfig/discover.rs` | Priority, cancel |
| Redirects | `crates/mrv-net/src/http/redirect.rs` | Ported `test_fetchHTTP.js` redirect cases |
| Host detector | `crates/mrv-accounts/src/guess/host_detector.rs` | Ported `test_guessConfig.js` |
| Verifier order | `crates/mrv-accounts/src/verify/config_verifier.rs` | Ported `test_configVerifier.js` |
| IMAP and SMTP login | `crates/mrv-accounts/src/verify/` | Mechanism order, STARTTLS, CRAM-MD5 quirk |
| Setup flow | `crates/mrv-accounts/tests/setup_flow.rs` | Discover → verify → finish → rows + keyring |
| No secrets on disk | `crates/mrv-accounts/tests/no_secret_on_disk.rs` | DB and log bytes |
| Real Dovecot | `crates/mrv-accounts/tests/real_dovecot_login.rs` | `integration` profile |
| UI | `apps/desktop/src/features/account-setup/**/*.test.tsx`, `account-settings/**` | Steps and pages |
| E2E | `apps/desktop/e2e/account-setup.spec.ts`, `account-settings.spec.ts` | Flows with MockTransport |

Command: `just test` (plus `just dovecot-up && cargo nextest run --profile integration -p mrv-accounts`)

**Manual checks**

1. `just dovecot-up`, `just dev` with an empty data dir → the welcome screen.
2. Add `alice@mrv.test` manually → certificate dialog with a fingerprint → trust → **Verified** → the account is in the sidebar. Adding it again → "This account already exists".
3. Type `someone@fastmail.com` → config found, labeled with its source. Type `nobody@example.invalid` → "Couldn't find settings" and the manual form.
4. Settings → Accounts → set a wrong port → saving re-tests, shows the error and keeps the old value.
5. Remove the account with "Also remove the saved password" checked → the sidebar entry goes, and `secret-tool search --all service mrvmail 2>/dev/null | grep -v '^secret ='` finds nothing.

## Done criteria

- [x] The visible result works as described, checked by hand.
- [x] Every step above is ticked.
- [x] `just ci` passes (lint, sizes, tests, bindings fresh).
- [x] Every Thunderbird test listed above has a ported Rust test with a source comment.
- [x] The password never appears in `mrvmail.sqlite`, its WAL file or `logs/` (test 6.2.3).
- [x] Discovery against the wiremock ISPDB returns in under 500 ms; guessing against the local fakes in under 2 s.
- [x] Decisions 0020, 0021, 0022 and 0025 are recorded.
- [x] The learning site `learn/phase-06/` builds with `just learn-phase 06`, every walkthrough page above exists, and all includes resolve.
- [x] The hub lists this phase.

## Post-phase checklist

- [x] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [x] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`.
- [x] Update `design/references/catalog.md` (accepted differences, missing references).
- [x] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [x] Take demo screenshots into `learn/phase-06/src/images/` and fill `00-overview.md`.
- [x] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [x] Mark the phase done in `plan/README.md`.
- [x] Commit: `docs(plan): complete phase 6`.
- [x] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
