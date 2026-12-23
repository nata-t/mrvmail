# The provider table

Before the app can offer "Sign in with Google", it has to know that a mail
server belongs to Google. `crates/mrv-accounts/src/oauth/providers.rs` holds
that knowledge, in the same shape as Thunderbird's `OAuth2Providers.sys.mjs`.

## Issuers

An *issuer* is an authorization server: the site that shows the consent page
and hands out tokens. Each one is described once:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/providers.rs:issuer_details}}
```

- `id` names the issuer and becomes the keychain key for its refresh tokens.
- `issuer_identifier` is the RFC 9207 `iss` value. Google adds it to the
  redirect, so the app can prove the code came from Google and not from a
  look-alike server. Microsoft's `common` endpoint doesn't send one.
- `redirect_host` must match the registration: Google desktop clients use
  `127.0.0.1`, Microsoft's registration says `localhost`.
- Scopes are listed per protocol. Microsoft also needs `offline_access`, or it
  returns no refresh token.

## Matching a host

Mail servers have many names (`imap.gmail.com`, `smtp.googlemail.com`,
`outlook.office365.com`, `smtp-mail.outlook.com`). The table lists only the
domains, and the lookup walks up the name one label at a time:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/providers.rs:host_details}}
```

`imap.gmail.com` tries `imap.gmail.com`, then `gmail.com`, and matches.
`notgmail.com` and `gmail.com.evil.example` never match: only whole labels
are dropped, and only from the left.

## Required and all scopes

`required_scopes` is what one protocol needs; a stored token must cover it.
`all_scopes` is every mail scope the issuer knows, and it is what the sign-in
asks for. With one consent, IMAP and SMTP share a grant. Thunderbird also adds
CardDAV and Calendar to Google's set; mrvmail adds those when Phase 21 needs
them, so today's consent page asks only for mail.

## Where autoconfig uses it

A config file may offer `OAuth2`. The XML reader accepts it only when
`host_details` knows the host, and otherwise falls back to the next
`<authentication>` value (`readAuthentication`). Thunderbird's tests use a
test-only host, `mochi.test`, that its shipped table also contains; mrvmail's
table has no test entries, so the ported tests use Gmail's hosts.
