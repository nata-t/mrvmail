# 0024: OAuth implementation

- Status: Accepted
- Date: 2026-12-23
- Phase: 7.2

## Context
Phase 7 signs in to Google and Microsoft with the authorization code flow,
PKCE (RFC 7636), a loopback redirect (RFC 8252) and the RFC 9207 issuer
check. The client side has five parts: building the authorization URL,
listening for the redirect, checking it, trading the code, and refreshing.
Thunderbird's behavior (`OAuth2.sys.mjs`) is the reference, including several
details a library doesn't model: one flow per issuer, a 3-second cooldown
between browser launches, an 8192-byte limit on the redirect's request line,
the first-request-wins rule, the reply page's headers, and Microsoft's
missing `offline_access` in scope replies.

## Options
1. **The `oauth2` crate.** Mature types for PKCE, the code exchange and
   refresh. It doesn't include a loopback listener, so that part would be
   written by hand anyway. Its HTTP goes through its own client adapter
   rather than `mrv_net::HttpClient`, and its error types would need mapping
   to `OAuthError` for the UI. It adds a dependency tree for about a third of
   the work.
2. **A small hand-written client.** `oauth/` in `mrv-accounts`: `pkce.rs`,
   `authorize.rs`, `loopback.rs` and `loopback_http.rs`, `token_client.rs`
   and `token_reply.rs`, `flow.rs` and `flow_gate.rs`. Every rule above is
   explicit and tested, token requests share `mrv_net::HttpClient` (with the
   new `post_form`), and tokens are `Secret`s end to end.

## Decision
- **Option 2**, the hand-written client. The plan estimated about 300 lines;
  the shipped `oauth/` module is about 900 lines of code without its tests,
  most of it the loopback listener and the flow, which a library wouldn't
  have provided.
- Every part has unit tests, and `tests/oauth_flow.rs` runs the whole flow
  against `mrv_testkit::fake_oauth`, a port of Thunderbird's
  `OAuth2TestUtils.sys.mjs` that checks PKCE for real.
- Decided while building 7.2 (no user decision needed: decision log, "To
  write").

## Consequences
- Bugs in OAuth handling are ours to fix; the RFC tests (the RFC 7636 vector,
  `state`, `iss`, the error replies) and the fake server guard against
  regressions.
- Adding a provider (Fastmail, Yahoo, …) is a new entry in
  `oauth/providers.rs`, plus its client registration, not new code.
- If OpenID Connect, device-code sign-in or dynamic client registration are
  ever needed, revisit this choice.
