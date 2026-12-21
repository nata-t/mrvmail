# 0025: Self-signed certificates: per-server pinning

- Status: Accepted
- Date: 2026-12-21
- Phase: 6.4

## Context
Small and self-hosted mail servers (a home Dovecot, a company box, the local
test server in 6.5.7) often present a self-signed or expired certificate.
Thunderbird handles them with Gecko's certificate override service: on an
`ERROR_UNTRUSTED` or `ERROR_TIME` failure it shows the certificate and,
if the user agrees, stores a permanent exception for that host and port.
A host-name mismatch (`ERROR_MISMATCH`) is never overridable in account
setup (`GuessConfig.sys.mjs` `_processResult`). Our TLS stack (decision
0021) is rustls with the operating system's verifier, which has no such
exception list.

## Options
1. **Pin the exact certificate per server.** When the normal check fails
   for an untrusted or expired certificate, show its SHA-256 fingerprint;
   if the user trusts it, store that fingerprint with the server and accept
   only that certificate from then on, as long as it names the host.
2. Add the certificate to a private root store: it would then vouch for any
   host it names, and an expired certificate would still fail.
3. A global "allow invalid certificates" switch: one click turns off TLS
   checks for every server, which is what an attacker wants.

## Decision
- Option 1. `mrv_net::tls` has `TlsPolicy::{Verify, Pinned { sha256 }}`.
  `Pinned` accepts a certificate whose SHA-256 of the DER bytes matches and
  that names the host; anything else goes through the platform verifier as
  usual, so a later properly signed certificate also works.
- Failures return `CertProblem { kind: Untrusted | Expired | HostMismatch,
  sha256 }`. `HostMismatch` is checked on its own and is never
  overridable, pinned or not.
- The fingerprint is stored as the account setting
  `tls.<role>.pinned_sha256` (scope `account:<id>`, role `incoming` or
  `outgoing`), written as uppercase hex pairs joined by colons.
- Guessing (6.4.6) probes an untrusted server again with its own
  fingerprint pinned, only to read its capabilities, and keeps the
  `CertProblem` for the UI; nothing is stored until the user confirms.

## Consequences
- When the server renews its self-signed certificate, the pin stops
  matching and the user is asked again, as with Thunderbird's exceptions.
- The certificate dialog (6.6.7) shows the host and fingerprint;
  `trust_certificate(setup_id, sha256)` (6.5.6) records the choice.
- Settings must let the user see and clear a pin (6.7.3).
- Client certificates and DANE are out of scope here.
