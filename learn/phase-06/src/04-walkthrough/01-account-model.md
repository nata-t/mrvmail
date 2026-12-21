# The account model

An account is three kinds of rows: one `accounts` row (Phase 4), one or more
`identities`, and an incoming and an outgoing `servers` row. Before anything is
saved, discovery and the user work on an `AccountConfig`, a copy of
Thunderbird's `AccountConfig.sys.mjs` without the Exchange fields.

## The config

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/model/account_config.rs:account_config}}
```

Each server is a `ServerConfig`:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/model/server_config.rs:server_config}}
```

`Protocol`, `Security`, `AuthMethod`, `AccountKind` and `ServerRole` live in
`mrv-types`, because `mrv-store`, `mrv-net` and the protocol clients all use
them. Each is stored as text with one spelling, used both in SQLite and over
IPC (`"starttls"`, `"cram-md5"`).

## Placeholders

An autoconfig file can't know the user's address, so it writes
`%EMAILLOCALPART%` or `%EMAILADDRESS%` where the username goes. Once the user
has typed their name and address, the placeholders are filled in:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/model/placeholders.rs:replace_placeholders}}
```

## Saving

`AccountService::create_account` refuses a config that still has a placeholder
or an empty host, port or username. Then one writer job inserts every row, so
an account never exists without its servers:

```rust,ignore
{{#include ../../../../crates/mrv-accounts/src/service/account_rows.rs:insert_account_rows}}
```

The service sits below `mrv-core`, so it can't name `CoreEvent`. It reports
through the `AccountEvents` trait, and the core's event bus turns
`accounts_changed()` into `CoreEvent::AccountsChanged`, which the webview hears
as a reason to refetch `accountsList()`.

## Why only a `credential_ref`

`servers.credential_ref` names a keychain entry; the password itself never
touches SQLite. A database file is easy to copy, back up or attach to a bug
report. The keychain is locked with the user's session. The next page covers
how the secret gets there.
