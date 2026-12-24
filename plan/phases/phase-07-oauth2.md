# Phase 7: OAuth2 for Google and Microsoft

> Part C: Accounts and sync · Previous: [Phase 6](phase-06-accounts-autoconfig.md) · Next: [Phase 8](phase-08-imap-folders.md)

## Goal and visible result

**Goal:** Sign in to Gmail and Microsoft (Outlook.com, Microsoft 365) accounts
with OAuth2: authorization code with PKCE (S256), a loopback redirect on a random
port (RFC 8252), the system browser, refresh tokens in the keychain, and XOAUTH2
or OAUTHBEARER (RFC 7628) for IMAP and SMTP. An app-password path stays
available.

**Visible result:**

1. `just dev` → **Add account** → type a Gmail address → the config card shows
   **Sign in with Google**.
2. Click it. The app shows "Continue in your browser" and the system browser opens
   Google's consent page. Approve. The browser shows "You can close this tab",
   the app shows **Verified**, and the account appears in the sidebar.
3. The same works for an Outlook.com or Microsoft 365 address with **Sign in with
   Microsoft**, once the Microsoft registration exists (deferred, decision 0023
   amendment; until then the button is hidden).
4. Restart the app hours later. The startup login check passes without a
   prompt, because the access token was refreshed from the stored refresh token.
5. Revoke the app's access in the Google account page, then click **Test
   connection** in the account's settings. The sidebar shows a warning on the
   account and a toast offers **Sign in again**.

## Pre-phase checklist

- [x] Phase 6 is marked done in `plan/README.md`.
- [x] **User action:** the user has a Google account that can create a Google Cloud project, and a Microsoft account that can register an app in Microsoft Entra. Sub-phase 7.1 walks through both. Agents never create these registrations and never type the IDs or secrets. **2026-12-23:** Microsoft deferred (decision 0023 amendment): a personal account can't register apps outside a directory. Google registered 2026-12-22.
- [x] **User decision (decision 0023, made in 7.1.1):** how far to take Google verification and Microsoft publisher verification. **Answered 2026-12-21:** Google stays in Testing, no Microsoft publisher verification, all scope groups registered now.
- [x] Test accounts for `just smoke-live` exist and their addresses are in `.env.local` (`MRV_SMOKE_GOOGLE_EMAIL`; `MRV_SMOKE_MS_EMAIL` once Microsoft is registered).
- [x] Read every file in "Thunderbird reference files" below.
- [x] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [x] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 7` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6). The Sign Up page (F06) was not read in Figma to save the monthly budget; the provider buttons come from the sign-in capture, which shows the same buttons.

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/base/src/OAuth2.sys.mjs` | `connect` (refresh token first, no-UI rejection, one window per endpoint via `gConnecting`, 3 s `COOLDOWN_MS`), `tokenExpired` (30 s grace), `requestAuthorization` (`state` of 32 random bytes, verifier of 64 bytes, `code_challenge_method=S256`), `checkResultURL` (state must match), `requestAccessToken` (RFC 6749 §4.1.3 and §6, `invalid_grant` retried once, scope check with the Microsoft `offline_access` exception) | **Copy** |
| `TB/mailnews/base/src/OAuth2.sys.mjs` (`ExternalRequest`, `startLoopbackRedirectListener`) | Random port, first valid `GET` claims the listener, 8192-byte request line limit, `Cache-Control: no-store`, `Connection: close`, strict CSP on the reply page | **Copy** |
| `TB/mailnews/base/src/OAuth2.sys.mjs` (`InternalRequest`, `URLCallbackRequest`), telemetry | Embedded browser window and the `net.thunderbird` scheme | **Skip**: RFC 8252 prefers the system browser; no telemetry |
| `TB/mailnews/base/src/OAuth2Module.sys.mjs` | `getRefreshToken` (scope superset match), `setRefreshToken` (store rotated tokens, widen scope), `clearTokens`, `_getAccessToken` (XOAUTH2 string `user=…\x01auth=Bearer …\x01\x01`) | **Copy**, with the keychain instead of the login manager |
| `TB/mailnews/base/src/OAuth2Providers.sys.mjs` | `kHostnames`, `kIssuers`, `GOOGLE_SCOPES`, `MICROSOFT_SCOPES`, `getHostnameDetails`, `_getBuiltInDetails` (parent-domain matching) | **Copy** the table shape for Google and Microsoft only. **Never** copy the client IDs or secrets |
| `TB/mailnews/base/src/OAuth2PageGenerator.sys.mjs` | Success and error pages sent to the browser | **Simplify**: two static pages |
| `TB/mailnews/compose/src/SmtpClient.sys.mjs` | XOAUTH2 initial response under 512 bytes, `_onAuthFailed` OAuth recovery (`_oAuthRecoveryStep`: new access token, then new login, then report the server text) | **Copy** |
| `TB/mail/components/accountcreation/modules/readFromXML.sys.mjs` | `readAuthentication`: OAuth2 only for hosts in the provider table | **Copy** (completes the 6.3.4 TODO) |
| `TB/mailnews/test/fakeserver/Imapd.sys.mjs` | `IMAP_OAUTH2_extension` (`authXOAUTH2Start`) | **Copy** into the fake IMAP server |
| `TB/mailnews/test/fakeserver/Smtpd.sys.mjs` | `SMTP_OAUTH2_handler` (`authXOAUTH2Start`, `authXOAUTH2Cred`, the 334 error challenge) | **Copy** into the fake SMTP server |
| `TB/mailnews/test/resources/OAuth2TestUtils.sys.mjs` | Fake authorization server: `/authorize`, `/token` with PKCE verification, `rotateTokens`, `expiry`, `invalid_grant`, `validateToken`, `revokeToken` | **Copy** into `mrv-testkit` |

