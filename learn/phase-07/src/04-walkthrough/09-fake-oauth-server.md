# The fake OAuth server

Tests can't sign in to Google. `crates/mrv-testkit/src/fake_oauth/` is a
stand-in authorization server, ported from Thunderbird's
`OAuth2TestUtils.sys.mjs`, that runs on a random local port for the length of
a test.

```rust,ignore
{{#include ../../../../crates/mrv-testkit/src/fake_oauth/server.rs:fake_oauth}}
```

## What it does

- **`GET /authorize`** checks `response_type=code`, the client ID and
  `code_challenge_method=S256`, remembers the PKCE challenge, and redirects
  straight back to `redirect_uri` with a fresh single-use `code` and the same
  `state`. Thunderbird's version shows a login form; ours approves at once,
  or answers `error=access_denied` when a test sets `Decision::Deny`. It can
  add an RFC 9207 `iss` to the redirect.
- **`POST /token`** checks the client ID and secret, then:
  - for a code: the code must be unused, `redirect_uri` must match, and
    SHA-256 of `code_verifier` must equal the challenge (real PKCE);
  - for a refresh token: it must still be valid. With `rotate_tokens`, each
    refresh replaces it, and the old one stops working.

  Every answer has a new `access_token_N`, the scope, and `expires_in` unless
  a test turns expiry off.
- **Controls for tests:** `revoke_grants()` makes the next refresh get
  `invalid_grant`, `set_expires_in` changes token lifetimes, and
  `token_requests()` counts code and refresh grants, so a test can prove a
  token was refreshed exactly once.

## The token registry

`TokenRegistry` records which access tokens are valid and for which scopes.
The fake IMAP and SMTP servers check `XOAUTH2` and `OAUTHBEARER` logins
against it (7.4), so a test can revoke a token and watch the mail login fail.

## Driving a "browser"

The flow opens the authorization URL through a `BrowserOpener`. In tests, the
opener simply makes the HTTP request itself and follows the redirect to the
loopback port, which is exactly what a browser does after you click **Allow**.

The server is a few dozen lines of plain tokio HTTP (`http.rs`), like the
testkit's `HttpProbe`, rather than a web framework.

## The whole flow under test

`OAuthFlow::run` puts every piece together: claim the issuer, bind the
loopback port, make the PKCE verifier and `state`, open the browser, wait for
the redirect (or a cancel), check it, and trade the code:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/flow.rs:run}}
```

`crates/mrv-accounts/tests/oauth_flow.rs` runs it against the fake server
with a test browser that approves, swaps the `state`, or never comes back.
It ports three Thunderbird tests: the redirect URI keeps the registered host,
a second launch within the cooldown is refused, and a mismatched `state`
fails before any token request. The gate behind "one sign-in per provider" is
small:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/flow_gate.rs:claim}}
```

Thunderbird can't tell when you close the browser tab, so it doesn't hold a
lock for external sign-ins. mrvmail does hold one, and the app's **Cancel**
button (7.5.1) releases it.
