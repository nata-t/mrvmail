# XOAUTH2 and OAUTHBEARER

IMAP and SMTP logins go through SASL. A password login sends the password
(PLAIN) or proves it (CRAM-MD5). An OAuth login sends the **access token**
instead, in one of two formats.

## XOAUTH2

Google's format, from before there was a standard. Thunderbird speaks only
this one:

```rust,ignore
{{#include ../../../../crates/mrv-net/src/sasl/xoauth2.rs:xoauth2}}
```

Byte by byte, before base64:

```text
user=ann@gmail.com ^A auth=Bearer ya29.a0Af… ^A ^A
```

`^A` is the byte `0x01`. The test checks the result against the example in
Google's XOAUTH2 documentation.

## OAUTHBEARER

The standard, RFC 7628. It starts with a GS2 header (`n,a=<user>,`), then
key-value pairs, and it names the server it is talking to:

```rust,ignore
{{#include ../../../../crates/mrv-net/src/sasl/oauthbearer.rs:oauthbearer}}
```

```text
n,a=ann@gmail.com, ^A host=imap.gmail.com ^A port=993 ^A auth=Bearer ya29.a0Af… ^A ^A
```

In the GS2 header, `,` and `=` end fields, so a username containing them is
escaped as `=2C` and `=3D` (RFC 5801). The test reproduces the RFC's own
example, and `mechanisms_for(OAuth2)` tries OAUTHBEARER first, then XOAUTH2
(decided with the user, `OPEN-QUESTIONS.md`), each only if the server
advertises it.

## The error challenge dance

When a token is refused, the server doesn't just say no. It first sends a
challenge with a base64 JSON report, for example:

```json
{"status":"401","schemes":"Bearer","scope":"https://mail.google.com/"}
```

The client must answer before the server ends the exchange: XOAUTH2 with an
empty line, OAUTHBEARER with a single `^A` (`AQ==` in base64, RFC 7628
§3.2.3). Only then does the server send its final `NO` (IMAP) or `535`
(SMTP). `parse_error_challenge` reads the report, so a log can say *why* the
token was refused.

When the token goes inline with the command (SASL-IR, or SMTP's
`AUTH XOAUTH2 <token>`), the session calls `mark_initial_sent()`. The next
challenge is then known to be the error report, not a request for the token.

## When a token is refused

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/oauth_login.rs:verify_login}}
```

A refused password calls for a new password, but a refused token usually
just means the cached one went stale early, revoked or rotated on the
provider's side. Thunderbird's SMTP client (`_oAuthRecoveryStep`) recovers in
steps, and mrvmail follows the first and last:

1. Throw the cached access token away, refresh, and try once more.
2. *(Thunderbird: forget the grant and open the browser.)* mrvmail never
   opens the browser from inside a login; the UI offers **Sign in again**.
3. Report what the server said. `OAuthRejected { server_text }` carries the
   server's words, for example a Microsoft 365 tenant that disabled SMTP
   AUTH, which no new token can fix.

IMAP sends the token inline when the server says `SASL-IR` (RFC 4959); SMTP
sends it inline when `AUTH XOAUTH2 <token>` fits the 512-byte line limit,
otherwise after an empty `334` challenge. Either way, the fake servers'
command logs record only the mechanism name, never the token.

## The startup check

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/login_check.rs:check_login}}
```

When the app starts, `Core::check_logins` signs in to every account once with
what is stored: the saved password, or a token from the account's token
manager. A revoked Google grant then turns into the "needs sign-in" mark
before the first sync needs it. The token manager is made from the server
row (the host names the provider, the provider names the client):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/oauth_context.rs:token_manager}}
```
