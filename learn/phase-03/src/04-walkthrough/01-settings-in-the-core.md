# Settings in the core

**In one sentence:** the core keeps every setting and piece of UI state as JSON
in one `settings` table, checks keys and sizes on the way in, and announces each
write with `SettingChanged`.

**Where it lives:** `crates/mrv-store/migrations/0301_settings.sql` ·
`crates/mrv-store/src/repos/settings/` · `crates/mrv-core/src/settings/`

## The idea

Thunderbird keeps preferences in `prefs.js` and its open tabs in a separate
`session.json`. Two files means two formats, two save paths and two ways to get
corrupted. mrvmail already has one SQLite database (decision 0003), so tabs,
pane sizes and the theme go there too. Each row is a `scope`, a `key` and a JSON
`value`, so a new setting never needs a migration.

The work is split in two layers. The **repository** in `mrv-store` only reads
and writes text. The **service** in `mrv-core` owns the rules: what a key may
look like, how big a value may be, and telling the rest of the app that
something changed. The UI never talks to the database directly; it calls the
service through Tauri commands (next page).

A setting that can't be read must never stop the app. Thunderbird's
`SessionStoreManager` treats a broken session file as "no saved state" and
carries on. The service does the same: a stored value that isn't JSON reads as
`None`, with a warning in the log. The UI then applies its own fallback.

## The code

**File:** `crates/mrv-store/src/repos/settings/settings_repo.rs`

```rust
{{#include ../../../../crates/mrv-store/src/repos/settings/settings_repo.rs:set_setting}}
```

**What it does:** stores one value, replacing the old one if the `(scope, key)`
pair already exists.

**Why it's written this way:** `ON CONFLICT … DO UPDATE` is a true upsert in a
single statement. `INSERT OR REPLACE` would delete and re-insert the row, which
matters once other tables point at rows.

**File:** `crates/mrv-core/src/settings/service.rs`

```rust
{{#include ../../../../crates/mrv-core/src/settings/service.rs:settings_service_set}}
```

**What it does:** rejects values over 256 KiB, writes the JSON, then emits
`CoreEvent::SettingChanged { scope, key }`.

**Why it's written this way:** the event fires only after the write succeeds,
so a listener that re-reads the setting always sees the new value. The scope
travels as its stored text (`app`, `account:3`), the same string the UI uses in
its query keys.

Keys are checked by `SettingKey::parse` in `crates/mrv-core/src/settings/key.rs`:
lowercase segments separated by dots, such as `ui.tabs`, at most 128 bytes.
Taking a `SettingKey` instead of a `&str` means an unchecked key can't reach the
database.

## Try it

```bash
cargo nextest run -p mrv-store settings
```

```bash
cargo nextest run -p mrv-core --test settings
```

The second command runs `settings_survive_a_restart`, which writes `ui.panes`,
shuts the core down, opens it again and reads the same value back.