**Thunderbird tests to port:** from `TB/mailnews/base/test/unit/test_oAuth2Module.js`:
`testGetRefreshToken`, `testSetRefreshToken`, `testSetRefreshTokenWithNewScope`,
`testExternalRequestRedirectURI`, `testCooldown`,
`testExternalRequestRejectsMismatchedState`; from
`TB/mail/components/accountcreation/test/xpcshell/test_autoconfigXML.js`:
`test_supported_OAuth`, `test_unsupported_OAuth_with_alternative_auth`,
`test_supported_OAuth_in_alternative_servers`.

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `account-connect` | 7.5.1, 7.5.2 | Provider sign-in buttons and the app-password path |
| `oauth-waiting` | 7.5.1 | "Continue in your browser", cancel, open again |
| `sidebar-item` | 7.5.3 | Warning badge on an account that needs sign-in |
| `toast` | 7.5.3 | "Sign in again" action |
| `error-state` | 7.5.1, 7.5.3 | Denied consent, network error, SMTP AUTH disabled by the tenant |
| `settings-row` | 7.5.2, 7.5.3 | "Sign in again" and auth method rows |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 7` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U4** sidebar chrome (Page 1, Page 2, Notion, Homepage); **U7** welcome and sign-in (Sign Up, Homepage, Personal Use); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U12** integrations (Connection, Make Integration).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

None. Refresh tokens live in the keychain. The granted scope is not secret and
is stored in `settings` scope `account:<id>`, key `oauth.granted_scope`. The
server row uses `auth = 'oauth2'` and a `credential_ref` of the form
`oauth://<issuer>/<username>`.

## Sub-phases and steps

### 7.1 Registering apps with providers (manual)

**Outcome:** mrvmail has its own Google and Microsoft client IDs in `.env.local`,
and decision 0023 records how far verification goes.

