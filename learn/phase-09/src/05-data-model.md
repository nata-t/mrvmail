# Data model

## Migration `0901_folder_sync_state`

```sql
{{#include ../../../crates/mrv-store/migrations/0901_folder_sync_state.sql}}
```

| Column | Meaning |
|---|---|
| `uid_validity` | The UIDVALIDITY the folder's locations were synced under; a change means a reset (9.6) |
| `uid_next` | The last `[UIDNEXT]` seen; kept when a `SELECT` omits it |
| `highest_modseq` | The last `HIGHESTMODSEQ`; `NULL` without CONDSTORE |
| `last_sync_at`, `last_full_sync_at` | Unix seconds; the footer's "2 min ago" |
| `last_error` | Why the last sync failed; cleared by the next success |

The row is written in two steps by the initial sync: `uid_validity` before
any message, the rest at the end.

## Existing tables used

- `message_locations.remote_uid` and `modseq`: the per-folder UID and flag
  cache (`known_uids`, `flags_by_uid`, `remove_uids`, `headers_missing_snippet`).
- `messages.body_state = 1` (headers only) and `snippet IS NULL` mark a
  message waiting for the preview fetch; `set_snippet` fills it without
  touching the attachment rows.

## Settings and properties (later steps)

`settings`, scope `account:<id>`: `sync.prefetch_enabled`,
`sync.prefetch_max_age_days`, `sync.prefetch_max_message_kb` (0 means no
limit, decision 0028), `sync.full_fetch_max_kb`. `folder_properties`:
`imap.condstore_broken`.
