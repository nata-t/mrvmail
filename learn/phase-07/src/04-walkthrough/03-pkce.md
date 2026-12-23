# PKCE

A desktop app can't keep a secret: anyone can unpack the binary. So what stops
another program on the machine from catching the authorization code on its way
back and trading it for tokens? **PKCE** (Proof Key for Code Exchange, RFC
7636, said "pixy").

## How it works

1. Before opening the browser, the app makes a random **verifier** and keeps
   it in memory.
2. It sends only a **challenge**, the SHA-256 hash of the verifier, in the
   authorization URL, with `code_challenge_method=S256`.
3. When it trades the code for tokens, it sends the verifier itself. The
   server hashes it and compares it with the challenge it saw earlier.

A thief who catches the code doesn't have the verifier, and can't work it out
from the challenge, so the code is useless to them.

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/oauth/pkce.rs:pkce}}
```

The verifier is 64 random bytes written as base64url without padding: 86
characters, inside the 43–128 that RFC 7636 §4.1 allows, using only
characters that need no escaping in a URL. It is held as a `Secret`, so it
never shows up in a log line.

## The test vector

RFC 7636 Appendix B gives a worked example, and the test checks it byte for
byte: the verifier `dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk` must give the
challenge `E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM`.

## `state`

`random_state()` makes 32 random bytes for the `state` parameter. The
provider echoes it back on the redirect, and the app rejects any redirect
whose `state` differs: that stops a web page from feeding the app a code the
user never asked for (RFC 6749 §10.12). Both values come from `rand::rng()`,
a cryptographic generator seeded by the operating system, as Thunderbird's
`generateRandomURLToken` does.
