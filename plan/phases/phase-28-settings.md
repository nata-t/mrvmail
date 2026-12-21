# Phase 28: Settings and preferences

> Part I: Settings and migration · Previous: [Phase 27](phase-27-security-hardening.md) · Next: [Phase 29](phase-29-tb-import-export.md)

## Goal and visible result

**Goal:** Replace the loose `settings.get/set` keys of earlier phases with a
typed settings schema in Rust (one serde tree per scope: app, account,
identity), with defaults taken from Thunderbird's pref files, validation,
versioned migrations and change events. Build the complete settings UI on
it, plus density and font size, customizable shortcuts and settings search.

**Visible result:** Run `just dev` and press `Ctrl+,`.

1. The settings modal shows **General, Appearance, Reading, Composing,
   Notifications, Privacy & Security, Accounts, Shortcuts** in the left nav.
2. Appearance → Density **Compact**: the message list rows shrink at once.
   `Ctrl+=` three times makes all text larger; `Ctrl+0` resets it.
3. Type "autosave" in the settings search box: the Composing → "Save drafts
   every N minutes" row is shown and highlighted.
4. Shortcuts → "Archive" → press `a`: the binding changes. Trying `r`
   (already "Reply") shows "Used by Reply" with a Replace button.
5. Accounts → your IMAP account → Server: change "Check for new messages
   every" to 5 minutes. Restart the app: every change is still there.
   `mrv settings list --scope app` prints only the values you changed.

## Pre-phase checklist

- [ ] Phase 27 is marked done in `plan/README.md`.
- [ ] Decisions 0067 (settings schema and versioning) and 0068 (shortcut customization) are written as Proposed in 28.1.1 and 28.5.1 and accepted by the user.
- [ ] Phase 3.7 settings shell (`features/settings/`, migration `0301_settings.sql`) and Phase 3.6 keymap exist.
- [ ] List every settings key used so far: `rg -n "settings\.(get|set)\(" crates apps/desktop/src` and keep the list for 28.2.4.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 28` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/mailnews.js` | Defaults for threading, sort, compose, MDN/DSN, server defaults (`mail.server.default.*`), identity defaults (`mail.identity.default.*`), biff alerts, junk, phishing, remote images | **Copy** the defaults listed in the key group table below; each field comments its pref name |
| `TB/mail/app/profile/all-thunderbird.js` | App overrides: `mail.openMessageBehavior`, `mail.tabs.*`, `mail.threadpane.*`, `offline.*`, `mail.compose.attachment_reminder`, `big_attachments.*`, `warn_public_recipients.*`, `mail.uidensity`, `mail.uifontsize` | **Copy** (these override `mailnews.js` where both exist) |
| `TB/mail/extensions/am-e2e/prefs/e2e-prefs.js` | Identity security defaults | **Copy** (already used by Phase 25.6) |
| `TB/mail/components/preferences/general.inc.xhtml`, `general.js` | General pane: start page, default client, mark-as-read delay, open behavior, close on delete, dark reader, disk space | **Copy** which settings exist; **Skip** browser-only items (smooth scroll, download dir, update UI) |
| `TB/mail/components/preferences/appearance.inc.xhtml`, `appearance.mjs` | Cards/table view, card rows, default sort and threading for new folders, tab bar options | **Copy** |
| `TB/mail/components/preferences/compose.inc.xhtml`, `compose.js` | Compose pane: format, autosave, attachment reminder, spellcheck, forward mode, big attachments | **Copy** |
| `TB/mail/components/preferences/privacy.inc.xhtml`, `privacy.js` | Remote content and exceptions, junk, phishing, passwords | **Copy**; passwords pane becomes a note that the OS keychain holds them |
| `TB/mail/components/preferences/notificationsPane.inc.xhtml`, `notificationsPane.mjs` | Biff alert options | **Copy** |
| `TB/mail/components/preferences/receipts.js` | MDN return-receipt policy | **Copy** |
| `TB/mail/components/preferences/findInPage.js` | `searchFunction`, `searchWithinNode`, `highlightMatches`: search over pane text | **Simplify**: search a typed registry, not the DOM |
| `TB/mailnews/base/prefs/content/` (`am-server.js`, `am-copies.js`, `am-addressing.js`, `am-junk.js`, `am-offline.js`, `am-offline-retention.js`, `am-archiveoptions.js`, `am-identity-edit.js`) | Per-account and per-identity settings | **Copy** the lists; rebuild the UI from the references |
| `TB/mailnews/extensions/mdn/am-mdn.js` | Per-account MDN override (`use_custom_prefs`) | **Copy** as `Option<…>` overrides |
| `TB/mail/modules/UIDensity.sys.mjs` | `MODE_COMPACT`/`MODE_NORMAL`/`MODE_TOUCH`, `mail.uidensity`, `uidensitychange` event | **Copy** |
| `TB/mail/modules/UIFontSize.sys.mjs` | `MIN_VALUE` 9, `MAX_VALUE` 30, `DEFAULT` 0 (= OS size), `increaseSize`/`reduceSize`/`resetSize`, `updateMessageBrowser` | **Copy** |
| `TB/mail/modules/ShortcutsManager.sys.mjs` | `Shortcut` shape (id, key, modifiers per platform, context), `matches` (throws on conflicting matches), `getShortcutStrings` | **Copy** the model; conflicts are rejected when saving instead of at keydown |
| `TB/mail/components/customizableshortcuts/content/shortcuts-container.mjs`, `widgets/shortcut-row.mjs` | The customization UI shell | **Copy** the layout idea |