- [x] **7.1.1 Prepare decision 0023 and ask the user.** Write
  `plan/decisions/0023-oauth-provider-registration.md` with status Proposed:
  - **Google** (scope `https://mail.google.com/` is restricted): (a) stay in
    "Testing": up to 100 named test users, an "unverified app" screen, and refresh
    tokens that expire after 7 days; (b) publish without verification: the
    warning stays and the user cap applies; (c) full verification: brand review
    plus a yearly CASA security assessment by a third-party lab, which costs money.
  - **Microsoft:** a multi-tenant + personal-account public client works without
    review; publisher verification (needs a Microsoft Partner ID) removes the
    "unverified" label; some organizations still require admin consent.
  Ask the user to choose; record the answer and set the status to Accepted.
  **Check:** the decision file is Accepted with the user's choice.
- [x] **7.1.2 Write the registration guide.** `docs/dev/oauth-providers.md` lists
  the exact clicks. Google: create a project, OAuth consent screen (External,
  Testing), add scope `https://mail.google.com/`, add test users, create an OAuth
  client of type **Desktop app**. Microsoft Entra: new registration, "Accounts in
  any organizational directory and personal Microsoft accounts", platform
  **Mobile and desktop applications** with redirect `http://localhost` (add
  `http://127.0.0.1` as well if the portal allows it), **Allow public client
  flows** on, delegated permissions `IMAP.AccessAsUser.All`, `SMTP.Send`,
  `offline_access`. Per decision 0023 it also lists the scopes registered now
  for later phases: Google `https://www.googleapis.com/auth/carddav` and
  `https://www.googleapis.com/auth/calendar`; Microsoft Office 365 Exchange
  Online `EWS.AccessAsUser.All` and Graph `User.Read`, `MailboxFolder.ReadWrite`,
  `Mail.ReadWrite`, `Mail.Send`. **Check:** the user reads it and confirms it matches the portals.
- [x] **7.1.3 User action: register and fill `.env.local`.** The user creates both
  registrations and writes `MRV_GOOGLE_CLIENT_ID`, `MRV_GOOGLE_CLIENT_SECRET`
  (Google issues a non-confidential secret for desktop clients) and
  `MRV_MICROSOFT_CLIENT_ID` into `.env.local` (Microsoft deferred, decision 0023
  amendment: only the Google lines are required now). Add the names, with empty values,
  to `.env.example`, and add the recipe `just check-env`
  (`tools/scripts/check-env.sh`). **Check:** `just check-env` prints which variables are set, never their values, and the Google ones are set.
- [x] **7.1.4 Load client IDs.** `crates/mrv-accounts/src/oauth/client_ids.rs`:
  `ClientIds::load()` reads `option_env!` values baked in at release build time
  (CI secrets, Phase 32.2), and in debug builds falls back to `.env.local` through
  `dotenvy`. A missing ID gives `OAuthError::NotConfigured { issuer }`, and the UI
  then hides that provider's button. **Check:** `cargo nextest run -p mrv-accounts client_ids`.
- [x] **7.1.5 Commit.** `docs(oauth): record provider registration and load client ids`.

### 7.2 PKCE loopback flow

**Outcome:** `OAuthFlow::run` opens the browser, receives the code on a loopback
port and exchanges it for tokens, against both the fake server and the real
providers.

- [x] **7.2.1 Add the provider table.** `crates/mrv-accounts/src/oauth/providers.rs`:
  `IssuerDetails { id, auth_endpoint, token_endpoint, redirect_host: RedirectHost::{Loopback127, Localhost}, client: ClientKey }`
  for `accounts.google.com` (`https://accounts.google.com/o/oauth2/auth`,
  `https://www.googleapis.com/oauth2/v3/token`) and `login.microsoftonline.com`
  (`/common/oauth2/v2.0/authorize`, `/common/oauth2/v2.0/token`). Hostname map
  `gmail.com`, `googlemail.com` → Google; `office365.com`, `outlook.com`,
  `hotmail.com` → Microsoft. Scopes per protocol: Google `https://mail.google.com/`;
  Microsoft `https://outlook.office.com/IMAP.AccessAsUser.All`,
  `https://outlook.office.com/SMTP.Send` plus `offline_access`.
  `fn host_details(host, protocol) -> Option<HostOAuth { issuer, required_scopes, all_scopes }>`
  matches the host, then each parent domain (`_getBuiltInDetails`). Replace the
  6.3.4 stub `oauth_provider_for_host` and port the three `test_autoconfigXML.js`
  OAuth tests. **Check:** `cargo nextest run -p mrv-accounts oauth::providers autoconfig::xml`.
