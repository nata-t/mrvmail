# Data model

One table, created by `crates/mrv-store/migrations/0101_app_meta.sql`:

```sql
{{#include ../../../crates/mrv-store/migrations/0101_app_meta.sql}}
```

| Key | Value |
|---|---|
| `created_at` | When this database was created, in Unix milliseconds |
| `core_version_at_create` | The core version that created it |

Both rows are written the first time the database is opened and never changed
after. `PRAGMA user_version` is 1.

Connections use WAL, `synchronous=NORMAL`, `foreign_keys=ON`,
`cache_size=-200000` and `temp_store=MEMORY` (see "Opening the database").
