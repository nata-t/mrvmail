# The config verifier

**In one sentence:** `ConfigVerifier` proves a whole config, retrying the
incoming login with the other form of the username and the next sign-in
method exactly as Thunderbird does, then proves the outgoing server; the
setup session wraps it for the UI.

**Where it lives:** `crates/mrv-accounts/src/verify/config_verifier.rs` ·
`verify/logon_order.rs` · `crates/mrv-accounts/src/service/setup_session/`

## The idea

Providers disagree on usernames: some want `ann@example.com`, some want
`ann`. Config files say which, guessing can't, and users get it wrong. So a
refused login is tried again with the other form, and then both forms with
the next method the server offers. Thunderbird's `tryNextLogon` does this,
and its `test_configVerifier.js` pins down the order with every login
failing:

| Config | Attempts |
|---|---|
| Guessed, username is the address | `ann@x:cram-md5`, `ann:cram-md5`, `ann:password`, `ann@x:password` |
| Username is the local part | `ann:cram-md5`, `ann@x:cram-md5`, `ann:password`, `ann@x:password` |

## The order

**File:** `crates/mrv-accounts/src/verify/logon_order.rs`

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/logon_order.rs:logon_order}}
```

**What it does:** each call changes the config to the next login to try.
The three branches are Thunderbird's: switch to the address, go back to the
saved username, or move to the next method (and the outgoing server with
it, if it used the method that broke).
**Why it's written this way:** it is a pure state machine, so the order is
testable without servers; the ports of the two Thunderbird tests still run
against the fake servers and read the order back from their logs.

## Verifying a config

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/verify/config_verifier.rs:verify}}
```

Two differences from Thunderbird. Only a refused login is retried: four
attempts can't fix a certificate, a missing STARTTLS or a dead network, so
those stop at once. And the failure says which server failed, so a
certificate is trusted for the right one.

## Duplicates

Before saving, `finish_setup` refuses an incoming server that an account
already signs in to, also when the username is the local part and the saved
one is the address:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/duplicates.rs:find_existing_incoming}}
```

## The setup session

The UI needs more than one call: look the settings up, let the user edit
them, try the password, maybe trust a certificate, save. `AccountSetup` keeps
each setup in memory under a `SetupId` and reports every step as a
`SetupStage`:

```rust,ignore
{{#include ../../../../crates/mrv-types/src/setup.rs:setup_stage}}
```

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/setup_session/mod.rs:start_setup}}
```

`start_setup` returns at once; the lookup runs as its own task, so the UI
can show "Trying imap.example.com:993" for each probe and cancel the whole
thing. The config is stored before `Found` goes out, so whoever hears it can
fetch it right away:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/setup_session/lookup.rs:run_lookup}}
```

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/setup_session/verify.rs:verify_setup}}
```

A refused certificate is remembered with its server. `trust_certificate`
only accepts that exact fingerprint, and never one made for another host;
when both servers live on the same host, as on a home server, one decision
covers both:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/setup_session/verify.rs:trust_certificate}}
```

Saving puts the password in the keychain first, then writes the rows, their
`credential_ref`s and the pinned fingerprints in one transaction:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/setup_session/finish.rs:save_pins}}
```

## Try it

```bash
cargo nextest run -p mrv-accounts config_verifier logon_order duplicates
cargo nextest run -p mrv-accounts --test setup_flow
```

`setup_flow` runs the whole thing against a wiremock ISPDB and the fake
servers: found, verified and saved; nothing published, so guessed; a wrong
password; and a self-signed certificate trusted for each server in turn.