- [x] **7.2.2 Add PKCE and state.** `oauth/pkce.rs`: `PkceVerifier::generate()`
  (64 random bytes, base64url without padding, inside RFC 7636 §4.1's 43–128
  characters), `challenge()` = base64url(SHA-256(verifier)) (§4.2), and
  `random_state()` (32 bytes). Test with the RFC 7636 Appendix B vector.
  **Check:** `cargo nextest run -p mrv-accounts pkce`.
- [x] **7.2.3 Add the loopback listener.** `oauth/loopback.rs`:
  `LoopbackListener::bind(RedirectHost) -> (LoopbackListener, redirect_uri)` binds
  `127.0.0.1:0`; for `Localhost` it also binds `[::1]` on the same port, because
  the browser may resolve `localhost` to IPv6. `wait_for_redirect(timeout)` reads
  only the request line (max 8192 bytes), accepts `GET <path>`, lets the first
  valid request win, closes the others, replies with the success or error page
  (`no-store`, `Connection: close`, CSP `default-src 'none'`) and stops
  listening (`startLoopbackRedirectListener`). Timeout 5 minutes. **Check:** `cargo nextest run -p mrv-accounts loopback` (reqwest hits the port).
- [x] **7.2.4 Build the authorization URL and check the redirect.** `oauth/authorize.rs`:
  `authorization_url(AuthRequest) -> Url` with `response_type=code`, `client_id`,
  `scope`, `state`, `code_challenge_method=S256`, `code_challenge`,
  `redirect_uri`, `login_hint`. `parse_redirect(url, RedirectCheck { expected_state, issuer_identifier, auth_endpoint }) -> Result<AuthCode, OAuthError>`
  rejects a missing or different `state`, checks the RFC 9207 `iss` (exact
  when the issuer declares one, as Google does; otherwise the same origin as
  the authorization endpoint) and maps `error=access_denied` to
  `OAuthError::Denied` (`checkResultURL`). **Check:** `cargo nextest run -p mrv-accounts authorize`.
- [x] **7.2.5 Add the token client.** `oauth/token_client.rs`:
  `exchange_code(...)` and `refresh(...)` POST form data (RFC 6749 §4.1.3, §6)
  through `mrv_net::HttpClient`, sending `client_secret` only when configured.
  Parse `TokenResponse { access_token, refresh_token, expires_in, scope }` and
  §5.2 errors into `OAuthError::InvalidGrant` or `OAuthError::Server { error, description }`.
  No `expires_in` means no expiry. Treat a missing `offline_access` in a Microsoft
  scope reply as granted (`requestAccessToken`). **Check:** `cargo nextest run -p mrv-accounts token_client`.
- [x] **7.2.6 Build the fake OAuth server.** `crates/mrv-testkit/src/fake_oauth/`
  from `OAuth2TestUtils.sys.mjs`: `server.rs` (a small tokio HTTP server on a random port, `http.rs`, like `http_probe.rs`),
  `authorize.rs` (auto-approve or deny, redirect with `code` and `state`),
  `token.rs` (PKCE check, `refresh_token` grant, `rotate_tokens`, `expires_in`,
  `invalid_grant`), and `registry.rs` with `validate_token(token, scope)` and
  `revoke_token`, shared with the fake IMAP and SMTP servers. **Check:** `cargo nextest run -p mrv-testkit fake_oauth`.