**Thunderbird tests to port:**

- `TB/mail/components/preferences/test/browser/browser_general.js`, `browser_compose.js`, `browser_privacy.js` → component tests that each control writes the right settings path (`features/settings/pages/*/*.test.tsx`)
- `TB/mail/components/customizableshortcuts/test/browser/browser_shortcutsContainer.js` → `features/settings/pages/shortcuts/shortcuts-page.test.tsx` (opens and lists shortcuts)

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `settings-modal` | 28.3.1–28.3.8, 28.6.2 | Nav, page header, sections, scroll; search box in the nav |
| `settings-row` | 28.3.x, 28.5.4 | Switch, select, number and text rows; description; reset link |
| `keyboard-shortcuts-sheet` | 28.5.4, 28.5.5 | Key caps style for bindings |
| `signature-editor` | 28.3.8 | Reused on the identity page |
| `dialog` | 28.5.4 | Conflict confirmation |
| `inbox-list` | 28.4.3 | Density check |

**Library entries** (from `design/references/usage-map.md`; `design.py refs 28` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U11** security visuals (Enterprise); **U14** help lists (Guides).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

No new tables. Settings stay in `settings` (Phase 3, `0301_settings.sql`).
Two rules change:

- Only values the user changed are stored, like `user_pref` in a `prefs.js`.
  Defaults live in code, so a new release can change a default.
- `app_meta` gets a row `settings_schema_version` (integer), used by
  28.2.4.

**Key groups.** Paths are dotted (`compose.autosave_interval_min`). Each row
lists the main keys; the full list is the Rust structs.

| Group | Scope | Keys and defaults | TB source |
|---|---|---|---|
| `general` | app | `start_with_last_tabs` true, `open_message_behavior` tab, `close_message_on_delete` false, `close_to_tray` false (10.5.4) | `mail.openMessageBehavior` 2, `mail.close_message_window.on_delete`, `mail.closeToTray` |
| `reading` | app | `mark_read_auto` true, `mark_read_delay_secs` null (5 when on), `dark_message_bodies` true, `prefer_plaintext` false, `conversation_view` true, `show_all_headers` false (5) | `mailnews.mark_message_read.*`, `mail.dark-reader.enabled`, `mailnews.display.prefer_plaintext` |
| `appearance` | app | `theme` system, `density` normal, `font_size_px` 0, `list_view` cards, `cards_row_count` 3 | `mail.uidensity` 1, `mail.uifontsize` 0, `mail.threadpane.listview` 0, `cardsview.rowcount` 3 |
| `threading` | app | `default_threaded` true, `strict` true, `without_re` false, `correct` true, `localized_re` "" (names from 4.5) | `mailnews.default_view_flags` 1, `mail.strict_threading`, `mail.thread_without_re`, `mail.correct_threading`, `mailnews.localizedRe` |
| `threadpane` | app | `default_sort` date, `default_order` descending, `use_correspondents` true | `mailnews.default_sort_type` 18, `default_sort_order` 2, `mail.threadpane.use_correspondents` |
| `tabs` | app | `load_in_background` false, `auto_hide_single_tab` true | `mail.tabs.loadInBackground`, `mail.tabs.autoHide` |
| `notifications` (biff) | app | `show_alert` true, `show_preview` true, `show_subject` true, `show_sender` true, `preview_length` 40, `play_sound` true, `show_tray_icon` true, `badge_counts_new` false | `mail.biff.*` |
| `compose` | app | `default_format` html, `send_format` auto, `collect_outgoing` true (13), `snippets` [] (14), `autosave` true, `autosave_interval_min` 5, `default_to_paragraph` false, `attachment_reminder` true, `big_attachment_kb` 5120, `public_recipients_threshold` 15, `spellcheck_before_send` false, `forward_mode` inline, `undo_send_secs` 10 | `mail.compose.*`, `mail.default_send_format`, `mail.collect_email_address_outgoing`, `mail.SpellCheckBeforeSend`, `mail.forward_message_mode` |
| `privacy` | app | `block_remote_content` true, `remote_content.trusted_domains` [] (5), `phishing_detection` true, `block_trackers` true, `index_decrypted` false | `mailnews.message_display.disable_remote_image`, `mail.trusteddomains`, `mail.phishing.detection.enabled`; the last two are ours (27, 25) |
| `junk` | app | `mark_read_on_junk` false, `manual_mark_action` move, `manual_mark_marks_read` true, `not_junk_marks_unread` true, `threshold`, `max_tokens` 100000 (17) | `mail.spam.*` |
| `receipts` (MDN/DSN) | app | `mdn_enabled` true, `mdn_not_in_to_cc` ask, `mdn_outside_domain` ask, `mdn_other` ask, `request_mdn` false, `dsn_request` false | `mail.mdn.report.*`, `mail.receipt.request_return_receipt_on`, `mail.dsn.always_request_on` |
| `offline` | app | `startup_state` remember, `send_unsent_on_online` ask, `download_on_offline` ask, `auto_detect` true | `offline.*` (all-thunderbird.js) |
| `sync` | app | `work_offline` false (11.7.1) | `offline.startup_state` |
| `compaction` | app | `threshold_mb` 500, `prompt` true (18) | `mail.purge_threshhold_mb`, `mail.purge.ask` |
| `ai` | app | `chunking.enabled` false (15.8.2); the other `ai.*` keys are added by Phase 35 | ours |
| `security` | app | `e2ee_auto_enable` false, `e2ee_auto_disable` false | `mail.e2ee.*` |
| `server` | account | `check_on_startup` true, `check_new_mail` true, `check_every_minutes` 10, `check_all_folders` false, `empty_trash_on_exit` false (6.7.1) | `mail.server.default.login_at_startup`, `check_new_mail`, `check_time`, `check_all_folders_for_new`, `empty_trash_on_exit` |
| `imap` | account | `use_idle` true, `delete_model` move_to_trash, `expunge_after_delete` false (11.3), `trash_folder`, `use_subscription` true, `max_connections` 5, `cleanup_inbox_on_exit` false (6.7.1), `use_compress` true, `use_condstore` true (8.2.4); server state `server_id`, `namespaces` (8), `condstore_broken` (9) is typed too, with no UI | `mail.server.default.use_idle`, `delete_model` 1, `mail.imap.expunge_after_delete` |
| `biff` | account | `notify` true (10.4) | `mail.server.default.notify.on` |
| `sync` | account | `poll_jitter` true, `use_status` true, `visible_folder_interval_s` 120 (10.2.1), `prefetch_enabled` true, `prefetch_max_age_days` 0, `prefetch_max_message_kb` 0 (0 = no limit, decision 0028), `full_fetch_max_kb` 2048 (9) | `mail.biff.add_interval_jitter`, `mail.imap.use_status_for_biff`, `offline_download`, `autosync_max_age_days` |
| `smtp` | account | `clientid` (UUID on first use), `max_size` (learned from EHLO `SIZE`) (13) | `mail.smtpserver.*.clientid` |
| `junk` | account | `spam_level` 100, `move_on_junk` false, `move_target`, `purge_junk` false, `purge_junk_days` 14, `trust_server_filter`, `server_filter_name` SpamAssassin, `whitelist_contacts` (17) | `mail.server.default.spamLevel`, `moveOnSpam`, `purgeSpam*`, `useServerFilter` |
| `filters` | account | `logging` true, `periodic_minutes` 10 (16) | ours |
| `retention` | account | `default` (JSON: days, keep, apply_to_starred, offline_body_days) (18) | `mail.server.default.retainBy`, `daysToKeepHdrs` |
| `receipts` | account | `override` null (use app values) | `am-mdn.js use_custom_prefs` |
| `compose` | identity | `compose_html` true, `auto_quote` true, `reply_on_top` false, `sig_bottom` true, `sig_on_reply` true, `sig_on_forward` false, `suppress_sig_separator` false (14), `autocomplete_my_domain` false (22) | `mail.identity.default.*` |
| `copies` | identity | `fcc_enabled` true, `fcc_folder`, `fcc_reply_follows_parent` false, `drafts_folder`, `templates_folder`, `archive_enabled` true, `archives_folder`, `bcc_self`, `bcc_list`, `cc_list` (6.7.1) | `fcc`, `fcc_folder_picker_mode`, `fcc_reply_follows_parent`, `archive_enabled` |
| `archive` | identity | `granularity` yearly, `keep_folder_structure` false, `recreate_inbox` false (18) | `archive_granularity` 1, `archive_keep_folder_structure` |
| `e2e` | identity | from Phase 25.6.1 and 26 | `e2e-prefs.js` |
| `shortcuts` | app | `overrides` `{}` | ours (28.5) |

## Sub-phases and steps

### 28.1 Typed settings schema

**Outcome:** Every setting has a Rust type, a default traced to Thunderbird,
and a validation rule.

- [ ] **28.1.1 Write decision 0067** (`plan/decisions/0067-settings-schema.md`): serde structs per scope in `mrv-types`; storage of changed leaves only; dotted paths; `#[serde(default)]` everywhere so missing keys take defaults and unknown keys are kept but ignored; versioned migrations in `mrv-core`. Compare with one JSON blob per scope (simpler, but no per-key change events) and with TB's flat prefs (no types). **Check:** file exists; user accepted.
- [ ] **28.1.2 Create the scope and path types.** `crates/mrv-types/src/settings/mod.rs` (re-exports), `scope.rs` (`SettingsScope { App, Account(AccountId), Identity(IdentityId) }` with `to_db()`/`from_db()` matching `'app' | 'account:<id>' | 'identity:<id>'`), `path.rs` (`SettingPath` newtype: Phase 3.1.2's `SettingKey` moved down from `mrv-core` with the same rules, `^[a-z][a-z0-9_]*(\.[a-z0-9_]+)*$`, at most 128 bytes; `mrv-core` re-exports it as `SettingKey`). **Check:** `cargo nextest run -p mrv-types settings::scope`.
- [ ] **28.1.3 Write the app groups.** One file per group under `crates/mrv-types/src/settings/app/`: `general.rs`, `reading.rs`, `appearance.rs`, `threading.rs`, `threadpane.rs`, `tabs.rs`, `notifications.rs`, `compose.rs`, `privacy.rs`, `junk.rs`, `receipts.rs`, `offline.rs`, `sync.rs`, `compaction.rs`, `ai.rs`, `security.rs`, `shortcuts.rs`, each a struct deriving `Serialize, Deserialize, specta::Type, Clone, Debug, PartialEq` with a hand-written `Default` whose fields comment the TB pref (`// mail.compose.autosaveinterval (mailnews.js)`). Enums replace TB integers (`ReplyPosition::Below` for `reply_on_top` 0). `app/mod.rs` has `AppSettings` with one field per group. **Check:** `cargo build -p mrv-types`.
- [ ] **28.1.4 Write the account and identity groups.** `settings/account/{server,imap,biff,sync,smtp,junk,filters,retention,receipts}.rs` with `AccountSettings`; `settings/identity/{compose,copies,archive}.rs` with `IdentitySettings`; every key in the key-group table above (including those Phases 4–27 already use) is a field, which also holds `e2e: IdentitySecuritySettings` (moved from `mrv-crypto` in Phase 25.6.1 to here, with a re-export left in `mrv-crypto`). **Check:** `cargo build --workspace`.
- [ ] **28.1.5 Add the Thunderbird pref map.** `crates/mrv-types/src/settings/tb_pref_map.rs`: `pub const TB_PREF_MAP: &[TbPrefMapping]`, each `{ tb_pref: "mail.compose.autosaveinterval", path: "compose.autosave_interval_min", scope: ScopeKind::App, kind: TbValueKind::Int, tb_default: TbValue::Int(5), convert: Convert::Identity }`. Converters cover enums (`mail.identity.*.reply_on_top` 0/1/2), booleans stored as ints, and `-1` meaning "none". Phase 29.2 uses the same map to import prefs. **Check:** test `defaults_match_tb_map` converts every `tb_default` and compares with the struct default at `path`.
- [ ] **28.1.6 Validate values.** `crates/mrv-types/src/settings/validate.rs`: `trait Validate { fn validate(&self) -> Result<(), SettingsError>; }` per group, with ranges: `autosave_interval_min` 1–60, `font_size_px` 0 or 9–30 (`UIFontSize.MIN_VALUE`/`MAX_VALUE`), `preview_length` 0–200, `check_every_minutes` 1–1440, `big_attachment_kb` ≥ 1, `public_recipients_threshold` ≥ 2, `purge_junk_days` ≥ 1. **Check:** table tests for each bound.
- [ ] **28.1.7 Export setting paths.** `fn all_setting_paths() -> Vec<SettingPathInfo { scope, path, kind }>` built from serializing each default struct; `just bindings` also writes `apps/desktop/src/shared/core-client/setting-paths.json`. **Check:** the JSON lists `compose.autosave_interval_min`.
- [ ] **28.1.8 Commit.** `feat(settings): add typed settings schema with thunderbird defaults`.

### 28.2 Settings storage and scopes

**Outcome:** The core loads, validates, writes and migrates typed settings and
emits events when they change.

- [ ] **28.2.1 Flatten and unflatten.** `crates/mrv-core/src/settings/flatten.rs`: `fn unflatten(rows: Vec<(String, Value)>) -> Value` and `fn flatten(value: &Value) -> Vec<(String, Value)>`. **Check:** round-trip property test with `proptest`.
- [ ] **28.2.2 Load a scope.** `settings/load.rs`: `fn load<T: DeserializeOwned + Default + Validate>(store, scope) -> Result<Loaded<T>, SettingsError>`. A row that fails to deserialize or validate is skipped (default used), logged, and reported in `Loaded::repaired`, which emits `CoreEvent::SettingsRepaired { scope, paths }`. **Check:** test with a stored `"compose.autosave_interval_min": "abc"` → default 5 and one repaired path.
- [ ] **28.2.3 Write and reset.** `settings/write.rs`: `fn set(scope, path, value: Value)` loads the scope, applies the leaf, validates the whole struct, then writes one row through the writer actor; writing the default value deletes the row. `fn reset(scope, path)` deletes it. Both emit the Phase 3.1.2 `CoreEvent::SettingChanged { scope, key }`, once per changed path. `settings/resolve.rs` holds the few app→account overrides (`resolve_receipts(account)` uses the account override when set, as `am-mdn.js` does). **Check:** tests for validation failure (no write), default deletion, event emission.
- [ ] **28.2.4 Version and migrate.** `settings/migrate.rs`: `pub const SETTINGS_SCHEMA_VERSION: u32 = 1;` and `MIGRATIONS: &[SettingsMigration { to, ops: &[MigrationOp] }]` where `MigrationOp` is `Rename { from, to }`, `MoveScope`, `Transform { path, f }` or `Drop { path }`. `Core::open` runs pending migrations in one transaction after the SQL migrations and updates `app_meta.settings_schema_version`. Migration 1 moves the pre-schema keys found in the pre-phase list (for example `ui.theme` from Phase 3.7.3 into `appearance.*`). Keys that Phases 4–27 already wrote under the names in the table above keep their paths. **Check:** `crates/mrv-core/tests/settings_migrate.rs` starts from a version-0 fixture DB and checks the final rows; running twice is a no-op.
- [ ] **28.2.5 Service, commands, CLI.** Extend the Phase 3.1.2 `SettingsService` in `crates/mrv-core/src/settings/service.rs` with typed `app()`, `account(id)`, `identity(id)`, `set`, `reset`, `export_json()` (used by 29.7); `Core::settings()` already exists (3.1.2). Tauri commands in `src-tauri/src/features/settings/commands.rs`. CLI `mrv settings list|get|set|reset` in `crates/mrv-cli/src/commands/settings.rs`. **Check:** `cargo run -p mrv-cli -- settings set --scope app compose.autosave_interval_min 3 --data-dir .devdata`, then `settings list` shows it; `just bindings`.
- [ ] **28.2.6 Frontend hooks.** `apps/desktop/src/features/settings/use-settings.ts`: `useAppSettings()`, `useAccountSettings(id)`, `useIdentitySettings(id)` (TanStack Query). Extend the Phase 3.1.7 `useSetting` in `shared/core-client/settings/use-setting.ts` to `useSetting(scope, path)` returning `[value, set, reset]` with optimistic update and rollback on a typed error; its earlier callers pass `{ kind: "app" }`. `settings.queries.ts` holds the keys; `SettingChanged` events invalidate them (the 3.1 rule). **Check:** `just test-web` (optimistic update and rollback test with `MockTransport`).
- [ ] **28.2.7 Move every consumer to typed settings.** Replace string-key reads from the pre-phase list: theme provider (2.3.3), tabs (3.5), threading (4.5), remote content (5.5), polling interval (10.2), autosave (14.3), junk (17.5), safety toggles (27). **Check:** `rg -n "settings\.(get|set)\(\"" crates apps/desktop/src` finds only `crates/mrv-core/src/settings/` and `features/settings/use-settings.ts`; `just test`.
- [ ] **28.2.8 Commit.** `feat(settings): typed storage, migrations and change events`.

### 28.3 Settings UI pages

**Outcome:** Every setting in the schema has a row on a page that matches the
Notion Mail settings references.

- [ ] **28.3.1 Build the page frame and row kit.** In `apps/desktop/src/features/settings/` (Phase 3.7 shell): `settings-nav/settings-nav.tsx` renders 3.7.1's `settings-pages.ts` list (General, Appearance, Reading, Composing, Notifications, Privacy, renamed "Privacy & Security", Accounts, Shortcuts, About), `settings-page/settings-section.tsx`, and `rows/` with `switch-row.tsx`, `select-row.tsx`, `number-row.tsx`, `text-row.tsx`, each taking `{ scope, path, label, description }` and using `useSetting`. A row shows "Reset" when the value differs from the default. **Design refs:** `settings-modal`, `settings-row`. **Check:** `just test-web` (row writes its path; reset appears only when changed).
- [ ] **28.3.2 General and Reading pages.** `pages/general/` (start with last tabs, open behavior, tabs options, offline group) and `pages/reading/` (mark as read and delay, close on delete, dark message bodies), following `general.inc.xhtml`. **Design refs:** `settings-modal`, `settings-row`. **Check:** port of `browser_general.js` checks as `general-page.test.tsx`.
- [ ] **28.3.3 Appearance page.** `pages/appearance/`: theme, density, font size (with a live sample), list view (cards/table) and card rows, default sort and threading for new folders (`appearance.mjs`). **Design refs:** `settings-modal`, `settings-row`. **Check:** `appearance-page.test.tsx`.
- [ ] **28.3.4 Composing page.** `pages/composing/`: format, paragraph mode, autosave and interval, attachment reminder, big-attachment threshold, public recipients threshold, spellcheck before send, forward mode, undo send seconds (`compose.inc.xhtml`). **Design refs:** `settings-modal`, `settings-row`. **Check:** port of `browser_compose.js` as `composing-page.test.tsx`.
- [ ] **28.3.5 Notifications page.** Move Phase 10.4.7's `features/settings/notifications/` (with 10.5.5's `tray-rows/`) to `pages/notifications/` and rebind it: alert on/off, preview, subject, sender, preview length, sound, tray icon, badge count mode (`notificationsPane.inc.xhtml`). **Design refs:** `settings-modal`, `settings-row`. **Check:** `notifications-page.test.tsx`.
- [ ] **28.3.6 Privacy & Security page.** `pages/privacy/`: remote content and the Phase 5.5 exceptions list, phishing detection, tracker blocking, index decrypted messages (with a warning that plaintext goes into the search index), return receipts (MDN policy per case, `receipts.js`), delivery status (DSN), the app section of 17.5.3's `features/settings/junk/`, e2ee auto enable/disable, links to the Key manager and to "Passwords are kept in your system keychain". **Design refs:** `settings-modal`, `settings-row`. **Check:** port of `browser_privacy.js` as `privacy-page.test.tsx`.
- [ ] **28.3.7 Account pages.** `features/account-settings/` (Phase 6.7.3) is rebound to `AccountSettings`: `server-page/` (check interval, login at startup, IDLE, delete model, empty trash on exit; `am-server.js`), `offline-page/` (Phase 9.8.4: keep messages offline, max age; `am-offline.js`, `am-offline-retention.js`), the account sections of `features/settings/junk/` (17.5.3, `am-junk.js`), and a new `receipts-page/` (override toggle; `am-mdn.js`). **Design refs:** `settings-modal`, `settings-row`. **Check:** `just test-web`.
- [ ] **28.3.8 Identity pages.** `features/account-settings/identity-page/` (6.7.3): compose (`am-addressing.js`: HTML, quote, reply position, signature position with the Phase 14.6 signature editor), copies (`copies-page/`, `am-copies.js`), archive (`identity-archive/` from 18.4.5, `am-archiveoptions.js`), and `e2e-page/` from 25.6.2/26.4.3. **Design refs:** `settings-modal`, `settings-row`, `signature-editor`. **Check:** `just test-web`.
- [ ] **28.3.9 Commit.** `feat(settings): complete settings pages`.

### 28.4 Density and font size

**Outcome:** Density and font size come from settings, apply live, and reach
the message body.

- [ ] **28.4.1 Bind the theme provider.** `shared/design-system/theme/theme-provider.tsx` reads `appearance.theme`, `appearance.density` and `appearance.font_size_px` through a prop passed from `app/providers.tsx` (shared code never imports a feature). Density maps `compact|normal|relaxed` to `data-density` (`UIDensity.MODE_*`). `font-size.logic.ts` next to it: `fontScaleFor(px, systemPx)` with 0 meaning "system size" and clamping to 9–30. **Check:** unit tests for the logic; component test that the attributes change.
- [ ] **28.4.2 Font size commands.** Register `appearance.font_bigger` (`Ctrl+=`), `appearance.font_smaller` (`Ctrl+-`) and `appearance.font_reset` (`Ctrl+0`) in the Phase 3.6 keymap and command palette, stepping 1 px within bounds (`UIFontSize.increaseSize`, `reduceSize`, `resetSize`). **Check:** `just test-web`; manual check 2.
- [ ] **28.4.3 Apply to lists and the reader.** The Phase 4.8 virtual list reads its row height from the density token on `SettingChanged` and re-measures. The Phase 5.3.5 frame URL gets `?fs=<px>` next to 5.3.2's `?theme=`, and `ReaderStyle` uses it so the served body stylesheet sets the base size (`UIFontSize.updateMessageBrowser`). **Design refs:** `inbox-list`. **Check:** Playwright `apps/desktop/e2e/settings/density.spec.ts` measures a row before and after Compact.
- [ ] **28.4.4 Commit.** `feat(settings): density and font size from settings`.

### 28.5 Customizable shortcuts

**Outcome:** Users can rebind or turn off any shortcut, with conflicts caught
before saving.

- [ ] **28.5.1 Write decision 0068** (`plan/decisions/0068-shortcut-customization.md`): built-in keymap (Phase 3.6) plus `shortcuts.overrides` (`{ id: Binding | null }`, null turns it off like `ShortcutsManager` `key: null`); conflicts in the same or the global context are refused at save time; single-key shortcuts fire only outside editable elements. **Check:** file exists; user accepted.
- [ ] **28.5.2 Binding type.** `crates/mrv-types/src/settings/app/shortcuts.rs`: `KeyBinding { key: String, primary: bool, alt: bool, shift: bool }` (`primary` is Ctrl on Linux, Cmd later on macOS) with a parser for `"Primary+Shift+K"`; validation rejects empty keys and reserved combos (`Primary+Q`, `Primary+W`). **Check:** parser tests.
- [ ] **28.5.3 Resolve and check the keymap.** `apps/desktop/src/shared/keyboard/resolve-keymap.logic.ts`: `resolveKeymap(defaults, overrides)`, `findConflicts(keymap, candidate)` (same key and modifiers in an overlapping context, the save-time version of `ShortcutsManager.matches`), `formatBinding(binding)` for key caps and `aria-keyshortcuts` (`getShortcutStrings`). The global key handler uses the resolved map. **Check:** unit tests, including a conflict between a global and a list-context shortcut.
- [ ] **28.5.4 Shortcuts page.** `features/settings/pages/shortcuts/`: grouped by context, filter box, rows with action name and key caps, "Change" enters capture mode (next combo is recorded; Escape cancels; Backspace turns the shortcut off), conflict message with Replace (moves the binding and turns off the other) or Cancel, per-row reset and "Reset all". **Design refs:** `settings-row`, `keyboard-shortcuts-sheet`, `dialog`. **Check:** `shortcuts-page.test.tsx` (port of `browser_shortcutsContainer.js` plus capture and conflict cases); manual check 4.
- [ ] **28.5.5 Show effective bindings everywhere.** The shortcut sheet, command palette and tooltips read the resolved keymap. **Design refs:** `keyboard-shortcuts-sheet`. **Check:** `just test-web` (a rebound action shows its new keys in the palette).
- [ ] **28.5.6 Commit.** `feat(settings): customizable keyboard shortcuts`.

### 28.6 Settings search

**Outcome:** Typing in the settings search box finds any setting and jumps to
it.

- [ ] **28.6.1 Settings registry.** `features/settings/settings-registry.ts`: one entry per row `{ id, page, scope, path, label, description, keywords }`, built from the same constants the pages use, so a row can't exist without an entry. `settings-registry.test.ts` checks every registry path is in `setting-paths.json` (28.1.7) and every non-internal path has an entry. **Check:** `just test-web`.
- [ ] **28.6.2 Search and jump.** `features/settings/settings-search/settings-search.logic.ts`: `searchSettings(query, registry)` ranks label word start > label substring > description > keywords, case- and accent-insensitive. `settings-search.tsx` sits at the top of the nav; choosing a result opens the page, scrolls to the row and highlights it for 2 s (the idea of `findInPage.js highlightMatches`). **Design refs:** `settings-modal`, `settings-row`. **Check:** logic tests; manual check 3.
- [ ] **28.6.3 Commit.** `feat(settings): add settings search`.

## Learning site pages

Site: `learn/phase-28/`. Walkthrough topics:

1. `04-walkthrough/01-typed-settings.md`: `AppSettings` and one group, with defaults commented from TB prefs.
2. `04-walkthrough/02-the-tb-pref-map.md`: `TB_PREF_MAP` and the defaults test.
3. `04-walkthrough/03-storing-only-changes.md`: `flatten`, `load`, `set`, why defaults stay in code.
4. `04-walkthrough/04-settings-migrations.md`: `SETTINGS_SCHEMA_VERSION`, `MigrationOp`, migration 1.
5. `04-walkthrough/05-use-setting-hook.md`: `useSetting`, optimistic writes and events.
6. `04-walkthrough/06-building-a-settings-page.md`: the row kit and the Composing page.
7. `04-walkthrough/07-density-and-font-size.md`: `fontScaleFor`, the frame `fs` parameter, `UIFontSize` compared.
8. `04-walkthrough/08-customizable-shortcuts.md`: `resolveKeymap`, `findConflicts`, capture mode.
9. `04-walkthrough/09-settings-search.md`: the registry and ranking.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Defaults match TB | `crates/mrv-types/src/settings/tb_pref_map.rs` | Every mapped default |
| Validation | `crates/mrv-types/src/settings/validate.rs` | Bounds |
| Flatten round trip | `crates/mrv-core/src/settings/flatten.rs` | Property test |
| Load and repair | `crates/mrv-core/src/settings/load.rs` | Bad rows fall back to defaults |
| Write, reset, events | `crates/mrv-core/src/settings/write.rs` | Only changes stored |
| Migrations | `crates/mrv-core/tests/settings_migrate.rs` | Version 0 → 1, idempotent |
| Hooks | `apps/desktop/src/features/settings/use-settings.test.ts` | Optimistic update, rollback |
| Pages | `apps/desktop/src/features/settings/pages/*/*.test.tsx` | Ported TB pane tests |
| Keymap | `apps/desktop/src/shared/keyboard/resolve-keymap.logic.test.ts` | Overrides, conflicts |
| Registry | `apps/desktop/src/features/settings/settings-registry.test.ts` | Registry ↔ schema |
| Density E2E | `apps/desktop/e2e/settings/density.spec.ts` | Row height changes |

Command: `just test` (plus `just e2e`)

**Manual checks**

1. `Ctrl+,` → the modal opens on General with all eight pages in the nav.
2. Appearance → Compact → the list rows shrink; `Ctrl+=` ×3 → text grows in the app and the open message; `Ctrl+0` → back to normal.
3. Search "autosave" → one result; Enter → Composing opens with the row highlighted.
4. Shortcuts → Archive → Change → press `r` → "Used by Reply" → Replace → `r` archives and Reply shows "Not set".
5. Account → Server → check every 5 minutes → restart → still 5; `mrv settings list --scope account:<id>` shows only that key.
6. Set a value, then click Reset → the row returns to the default and the DB row is gone (`mrv settings list`).

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Every path in `setting-paths.json` has a row on a page or is marked internal in the registry.
- [ ] The settings modal opens in ≤ 100 ms and a changed setting is reflected in the UI within one frame (≤ 16 ms, optimistic), measured in the Playwright test.
- [ ] No string-key settings access remains outside the settings modules (28.2.7 check).
- [ ] Decisions 0067 and 0068 are Accepted.
- [ ] The learning site `learn/phase-28/` builds with `just learn-phase 28`, all 9 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists Phase 28.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (sub-phase 28.6 was added beyond the roadmap; add it to `ROADMAP.md`).
- [ ] Update `design/references/catalog.md` (accepted differences, missing references).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-28/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 28`.
- [ ] Demo the visible result to the user. List what was built, anything skipped (browser-only TB prefs, LDAP autocomplete settings) and why, and any open questions.
