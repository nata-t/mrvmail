# Architecture

Phase 6 adds accounts: where their settings come from, how a login proves
them, and where the password goes. So far the work sits in the core; the Add
Account screens (6.6) and the account settings (6.7) build on it.

```text
 email + name
      │ start_setup                                    AccountSetup (mrv-accounts)
      ▼                                                  emits SetupStage via AccountEvents
 ┌─ lookup task ───────────────────────────────────┐        │
 │ discover (autoconfig/)                          │        ▼
 │   from_isp ┐                                    │   EventBus (mrv-core)
 │   from_ispdb├─ first_successful ─▶ config       │   CoreEvent::AccountSetupProgress
 │   for_mx   ┘   (HttpClient, MxResolver: mrv-net)│        │
 │ nothing? guess_config (guess/)                  │        ▼
 │   try_order ─▶ HostDetector ─▶ probe ─▶ Dialer  │   webview (6.6)
 └──────────────────────────────┬──────────────────┘
                                ▼ Found / NotFound
 verify_setup(edited, Secret)
   ConfigVerifier (verify/)
     LogonOrder ─▶ verify_imap ─┐  SaslClient, mechanisms_for (mrv-net sasl/)
                   verify_smtp ─┴─ Wire ─▶ Dialer + TLS (mrv-net tls/, Pins)
                                ▼ Verified / Failed { role, failure }
 trust_certificate(sha256) ─▶ Pins for the next verify
 finish_setup
   duplicates ─▶ keychain (CredentialStore) ─▶ one write: accounts, identities,
                                               servers, credential_ref, tls.<role>.pinned_sha256
```

- **Three crates, three layers.** `mrv-net` knows the network: HTTP with
  redirect rules, MX lookups, TLS with pinning, the `Dialer`, SASL tokens. It
  knows nothing about accounts. `mrv-accounts` holds the config model,
  discovery, guessing, verification and the setup session. `mrv-core` wires
  them to its event bus and, from 6.6, to commands.
- **Everything that touches the network is injectable.** The HTTP client,
  the MX resolver and the dialer are passed in. Tests use `MockSite`,
  `FakeMxResolver` and `MapDialer`, which sends made-up host names such as
  `imap.test.test:993` to local fake servers; no test leaves the machine
  except the `integration` profile against Docker.
- **The password has one path.** It arrives as a `Secret`, is read only
  where a SASL token is built, and is stored only in the system keychain;
  the database holds the entry's name (`credential_ref`), never the secret
  (decision 0020).
- **Certificates are trusted by fingerprint.** A self-signed or expired
  certificate is shown with its SHA-256; once the user trusts it, logins pin
  it and the account keeps it as `tls.<role>.pinned_sha256`. A certificate
  for another host is never accepted (decision 0025).
- **A setup is a small state machine in memory.** `AccountSetup` keeps each
  setup under a `SetupId` until it is saved or cancelled; the lookup runs as
  a task so the UI can follow its stages and cancel it.

New crates: `mrv-accounts` and `mrv-net`. New tables: `identities` and
`servers` (migration 0601). New event: `AccountSetupProgress` beside
`AccountsChanged`.
