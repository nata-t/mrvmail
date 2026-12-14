# Data model

Three migrations. `PRAGMA user_version` is now 5.

## 0401: the mail core

`crates/mrv-store/migrations/0401_mail_core.sql` is the "Phase 4: local mail"
block of the plan's data model, copied byte for byte:

```sql
{{#include ../../../crates/mrv-store/migrations/0401_mail_core.sql}}
```

| Table | Holds |
|---|---|
| `accounts` | One row per account. Import creates a `local` one called Local Folders |
| `folders` | The folder tree (`parent_id`), with Thunderbird's folder flag bits and cached counts |
| `messages` | One row per message: header fields, flag bits, and the hash of the raw message in the blob store |
| `message_locations` | Which folders hold a message. A Gmail label is one more row, not a copy |
| `message_references` | The `References` chain, one row per ID in order, for threading |
| `threads` | One row per conversation, with cached counts and the latest date |
| `tags`, `message_tags` | Keywords such as `$label1`, read from `X-Mozilla-Keys` on import |
| `jobs` | The durable background queue (imports in this phase) |

## 0402: threading

`crates/mrv-store/migrations/0402_threading.sql` adds what JWZ threading needs:

```sql
{{#include ../../../crates/mrv-store/migrations/0402_threading.sql}}
```

- `thread_parent_id` keeps the tree inside a thread, like Panorama's
  `threadParent` column.
- `message_references_ref` answers "which messages point at this Message-ID?",
  so a late parent can adopt its replies.
- `messages_subject_key` serves subject threading when strict threading is off.

`subject_key` is the subject with reply prefixes (`Re:`, `Re[2]:`, localized
forms) removed, the same as Thunderbird. `Fwd:` is kept, so a forward starts
its own thread unless its references say otherwise.

## 0403: indexes for import

`crates/mrv-store/migrations/0403_import_indexes.sql` was added while writing
the repositories:

```sql
{{#include ../../../crates/mrv-store/migrations/0403_import_indexes.sql}}
```

- Importing the same mbox twice must add nothing, so each message checks
  whether its blob is already in the folder. Without an index on `blob_hash`
  every check reads the whole folder, and a 100,000-message import does ten
  billion row reads.
- `UNIQUE(account_id, parent_id, name)` doesn't stop two top-level folders
  with one name: their `parent_id` is NULL, and SQLite treats NULLs as
  different from each other. The partial unique index covers that case.

`crates/mrv-store/tests/schema.rs` snapshots `sqlite_master` after every
migration, so an edit to a committed migration fails the build.