- [x] **7.2.7 Run the whole flow.** `oauth/flow.rs`:
  `OAuthFlow::run(FlowRequest, opener: &dyn BrowserOpener, cancel) -> Result<TokenSet, OAuthError>`
  allows one active flow per issuer (`gConnecting`) and a 3 s cooldown between
  browser launches (`COOLDOWN_MS`). `BrowserOpener` is a trait in
  `crates/mrv-accounts/src/oauth/browser.rs` (so `mrv-accounts` doesn't depend
  on `mrv-core`), implemented in tests by a client that follows the fake
  server's redirect. The app and CLI openers and the `CoreConfig` wiring land
  in 7.5.1, where the core first runs the flow. The cooldown is injectable
  (`OAuthFlow::with_cooldown`) so tests don't wait 3 s. Port `testExternalRequestRedirectURI`, `testCooldown`,
  `testExternalRequestRejectsMismatchedState`. **Check:** `cargo nextest run -p mrv-accounts --test oauth_flow`.
- [x] **7.2.8 Record the library choice.** Write
  `plan/decisions/0024-oauth-implementation.md`: the `oauth2` crate versus the
  small hand-written client above (about 300 lines, with full control of the
  loopback rules and errors). **Check:** decision file exists.
- [x] **7.2.9 Commit.** `feat(accounts): add oauth2 pkce loopback flow`.

### 7.3 Token storage and refresh

**Outcome:** Access tokens are refreshed before they expire, rotated refresh
tokens are saved, and a revoked grant turns into a clear "needs sign-in" state.

- [x] **7.3.1 Store refresh tokens.** `oauth/token_store.rs`: keychain key
  `oauth://<issuer>/<username>` holds the refresh token; `oauth.granted_scope`
  holds the scope. `load(issuer, user, required) -> Option<StoredGrant>` returns
  the token only when the granted scope covers the required one; `save` widens
  the stored scope and overwrites a rotated token (`getRefreshToken`,
  `setRefreshToken`). IMAP and SMTP for the same user share one grant. Port
  `testGetRefreshToken`, `testSetRefreshToken`, `testSetRefreshTokenWithNewScope`.
  **Check:** `cargo nextest run -p mrv-accounts token_store`.
- [x] **7.3.2 Add the token manager.** `oauth/token_manager.rs`:
  `TokenManager::access_token(&self) -> Result<AccessToken, OAuthError>` returns
  the cached token unless it expires within 30 s (`tokenExpired`), otherwise
  refreshes once for all callers (single flight with `tokio::sync::Mutex`) and
  saves any new refresh token. `invalidate_access_token()` forces the next call to
  refresh. **Check:** `cargo nextest run -p mrv-accounts token_manager` with paused time.
- [x] **7.3.3 Refresh ahead of time.** `oauth/refresher.rs`:
  `spawn_refresher(manager, cancel)` refreshes 5 minutes before expiry while the
  account is active and stops when the account is removed. **Check:** paused-time test that the fake token endpoint is hit before expiry.
- [x] **7.3.4 Handle `invalid_grant`.** In `TokenManager`, `InvalidGrant` deletes
  the stored grant, sets `account:<id>` key `auth.state = "needs_auth"` and emits
  `CoreEvent::AccountNeedsAuth { account }`. Unlike Thunderbird, the browser is
  not opened automatically; the UI asks first (7.5.3). **Check:** `cargo nextest run -p mrv-accounts invalid_grant` (fake server revokes the token).
- [x] **7.3.6 Commit.** `feat(accounts): store and refresh oauth tokens`.

### 7.4 XOAUTH2 and OAUTHBEARER

**Outcome:** IMAP and SMTP log in with an access token, recover from an expired
one, and report a server-side refusal clearly.

