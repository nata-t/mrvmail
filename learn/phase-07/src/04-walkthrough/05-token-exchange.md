# Token exchange

The code from the redirect isn't a login yet. The app trades it at the
provider's **token endpoint** for real tokens, with a plain form POST
(RFC 6749 §4.1.3). `crates/mrv-accounts/src/oauth/token_client.rs` follows
Thunderbird's `requestAccessToken`.

## Trading the code

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/token_client.rs:exchange_code}}
```

The form carries `client_id`, then `client_secret` only if this build has one
(Google issues one for desktop apps, Microsoft doesn't), then the grant:

- `code`: the one-time code from the redirect;
- `redirect_uri`: exactly the URI the browser was sent to, port included;
- `code_verifier`: the PKCE secret, which proves this app started the sign-in.

A **refresh** posts `grant_type=refresh_token` and the stored refresh token
instead (§6). It gives a new access token without the browser.

`mrv_net::HttpClient::post_form` sends it. Unlike a normal fetch it returns
the body even for a `400`, because that's where the provider explains a
refusal, and it never logs the form, which holds codes and tokens.

## Reading the answer

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/token_reply.rs:parse_reply}}
```

- An `error` field wins over the HTTP status. `invalid_grant` gets its own
  variant, `OAuthError::InvalidGrant`, because it means "this grant is dead,
  sign in again" (a revoked app, a changed password, or Google's 7-day limit
  for apps in Testing). Other errors keep the provider's code and text.
- `refresh_token` is optional: a refresh usually returns none, and then the
  old one stays valid. When one does come back, it replaces the old one
  (rotation).
- No `expires_in` means the token doesn't expire. Some servers send the
  number as a string, and that is accepted too.
- Tokens are `Secret`s, so a `TokenResponse` printed in a log shows
  `Secret(***)`.

## What was granted

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/token_client.rs:granted_scope}}
```

The provider may grant less than was asked for, and the reply's `scope` says
what was actually granted. Microsoft leaves `offline_access` out of that list
even when it issues a refresh token, so for Microsoft it is added back. That
way a stored grant still covers the scopes the app needs.
