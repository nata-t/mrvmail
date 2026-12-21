# The keychain

A password is needed for every login, so it has to be stored somewhere. It is
never stored in SQLite: the database file is easy to copy, back up or attach to
a bug report. It goes to the desktop's keychain instead (GNOME Keyring or
KWallet), which is encrypted and unlocked with the user's session
(decision 0020).

## The trait

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/credentials/store.rs:credential_store}}
```

Each entry is named by a key:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/credentials/store.rs:credential_key}}
```

In a terminal, `secret-tool search service mrvmail` lists them.

## Keeping the secret out of sight

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/credentials/secret.rs:secret}}
```

A `Secret` can still be read on purpose, through `expose()`, by the code that
logs in. Everything else (log lines, error messages, `{:?}` in a test failure)
sees `Secret(***)`.

## The real keychain

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/credentials/keyring_store.rs:keyring_store}}
```

Errors are sorted into two kinds. A keychain that is missing or locked is
`Unavailable`, and the user can fix that by starting or unlocking it. There is
no fallback to a file:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/credentials/keyring_store.rs:credential_error}}
```

Tests use `MemoryStore`, a `HashMap` behind the same trait. One ignored test,
`keyring_live`, talks to the real Secret Service on a desktop.

## Saving a password

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/passwords.rs:set_password}}
```

The keychain call blocks on D-Bus, so it runs on tokio's blocking pool. The
keychain write comes first: if it fails, no `credential_ref` points at a
missing entry.

The `no_secret_on_disk` test saves a password, then reads every byte of the
database, its WAL file, its shared-memory file, the blob folder and a
trace-level log, and fails if the password appears anywhere.