- [x] **7.4.1 Add the SASL strings.** `crates/mrv-net/src/sasl/xoauth2.rs`:
  `xoauth2_initial(user, token)` = base64(`user=<u>^Aauth=Bearer <t>^A^A`)
  (`OAuth2Module._getAccessToken`). `sasl/oauthbearer.rs`:
  `oauthbearer_initial(user, host, port, token)` = base64(`n,a=<u>,^Ahost=<h>^Aport=<p>^Aauth=Bearer <t>^A^A`)
  with GS2 escaping of `,` and `=` (RFC 7628 §3.1); `parse_error_challenge` reads
  the JSON status (§3.2.2). Extend `mechanisms_for(AuthMethod::OAuth2)` to
  `[OAUTHBEARER, XOAUTH2]`, filtered by what the server advertises. **Check:** `cargo nextest run -p mrv-net sasl::xoauth2 sasl::oauthbearer`.
- [x] **7.4.2 Add OAuth to the fake servers.** `crates/mrv-testkit/src/fake_server/oauth2.rs`,
  shared by both servers through `SaslExchange` and switched on with
  `FakeImap::oauth` / `FakeSmtp::oauth` (`OAuthLogins`): IMAP advertises
  `AUTH=XOAUTH2`, `AUTH=OAUTHBEARER` and `SASL-IR`; on a bad token, a `+` error
  challenge, then `NO` after the client's reply; SMTP sends a 334 error
  challenge, then 535, and refuses an `AUTH` line over 512 bytes. Both check tokens
  with `fake_oauth::registry`. This extends the Phase 6.4.1 auth-only fake;
  Phase 8.7 turns it into a mixin. **Check:** `cargo nextest run -p mrv-testkit oauth2`.
- [x] **7.4.3 Verify OAuth logins.** In `crates/mrv-accounts/src/verify/oauth_login.rs`, add
  `Credential::{Password(Secret), OAuth(Arc<TokenManager>)}` and
  `verify_login(dialer, (role, server), credential, tls)`, which fetches the
  token and calls `verify_imap` / `verify_smtp` (they keep taking a secret). IMAP uses SASL-IR when advertised, otherwise a continuation;
  SMTP sends the initial response inline only when it fits 512 bytes. On failure,
  follow `_oAuthRecoveryStep`: first invalidate the access token and retry, then
  (instead of running the sign-in flow from inside a login, as 7.3.4 decided)
  report the server text as
  `VerifyError::OAuthRejected { server_text }` (for example, SMTP AUTH disabled
  in a Microsoft 365 tenant). **Check:** `cargo nextest run -p mrv-accounts --test oauth_verify`.
- [x] **7.4.3a Add a login check.** (Moved from 7.3.5.) `service/login_check.rs`:
  `AccountService::check_login(account, dialer) -> Result<(), AccountsError>` runs the
  incoming and outgoing verify with the stored credential (password or
  `TokenManager`). `Core::open` runs it once per account in the background; the
  server settings page's **Test connection** row is built in 7.5.3. Leave
  `TODO(phase-8.6.5): the account supervisor replaces the startup check`.
  **Check:** `cargo nextest run -p mrv-accounts login_check`.
- [x] **7.4.4 Commit.** `feat(accounts): authenticate imap and smtp with oauth2`.

### 7.5 Sign-in UI and re-auth prompts

**Outcome:** Users sign in with a provider button, can choose an app password
instead, and are prompted when a grant stops working.

