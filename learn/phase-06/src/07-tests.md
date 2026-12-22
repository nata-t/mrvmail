# Tests

| What | Where | Covers |
|---|---|---|
| Config model | `crates/mrv-accounts/src/model/` tests | Completeness, sources, `test_replaceVariables` |
| Keychain | `credentials/` tests, `tests/keyring_live.rs` (ignored, desktop only) | `Secret` redaction, keys, the Secret Service |
| No secrets on disk | `crates/mrv-accounts/tests/no_secret_on_disk.rs` | The password is in neither the database, its WAL nor the log |
| Autoconfig XML | `autoconfig/xml_tests.rs` | Thunderbird's `test_autoconfigXML.js` with its fixtures |
| HTTP and redirects | `crates/mrv-net/src/http/` tests | `test_fetchHTTP.js` redirect cases, against `MockSite` |
| Sources and discovery | `autoconfig/sources*_tests.rs`, `discover_tests.rs` | `test_fetchConfig.js`, `test_findConfig.js` (found, not found, abort) |
| MX and domains | `crates/mrv-net/src/dns/` tests | Lowest preference, `bbc.co.uk` |
| TLS and pinning | `crates/mrv-net/src/tls/connector_tests.rs` | Untrusted, expired and mismatched certificates |
| Fake servers | `crates/mrv-testkit/src/fake_imap/`, `fake_smtp/`, `sasl_decode` tests | What the probes and logins see |
| Guessing | `guess/*_tests.rs` | `test_autoconfigUtils.js`, `test_guessConfig.js` (socket util, host detector, guess config) |
| SASL | `crates/mrv-net/src/sasl/` tests | RFC 4616 and RFC 2195 examples, Latin-1 LOGIN, mechanism orders |
| IMAP and SMTP login | `verify/imap_login_tests.rs`, `smtp_login_tests.rs` | Mechanism order, STARTTLS, certificates, timeouts, `test_imapCramMD5NoChallenge.js` |
| Verifier order | `verify/config_verifier_tests.rs`, `logon_order.rs` | Both `test_configVerifier.js` order tests |
| Duplicates | `service/duplicates_tests.rs` | The address form, `test_checkOutgoingServerAlreadyExistsSkipsUnconfigured` (adapted) |
| Setup flow | `crates/mrv-accounts/tests/setup_flow.rs` | Found → verified → saved, guessing, not found, wrong password, cancel, trusting a certificate |
| Real Dovecot | `crates/mrv-accounts/tests/real_dovecot_login.rs` | IMAP and SMTP logins against Dovecot 2.4, certificate pinned |

At the end of 6.5, `cargo nextest run --workspace` runs 730 Rust tests; the
3 real-Dovecot tests run only in the `integration` profile.

```bash
just test                                                   # Rust and Vitest, no Docker
just dovecot-up && cargo nextest run --profile integration -p mrv-accounts
just dovecot-down
```

The `integration` profile in `.config/nextest.toml` runs only test binaries
named `real_*`, and the default profile leaves them out:

```bash
{{#include ../../../justfile:dovecot}}
```

## One test, explained

Thunderbird pins down the order of retried logins in
`test_configVerifier.js` by replacing the login with a stub that always
fails. Our port keeps the real logins and lets a fake IMAP server refuse
them all, then reads the order back from what the server saw: its command
log gives the mechanism of each attempt and its user-name log the name.

```rust,ignore
{{#include ../../../crates/mrv-accounts/src/verify/config_verifier_tests.rs:guess_config_logon_order}}
```

Each attempt opens a new connection, as Thunderbird's `verifyLogon` does, and
a password attempt sends `AUTHENTICATE PLAIN`, `AUTHENTICATE LOGIN` and the
`LOGIN` command before it counts as refused. Folding those into one
`user:password` entry gives exactly Thunderbird's list, and the outgoing
server is never touched because the incoming one never let anyone in.
