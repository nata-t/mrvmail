# SASL and login

**In one sentence:** `verify_imap` and `verify_smtp` sign in to a server for
real, with the password, trying each allowed mechanism in Thunderbird's
order, and say exactly why it failed when it does.

**Where it lives:** `crates/mrv-net/src/sasl/` ·
`crates/mrv-accounts/src/verify/`

## The idea

Guessing (the previous page) only learns that a server *exists* and what it
offers. A config counts as working once a real login with the user's
password succeeds on both servers. Thunderbird checks only the incoming
server and assumes the outgoing one takes the same method (its own source
has a `TODO: implement real SMTP verification`); we check both.

A login has two layers. The bottom one is SASL, the small family of ways to
prove a password: PLAIN sends it in one base64 line, LOGIN in two, and
CRAM-MD5 never sends it at all. The top one is the protocol around it: IMAP
`AUTHENTICATE` with `+` continuations, or SMTP `AUTH` with `334` challenges.
The tokens live in `mrv-net` so the IMAP and SMTP clients of later phases
reuse them; the protocol chat lives with the verifier.

## The tokens

**File:** `crates/mrv-net/src/sasl/plain.rs`

```rust,ignore
{{#include ../../../../crates/mrv-net/src/sasl/plain.rs:plain_token}}
```

**What it does:** the RFC 4616 message without an authorization identity,
username and password as UTF-8 bytes (`MailAuthenticator.getPlainToken`).
**Why it's written this way:** every token is a `Zeroizing<String>`, so the
password inside it is wiped from memory when the token is dropped.

**File:** `crates/mrv-net/src/sasl/cram_md5.rs`

```rust,ignore
{{#include ../../../../crates/mrv-net/src/sasl/cram_md5.rs:cram_md5_token}}
```

**What it does:** answers the server's challenge with an HMAC-MD5 keyed by
the password (RFC 2195). The test checks RFC 2195's own example and that the
fake servers' decoder accepts our answer.
**Why:** an empty challenge is refused. A server that "accepts" CRAM-MD5
without challenging anything is broken, and Thunderbird has a test for it.

LOGIN has no standard encoding. Thunderbird sends text that fits Latin-1 as
Latin-1 and everything else as UTF-8 (`_getLoginToken`); `login_token` does
the same.

## Which mechanisms, in which order

```rust,ignore
{{#include ../../../../crates/mrv-net/src/sasl/mechanism.rs:mechanisms_for}}
```

The user picks a *method* (password or encrypted password); the method
allows *mechanisms*, and only the ones the server lists are tried. A refused
mechanism is marked failed and the next one goes, on the same connection:
for IMAP with a password that is `AUTHENTICATE PLAIN`, then `AUTHENTICATE
LOGIN`, then the old `LOGIN` command, unless the server says
`LOGINDISABLED`.

## IMAP

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/imap_login.rs:verify_imap}}
```

Connecting reads the greeting and the capabilities, and for a STARTTLS
server upgrades and asks for the capabilities again, since they may change
once the connection is encrypted (RFC 9051 §6.2.1):

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/imap_session.rs:imap_connect}}
```

The SASL exchange answers each `+` challenge. One rule comes straight from
`test_imapCramMD5NoChallenge.js`: a tagged `OK` before the client said
anything is not a login.

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/imap_session.rs:imap_authenticate}}
```

## SMTP

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/smtp_login.rs:verify_smtp}}
```

SMTP has two quirks worth knowing. STARTTLS can only be offered by `EHLO`, so
a STARTTLS server that doesn't understand `EHLO` fails as
`StartTlsMissing`, before any password is sent. And an `AUTH` line with its
initial response must fit 512 bytes, CRLF included; a longer PLAIN token
waits for an empty `334` challenge instead:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/smtp_session.rs:smtp_authenticate}}
```

## Why it failed

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/error.rs:verify_error}}
```

Each variant leads to different advice: a wrong password, a server that
needs other encryption settings, a certificate the user may choose to trust,
or a network problem. None of them can carry the password: `Secret` has no
`Display`, and the only call that reads it, `expose()`, sits where tokens
are built. Two tests also check that the error text never contains it.

## The wrong connection security

A common slip in the manual form is a "Connection security" that doesn't
fit the port. Each direction fails in its own way, and both get their own
error so the advice can name the fix instead of "couldn't reach the server".

SSL/TLS on a port that speaks plain text (STARTTLS submission on 587, IMAP
on 143): the server greets with `220 …` or `* OK …`, and rustls, expecting a
TLS record, reads the `2` or `*` as a content type and gives up with
`InvalidMessage(InvalidContentType)`. The connector turns that into its own
error:

```rust,ignore
{{#include ../../../../crates/mrv-net/src/tls/connector.rs:is_plain_text_reply}}
```

```rust,ignore
{{#include ../../../../crates/mrv-net/src/tls/problem.rs:not_tls}}
```

STARTTLS or no encryption on an implicit-TLS port (993, 465): the client
waits for a greeting while the server waits for a TLS handshake, and
nothing happens. Rather than wait for the 30-second login limit and call
it a timeout, the greeting gets a shorter limit of its own:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/wire.rs:greeting_within}}
```

The setup session passes both on with the port, and the `Failed` stage
already carries the server's role:

```rust,ignore
{{#include ../../../../crates/mrv-types/src/setup.rs:tls_mismatch}}
```

## Try it

```bash
cargo nextest run -p mrv-net sasl
cargo nextest run -p mrv-accounts verify::imap verify::smtp
# Against a real server:
just dovecot-up && cargo nextest run --profile integration -p mrv-accounts
just dovecot-down
```
