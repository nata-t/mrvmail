# Thunderbird inspiration

Paths are relative to the Thunderbird source tree. Most of the OAuth code lives
in `mailnews/base/src/`, written `src/` below. Each section says what we copy,
what we simplify and what we skip. Sections are completed as each topic's code
lands.

## The flow (`src/OAuth2.sys.mjs`)

- `connect(withUI, refresh)` reuses a live access token, otherwise refreshes
  from the stored refresh token. With no refresh token it opens a sign-in only
  when UI is allowed (`auth_noui` otherwise), and refuses while a window for
  the same authorization endpoint is open (`gConnecting`) or while that
  endpoint's 3-second cooldown runs (`COOLDOWN_MS`).
- `tokenExpired` treats a token as expired 30 seconds early, for network delay
  and clock drift. No `expires_in` in the reply means the token never expires.
- `requestAuthorization` adds `response_type=code`, `client_id`, the optional
  `scope`, a `state` of 32 random bytes, and with PKCE a verifier of 64 random
  bytes (base64url, no padding) and `code_challenge_method=S256`.
- `checkResultURL` and `onAuthorizationReceived` reject a redirect whose
  `state` differs. Thunderbird also checks the RFC 9207 `iss` parameter: it
  must equal the issuer when the provider declares one (Google does), and
  otherwise must at least share the authorization endpoint's origin.
- `requestAccessToken` posts form data to the token endpoint (RFC 6749 §4.1.3
  and §6) and sends `client_secret` only when one is configured. On
  `invalid_grant` it clears both tokens and retries the whole sign-in once,
  with a "sign in again?" prompt. When the granted scope differs, Microsoft's
  reply may leave out `offline_access`; it is treated as granted.
- **Copy:** all of the above. **Simplify:** an `invalid_grant` marks the
  account "needs sign-in" and the UI asks first (7.3.4), instead of opening the
  browser from deep inside a sync.

## The loopback listener (`ExternalRequest` in `src/OAuth2.sys.mjs`)

- The socket binds a random loopback port. The redirect URI keeps the
  registered form exactly (`http://localhost` or `http://127.0.0.1`, with or
  without a trailing `/`), plus the port.
- Each connection reads only up to the end of the request line, at most 8192
  bytes, and must be `GET <path>`. The first valid request claims the
  listener: the socket and every other connection are closed.
- The reply is a small HTML page with `Cache-Control: no-store`,
  `Connection: close` and a strict `Content-Security-Policy`; the success page
  is sent only when the URL passes `checkResultURL`, the error page otherwise.
- Because a browser tab closed without answering can't be detected, an
  external request doesn't hold the `gConnecting` lock; only the cooldown
  limits relaunches. Our flow keeps one active flow per issuer, but the user
  can cancel it from the app (7.5.1), which releases the lock.
- **Copy:** the rules above. **Skip:** returning focus to the window (Tauri
  can do this in 7.5 if needed).

## Skipped (`InternalRequest`, `URLCallbackRequest`, telemetry)

The embedded browser window and the `net.thunderbird://` scheme redirect are
skipped: RFC 8252 recommends the system browser, and the loopback redirect
needs no OS scheme registration. Glean telemetry is skipped entirely.

## The provider table (`src/OAuth2Providers.sys.mjs`)

- `kHostnames` maps a hostname to an issuer and a scope table:
  `gmail.com` and `googlemail.com` to `accounts.google.com`; `office365.com`,
  `outlook.com` and `hotmail.com` to `login.microsoftonline.com`.
- `_getBuiltInDetails` tries the full hostname, then each parent domain, so
  `imap.gmail.com` and `smtp-mail.outlook.com` match.
- `getHostnameDetails(host, type)` returns `{issuer, allScopes,
  requiredScopes}`: required is the scope for that protocol (plus `extra`,
  Microsoft's `offline_access`), all is every scope the issuer knows, so one
  consent can cover IMAP and SMTP together.
- Google uses `https://accounts.google.com/o/oauth2/auth` and
  `https://www.googleapis.com/oauth2/v3/token` with PKCE; Microsoft uses
  `/common/oauth2/v2.0/` endpoints with `http://localhost` as the redirect.
- **Copy:** the table shape for Google and Microsoft. **Never copied:**
  Thunderbird's client IDs and secrets; mrvmail registers its own (decision
  0023).

## The token store (`src/OAuth2Module.sys.mjs`)

- Refresh tokens are logins with origin `oauth://<issuer>`, the username, and
  the granted scope in the `httpRealm` field.
- `getRefreshToken` returns a token whose stored scope is a superset of the
  required one. `setRefreshToken` overwrites a rotated token and widens the
  stored scope; `clearTokens` removes the logins the new grant supersedes.
- `_getAccessToken` saves the refresh token whenever it or the scope changed,
  and builds the XOAUTH2 string `user=<u>\x01auth=Bearer <t>\x01\x01`.
- **Simplify:** one keychain entry per issuer and user, with the scope beside
  it in `settings`, instead of several logins with different scopes.

## What changed while building (7.2–7.3)

- **Copied:** the 30-second grace time, `invalid_grant` handling (the stored
  token is dropped), the superset scope match, rotated tokens overwriting the
  old one, the one-flow-per-issuer gate and the 3-second cooldown.
- **Added:** refreshing five minutes ahead of expiry (Thunderbird refreshes
  only on demand).
- **Stricter:** the 8192-byte request-line limit also applies when the whole
  oversized line arrives in one read.
- **Different:** on `invalid_grant` Thunderbird opens the browser at once
  with a confirm prompt; mrvmail marks the account and lets the UI offer
  "Sign in again". Thunderbird can't lock an external sign-in (it can't see
  the tab close); mrvmail locks it and the app's Cancel button releases it.
- **Tests ported:** `testGetRefreshToken`, `testSetRefreshToken`,
  `testSetRefreshTokenWithNewScope`, `testExternalRequestRedirectURI`,
  `testCooldown` (with a short cooldown), `testExternalRequestRejectsMismatchedState`,
  and the three OAuth cases of `test_autoconfigXML.js` (Gmail's hosts instead
  of the test-only `mochi.test`).
