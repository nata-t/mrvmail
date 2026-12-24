# Data model

One migration, `0801_folder_remote_path.sql`:

```sql
{{#include ../../../crates/mrv-store/migrations/0801_folder_remote_path.sql}}
```

`folders.remote_path` is the server's name for a mailbox (NFC, in the
server's own delimiter); it is the key the reconciler matches on, so a
rename on the server is a delete and an insert, as in Panorama.

| Where | Key | Holds |
|---|---|---|
| `folder_properties` | `imap.subscribed` | 0 or 1, from LSUB or `\Subscribed` |
| `folder_properties` | `imap.attributes` | the raw LIST attributes, space-separated |
| `settings` scope `account:<id>` | `imap.server_id` | the server's ID response, for quirks |
| `settings` scope `account:<id>` | `imap.namespaces` | the NAMESPACE reply as JSON |
| `settings` scope `account:<id>` | `imap.use_subscription` | show only subscribed folders (default true) |
| `settings` scope `account:<id>` | `imap.use_compress`, `imap.use_condstore` | per-account switches (default true) |
| `settings` scope `ui` | `ui.folder_tree.collapsed` | the folded folder ids |

The reconciler never touches the client-owned flag bits (VIRTUAL, FAVORITE,
CHECK_NEW, OFFLINE, OFFLINE_EVENTS, ELIDED); the server-derived bits are
rewritten on every refresh.