- [x] **7.5.1a Provider sign-in in the core.** (Split from 7.5.1.) Openers
  (moved from 7.2.7): `BrowserOpener` passed in through `CoreConfig::with_browser`,
  implemented with `tauri-plugin-opener` in `src-tauri/src/platform/browser.rs`
  (the CLI opener comes with a CLI sign-in command; `mrv account` has no add
  flow yet). Core: `AccountSetup::setup_oauth_start(setup_id, edited)`,
  `setup_oauth_cancel` and `oauth_provider` (the button to show; none without a
  client ID), stages `WaitingForBrowser { provider, reopen_after_ms }` and
  `OAuthFailed { failure }`, `SetupFailure::OAuthRejected`; the tokens wait in
  the session and `finish_setup` saves the grant and the servers'
  `oauth://` `credential_ref`. Commands `account_setup_oauth_{provider,start,cancel}`,
  the transport and the mock (`gmail.com`, `outlook.com`, `denied@…`).
  **Check:** `cargo nextest run -p mrv-accounts --test setup_oauth` and
  `pnpm -C apps/desktop exec vitest run src/shared/core-client`.
- [x] **7.5.1b Provider sign-in in the setup UI.** (Split from 7.5.1.) In
  `features/account-setup/config-found/`, an OAuth config shows **Sign in
  with Google** or **Sign in with Microsoft** (from `accountSetupOAuthProvider`);
  `oauth-waiting/oauth-waiting.tsx` shows "Continue in your browser", **Cancel**,
  and **Open the browser again** once `reopen_after_ms` has passed. Denied or
  failed sign-ins show an inline error. Remove the 6.6.5 TODO. **Design refs:**
  `account-connect`, `oauth-waiting`, `error-state`.
  **Check:** component tests and `apps/desktop/e2e/oauth-setup.spec.ts`.
- [x] **7.5.2 App-password fallback.** `config-found/app-password-link.tsx`:
  **Use an app password instead** switches incoming and outgoing auth to
  `Password` and goes to the password step, with provider help text (Google:
  needs 2-Step Verification; Microsoft: personal accounts with two-step
  verification). The account settings server page offers the same switch.
  **Design refs:** `account-connect`, `settings-row`. **Check:** component test.
- [x] **7.5.3 Re-auth prompts.** Forward `AccountNeedsAuth`; the sidebar
  `accounts-section` shows a warning badge on that account; a toast offers **Sign
  in again**; the server settings page has a **Sign in again** row and a
  **Test connection** row (moved from 7.3.5) that calls `check_login`. All call
  `account_reauth(account_id)`, which runs the flow with `login_hint` and clears
  `auth.state`; `accounts_needing_auth()` feeds the badge. **Design refs:** `sidebar-item`, `toast`, `error-state`, `settings-row`.
  **Check:** component tests and `apps/desktop/e2e/oauth-reauth.spec.ts`.
- [x] **7.5.4 Add `just smoke-live`.** `crates/mrv-accounts/tests/smoke_live_oauth.rs`
  (`#[ignore]`, never in CI) runs the real flow for `MRV_SMOKE_GOOGLE_EMAIL` and
  `MRV_SMOKE_MS_EMAIL`, then IMAP and SMTP AUTH, then a forced refresh. The user
  clicks through consent. A provider whose client ID or smoke address is unset is skipped with a message. **Check:** the user runs `just smoke-live` and Google passes (Microsoft too once registered).
- [x] **7.5.5 Commit.** `feat(account-setup): sign in with google and microsoft`.

## Learning site pages

Site: `learn/phase-07/`. Walkthrough topics:

