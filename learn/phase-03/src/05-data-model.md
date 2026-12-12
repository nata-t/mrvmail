# Data model

One new table, created by `crates/mrv-store/migrations/0301_settings.sql`:

```sql
{{#include ../../../crates/mrv-store/migrations/0301_settings.sql}}
```

`PRAGMA user_version` is now 2.

Each row is one setting. `scope` says who owns it, and `key` names it. `value`
holds JSON text, so the table never needs a new column for a new setting.

| Scope text | Rust value | Used from |
|---|---|---|
| `app` | `SettingScope::App` | Phase 3 |
| `account:<id>` | `SettingScope::Account(AccountId)` | Phase 6 |
| `identity:<id>` | added with identities | Phase 6.1 |

Keys this phase writes, all in the `app` scope:

| Key | Holds |
|---|---|
| `ui.tabs` | The open tabs and the selected one (session restore) |
| `ui.panes` | Pane sizes for the vertical and horizontal layouts |
| `ui.sidebar` | Which sidebar sections are collapsed |
| `ui.theme` | Theme, density and font scale |

The repository in `crates/mrv-store/src/repos/settings/` stores and reads the
text as given. Checking the key and the JSON is the core's job (see "Settings
in the core").
