# The supervisor and MailBackend

**In one sentence:** the sync engine talks to servers through the
`MailBackend` trait, and one `AccountSupervisor` task per account owns the
connections and keeps the folders current.

**Where it lives:** `crates/mrv-sync/src/` · `backend/mail_backend.rs` ·
`imap_backend/` · `supervisor/` · `crates/mrv-core/src/sync_service.rs`

## MailBackend

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/backend/mail_backend.rs:mail_backend}}
```

Protocol crates never touch the store (02-architecture). `mrv-imap` speaks
IMAP and returns plain types; `mrv-sync` implements `MailBackend` on top of
it and writes the results. POP3 (Phase 20) and Exchange (Phase 21) will add
their own backends behind the same trait, and Phase 9 adds the message
methods.

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/imap_backend/imap_backend.rs:imap_list_folders}}
```

`ImapBackend::list_folders` is `DiscoverMailboxList` end to end: a
connection from the pool, LIST and LSUB per namespace, the tree with its
missing parents, roles by attribute and name, and a Trash created when
none exists (decision 0090). The listing plan (namespaces, server ID) is
recorded by the connector each time it opens a connection and shared
through `SessionFacts`.

## The connector

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/imap_backend/account_connector.rs:account_connector_open}}
```

The pool asks the `AccountConnector` for connections. It holds what
`AccountService::imap_login` read from the store: host and port, the saved
password or the `OAuth2` token manager, and the certificate pin the user
chose. An `OAuth2` account's `TokenManager` becomes the IMAP client's
`AccessTokens` through a small newtype, so `mrv-imap` never learns about
grants or the keychain.

## The supervisor

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/supervisor/account_supervisor.rs:spawn}}
```

Each account gets one tokio task. It refreshes folders at once, then waits
for `RefreshFolders` commands, and reports `Connecting`, `Online`,
`Offline` or `NeedsAuth` through `SyncEvents`, which the core turns into
`CoreEvent::AccountStatusChanged`. For an `OAuth2` account it also runs the
token refresher from Phase 7 and cancels it when the supervisor stops.

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/supervisor/account_supervisor.rs:failed}}
```

A failed refresh means `Offline` and a growing wait: 1 s, 2 s, 4 s, up to
5 minutes, reset by the next success. A refused login is different: no
retry can fix a wrong password or a revoked grant, so `NeedsAuth` waits
for the user, and a command (a manual refresh, a new sign-in) tries again.

## Wiring it into the core

```rust,ignore
{{#include ../../../../crates/mrv-core/src/sync_service.rs:start_all}}
```

`Core::sync().start_all()` runs at app launch and replaces the Phase 7
startup login check. It starts a supervisor for every mail account and
then follows `AccountsChanged`, so an account added in the setup wizard
gets its supervisor right away and a removed one stops. `mrv sync folders
<account-id>` does the same from the terminal and prints the tree.

```rust,ignore
{{#include ../../../../crates/mrv-core/src/sync_service.rs:start_supervisor}}
```

Everything the supervisor needs comes from the store: the login, the
connection limit (`imap.max_connections`, with Gmail's larger default),
COMPRESS and CONDSTORE switches, and whether deleting moves to Trash.