1. `04-walkthrough/01-registering-apps.md`: what each provider asks for, the verification trade-offs and decision 0023 (no IDs shown).
2. `04-walkthrough/02-provider-table.md`: `IssuerDetails`, `host_details` and parent-domain matching.
3. `04-walkthrough/03-pkce.md`: `PkceVerifier`, `challenge()` and the RFC 7636 test vector.
4. `04-walkthrough/04-loopback-redirect.md`: `LoopbackListener`, why both `127.0.0.1` and `[::1]`, and the first-request rule.
5. `04-walkthrough/05-token-exchange.md`: `exchange_code`, `refresh` and error mapping.
6. `04-walkthrough/06-token-manager.md`: the 30 s grace time, single-flight refresh and `invalid_grant`.
7. `04-walkthrough/07-sasl-xoauth2-oauthbearer.md`: both strings byte by byte, and the error challenge dance.
8. `04-walkthrough/08-sign-in-ui.md`: the `oauth-waiting` view, the app-password path and re-auth prompts.
9. `04-walkthrough/09-fake-oauth-server.md`: `fake_oauth` and how tests drive a "browser".

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Provider table | `crates/mrv-accounts/src/oauth/providers.rs` | Host → issuer and scopes |
| PKCE | `crates/mrv-accounts/src/oauth/pkce.rs` | RFC 7636 vector |
| Loopback | `crates/mrv-accounts/src/oauth/loopback.rs` | First request wins, size limit, IPv6 |
| Redirect parsing | `crates/mrv-accounts/src/oauth/authorize.rs` | State mismatch, denied |
| Full flow | `crates/mrv-accounts/tests/oauth_flow.rs` | Fake server, cooldown, single flow per issuer |
| Token store | `crates/mrv-accounts/src/oauth/token_store.rs` | Ported `test_oAuth2Module.js` token cases |
| Refresh | `crates/mrv-accounts/src/oauth/token_manager.rs` | Grace time, rotation, `invalid_grant` |
| SASL strings | `crates/mrv-net/src/sasl/` | XOAUTH2, OAUTHBEARER, escaping |
| OAuth login | `crates/mrv-accounts/tests/oauth_verify.rs` | IMAP and SMTP, recovery steps |
| UI | `apps/desktop/src/features/account-setup/oauth-waiting/*.test.tsx` | Waiting, cancel, error |
| E2E | `apps/desktop/e2e/oauth-setup.spec.ts`, `oauth-reauth.spec.ts` | Scripted events |
| Live smoke | `crates/mrv-accounts/tests/smoke_live_oauth.rs` | Real Google and Microsoft (manual) |

Command: `just test` (plus `just smoke-live`, by the user only)

**Manual checks**

1. Add a Gmail account with **Sign in with Google** → browser consent → "You can close this tab" → **Verified** in the app.
2. Same with an Outlook.com address and **Sign in with Microsoft**.
3. Click **Sign in with Google**, then **Cancel** in the app → the setup returns to the config card; the loopback port no longer accepts connections.
4. Quit and start the app → no browser opens; `RUST_LOG=mrv_accounts=debug` shows a refresh request.
5. Revoke access at the provider, then click **Test connection** in the account's settings → warning badge and a **Sign in again** toast; signing in clears the badge.
6. Remove the `MRV_MICROSOFT_CLIENT_ID` line and restart → no Microsoft button; the app-password link still works.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [x] Every step above is ticked.
- [x] `just ci` passes (lint, sizes, tests, bindings fresh). 2026-12-24; the unrelated `light/primitives-2` baseline is flaky (3 px, about 1 run in 5) and passed 3 of 3 reruns.
- [x] `just smoke-live` passed for Google on the user's machine (2026-12-24: IMAP, SMTP and a forced refresh) (Microsoft deferred until its registration exists, decision 0023 amendment).
- [x] No client ID, secret, access token or refresh token is in git, the database or the logs (grep of `logs/` after the smoke run).
- [x] An access token is refreshed before expiry in the paused-time test, and `invalid_grant` produces exactly one `AccountNeedsAuth` event.
- [x] Decisions 0023 and 0024 are recorded.
- [x] The learning site `learn/phase-07/` builds with `just learn-phase 07`, every walkthrough page above exists, and all includes resolve.
- [x] The hub lists this phase.

## Post-phase checklist

- [x] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [x] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md`.
- [x] Update `design/references/catalog.md` (accepted differences, missing references).
- [x] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [x] Take demo screenshots into `learn/phase-07/src/images/` and fill `00-overview.md`.
- [x] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 7`.
- [ ] Demo the visible result to the user. List what was built, anything skipped and why, and any open questions.
