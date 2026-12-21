# 0021: Network stack

- Status: Accepted
- Date: 2026-12-21
- Phase: 6.3

## Context
Account discovery (6.3) fetches autoconfig files over HTTPS, looks up MX
records and compares registrable domains; guessing (6.4) and the protocol
clients (8, 13) open TLS connections. Thunderbird gets all of this from
Gecko: `XMLHttpRequest`, NSS, `DNS.sys.mjs` and `Services.eTLD`. We need the
same pieces in Rust, chosen once so every crate shares them, and buildable
without system libraries (decision 0008: Linux first, other platforms later).

## Options
1. **`reqwest` on `rustls` (aws-lc-rs provider, platform verifier),
   `hickory-resolver` for DNS, `psl` for the public suffix list.** Pure Rust
   apart from aws-lc's C code, which builds from the crate; certificates are
   checked by the operating system's verifier, as a browser would.
2. `reqwest` with `native-tls` (OpenSSL on Linux): needs the system OpenSSL
   headers to build and differs per platform.
3. `rustls` with the `ring` provider: lighter to build, but rustls 0.23.48
   deprecated it (no post-quantum key exchange), and `reqwest` would need the
   provider installed by hand.
4. Hand-rolled HTTP over `hyper`: more code for redirects, timeouts and
   proxies that `reqwest` already has.

## Decision
- Option 1. `reqwest` 0.13 with `default-features = false` and only the
  `rustls` and `hickory-dns` features: aws-lc-rs and
  `rustls-platform-verifier`, no HTTP/2, no cookies, no proxy lookup, no
  OpenSSL. Host names resolve through `hickory-resolver` too, so a lookup
  that times out is dropped instead of holding a blocking `getaddrinfo`
  thread (which kept `mrv account discover` alive 10 s after it printed).
- `mrv-net` owns the client. Redirects are followed by hand (at most 5), so
  credentials are only forwarded to https targets on the same registrable
  domain (`FetchHTTP.sys.mjs` `canForwardCredentials`).
- DNS records beyond A/AAAA (MX now, SRV and TXT later) come from
  `hickory-resolver` with the system's resolver settings, behind traits so
  tests use fakes.
- Registrable domains come from `psl` (compiled-in list), Thunderbird's
  `Services.eTLD`.
- Tests never touch the network: `wiremock` serves HTTP, a small TLS
  front-end with an `rcgen` certificate serves HTTPS, and host names are
  pinned to 127.0.0.1.

## Consequences
- The IMAP and SMTP clients use the same rustls version and provider.
- A first build compiles aws-lc-sys (C, via `cc`); later builds are cached.
- The public suffix list is as fresh as the `psl` release; update it with
  the other dependencies.
- System proxy settings are ignored until a later phase asks for them.
