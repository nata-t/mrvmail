# 0020: Credential storage

- Status: Accepted
- Date: 2026-12-21
- Phase: 6.2

## Context
Password accounts need their passwords again for every login. Thunderbird
keeps them in its own login manager (`logins.json`, encrypted with a key in
`key4.db`, plain unless the user sets a primary password). On Linux, desktop
sessions already run a keychain that speaks the Secret Service D-Bus API
(GNOME Keyring, KWallet), unlocked with the session.

## Options
1. **System keychain only, through Secret Service; no plaintext fallback.**
   Passwords are encrypted at rest with the session; a missing or locked
   keychain makes password logins fail with a clear message.
2. Keychain, falling back to a file in the data folder: always works, but the
   fallback is a plaintext (or weakly obscured) password next to the
   database, and users wouldn't know which they got.
3. Our own encrypted store with a primary password, as Thunderbird: one more
   password to type, and a second store to keep safe.

## Decision
- Option 1. `KeyringStore` uses `keyring-core` with
  `zbus-secret-service-keyring-store` (the pieces the `keyring` 4 crate
  bundles), on zbus's own executor (`rt-async-io-crypto-rust`), so it needs no
  system libraries and works inside or outside tokio.
- Entries use `service = mrvmail` and
  `username = <protocol>://<username>@<host>:<port>`; `servers.credential_ref`
  stores that name, never the secret.
- `PlatformFailure` and `NoStorageAccess` become
  `CredentialError::Unavailable`; there is no plaintext fallback.
- The store connects on first use, so the app starts without a keychain.
- Secrets are `Secret(Zeroizing<String>)`: wiped on drop, printed as
  `Secret(***)`, never serialized.

## Consequences
- `secret-tool search --all service mrvmail 2>/dev/null | grep -v '^secret ='` lists every saved mrvmail password.
- Headless runs (CI, servers) have no Secret Service: tests use
  `MemoryStore`, and the live keychain test is ignored unless asked for.
- OAuth tokens (Phase 7) use the same store and naming.
- macOS and Windows (decision 0008) add their native stores behind the same
  trait.
