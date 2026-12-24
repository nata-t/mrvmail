# Session setup

**In one sentence:** after the login, `after_authenticated` runs the
commands that shape the rest of the session (NAMESPACE, COMPRESS, ENABLE
and ID), each only if the server announces it.

**Where it lives:** `crates/mrv-imap/src/auth/` · `crates/mrv-imap/src/connection/session_setup.rs` ·
`deflate.rs` · `timeouts.rs`

## Signing in

`authenticate` tries each mechanism the account's method allows, in
Thunderbird's `ChooseAuthMethod` order, skipping any the server doesn't
offer. For a password that's PLAIN, then LOGIN, then the `LOGIN` command.
Each attempt is a fresh exchange, so a second mechanism never answers the
first one's challenge (`test_imapAuthStaleChallenge.js`). An `OK` that
arrives before the client proved anything is not a login
(`test_imapCramMD5NoChallenge.js`).

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/auth/login.rs:authenticate}}
```

OAuth tokens come through a small `AccessTokens` trait. The account's
Phase 7 `TokenManager` implements it, which keeps this crate free of the
store and the keychain. A refused token is retried once with a fresh one,
Thunderbird's first recovery step.

## After the login

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/connection/session_setup.rs:after_authenticated}}
```

The order is Thunderbird's `ProcessAfterAuthenticated`. Two differences are
deliberate:

- **One ENABLE.** Thunderbird sends `ENABLE CONDSTORE` and
  `ENABLE UTF8=ACCEPT` separately, and its `use_condstore` defaults to off.
  We send one `ENABLE QRESYNC CONDSTORE UTF8=ACCEPT` with whatever the server
  announces, because Phase 9's sync is built on QRESYNC.
- **Namespaces before UTF-8.** NAMESPACE runs before ENABLE, so its prefixes
  are always in modified UTF-7. 8.4.1 decodes them that way.

## Why COMPRESS waits until after the login

Some servers sit behind proxies that log in for them. Compressing before the
login would hide the login from the proxy, so Thunderbird compresses only
afterwards, and so do we. The subtle part is the first compressed bytes:
Dovecot sends them in the same packet as its `OK`. The driver hands the
client one line at a time, so whatever follows the `OK` is still raw and can
be inflated first:

```rust,ignore
{{#include ../../../../crates/mrv-imap/src/connection/driver.rs:start_compression}}
```

## Timeouts

Each read and write has an inactivity limit, as Thunderbird sets on its
socket: 160 s to connect, 100 s per command, and 20 s for APPEND, which
should answer at once. A copy or move of more than 2400 messages gets 40
messages a second. After a timeout, or a reply with a tag we never sent
(`test_imapOutOfStepResponse.js`), the connection is dropped: its state can't
be trusted.

## Try it

```bash
cargo nextest run -p mrv-imap auth session_setup compress timeouts
just dovecot-up && cargo nextest run --profile integration -p mrv-imap
```
