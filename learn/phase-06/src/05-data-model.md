# Data model

One migration adds the two tables an account needs beside its `accounts` row
(Phase 4).

```sql
{{#include ../../../crates/mrv-store/migrations/0601_accounts.sql}}
```

| Table | One row per | Notes |
|---|---|---|
| `identities` | sender identity | The From name and address, reply-to, organization and signature. One is `is_default`. |
| `servers` | incoming or outgoing server | `role` is `incoming` or `outgoing`; `security` and `auth` hold the text forms of `Security` and `AuthMethod`. |

`servers.credential_ref` names the keychain entry that holds the password. The
password itself never reaches SQLite (step 6.2.3 tests this on the raw bytes).

Account and identity options live in `settings` under the scopes
`account:<id>` and `identity:<id>`. A trusted self-signed certificate is the
`account:<id>` key `tls.<role>.pinned_sha256`.
