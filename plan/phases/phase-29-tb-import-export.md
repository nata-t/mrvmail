# Phase 29: Thunderbird profile import and export

> Part I: Settings and migration · Previous: [Phase 28](phase-28-settings.md) · Next: [Phase 30](phase-30-performance.md)

## Goal and visible result

**Goal:** Move a user from Thunderbird to mrvmail in one sitting. Read a
Thunderbird profile (a folder or Thunderbird's export zip): `prefs.js` into
accounts, identities, servers, tags and settings; filters; address books;
Local Folders mail with read, flag and tag state from `.msf` Mork files; and
OpenPGP public keys. Passwords are not imported; the user signs in again.
Also export all mrvmail data to a zip and restore it.

**Visible result:**

1. Open the command palette → "Import from Thunderbird". The wizard lists the
   profiles it found in `~/.thunderbird/profiles.ini` (and the Flatpak and Snap
   locations), plus "Choose a folder…" and "Choose a zip…".
2. Pick the fixture profile `crates/mrv-testkit/fixtures/tb-profile/`. Tick
   all items. The summary lists 2 accounts, 3 identities, 1 SMTP server, 4
   filters, 6 tags, 2 address books, 3 local folders and 2 OpenPGP public keys.
3. Click Import. A progress bar runs; the done screen shows counts and a
   "Sign in again" list for each account, with a short reason why passwords
   don't come along.
4. In the sidebar, Local Folders → `migration` shows the messages with the
   same read state and `$label5` tag ("Later") they had in Thunderbird.
5. Settings → Privacy & Security → **Export all data** → choose a file. A zip
   with `manifest.json`, the database and the blobs is written. Starting the app
   with an empty `MRV_DATA_DIR` and choosing "Restore from backup" brings
   everything back.

## Pre-phase checklist

- [ ] Phase 28 is marked done in `plan/README.md` (the import uses `TB_PREF_MAP` from 28.1.5).
- [ ] Decision 0069 (Thunderbird import scope) is written as Proposed in 29.1.1 and accepted by the user.
- [ ] The Phase 4.4 mbox and maildir importers, the Phase 16.7 `msgFilterRules.dat` importer (`import_filter_file`, 16.7.3a), Phase 18.3 tags, Phase 22 contacts (vCard import and CardDAV), and Phase 25 key import exist.
- [ ] **User action (optional):** a real Thunderbird profile to try by hand. Never commit it; real profiles hold private mail.
- [ ] Read every file in "Thunderbird reference files" below.
- [ ] Open every design surface listed in "Notion Mail design reference" in `design/references/catalog.md`.
- [ ] **Design-first:** run `python3 .claude/skills/mrvmail/scripts/design.py refs 29` and open every Figma frame (Figma tools; `design.py figma <label>` gives fileKey/nodeId) and screenshot it lists. Build from those references, never from memory (rules §6).

## Thunderbird reference files

| Path | What to study | Copy / Simplify / Skip |
|---|---|---|
| `TB/mailnews/import/modules/ThunderbirdProfileImporter.sys.mjs` | Branch constants (`MAIL_ACCOUNT`, `MAIL_IDENTITY`, `MAIL_SERVER`, `SMTP_SERVER`, `ADDRESS_BOOK`), `IGNORE_PREFS`, `_loadPreferences`, `_importServersAndAccounts` order (SMTP, identities, servers, accounts), `_importIncomingServers` (skip `deferred_to_account`, one Local Folders only), `_getSourceFileFromPaths` (`[ProfD]` relative paths, reject `..`), `_importMailMessages`, `_mergeLocalFolders`, `_importOtherPrefs` (tag merge rules for `$label1`–`$label5`), `_importAddressBooks`, `_importCalendars` | **Copy** the order and rules; **Change** the target: our tables, not prefs |
| `TB/mailnews/import/modules/BaseProfileImporter.sys.mjs` | `SUPPORTED_ITEMS`, `ImportItems`, `extractZipFile`, `_updateProgress` | **Copy** the item model and progress |
| `TB/mailnews/base/src/MorkParser.sys.mjs` | `parseContent` (escapes, continuation lines, `@$${…{@` groups), `parseTable`, `parseValueTable`, `parseKeyTable`, `fixEncoding`, `readableMsgHdrData` (hex dates, flags, `keywords`, `storeToken`) | **Copy** as a Rust reader. It is MIT-licensed (papnkukn); a close port keeps that license header |
| `TB/mailnews/db/panorama/src/DatabaseCore.cpp` | The summary-file migration task: which `.msf` fields become `messages` columns (messageId, date, sender, recipients, cc, bcc, subject, flags, tags, storeToken) | **Copy** the field list |
| `TB/mailnews/local/src/nsMsgBrkMBoxStore.cpp` | `storeToken` = byte offset of the message in the mbox | **Copy**: match `.msf` rows to mbox messages by offset |
| `TB/mailnews/local/src/nsParseMailbox.cpp` | `X-Mozilla-Status`, `X-Mozilla-Status2`, `X-Mozilla-Keys` headers in mbox | **Copy** as the fallback when there is no `.msf` |
| `TB/mailnews/base/public/MailNewsTypes2.idl` | `nsMsgSocketType` (0 plain, 2 STARTTLS, 3 SSL), `nsMsgAuthMethod` (3 cleartext, 4 encrypted, 10 OAuth2, …) | **Copy** the mapping |
| `TB/mailnews/base/src/nsMsgIncomingServer.cpp`, `nsMsgIdentity.cpp` | Attribute names: `hostname` (may hold `host:port`), `userName`, `socketType`, `authMethod`; identity `useremail`, `fullName`, `reply_to`, `organization`, `htmlSigText`, `htmlSigFormat`, `smtpServer` | **Copy** |
| `TB/mailnews/addrbook/modules/SQLiteDirectory.sys.mjs`, `AddrBookCard.sys.mjs` | `abook.sqlite` schema (`properties`, `lists`, `list_cards`), the `_vCard` property | **Copy** the read side |
| `TB/mailnews/import/modules/AddrBookFileImporter.sys.mjs` | `.mab` (Mork) and sqlite address book import | **Simplify**: sqlite and `.mab` through our Mork reader |
| `TB/mail/extensions/openpgp/content/modules/RNPLib.sys.mjs`, `masterpass.sys.mjs`, `sqliteDb.sys.mjs` | `pubring.gpg`, `secring.gpg`, `encrypted-openpgp-passphrase.txt` (NSS-encrypted), `openpgp.sqlite` acceptance | **Copy** public keys and acceptance; **Skip** secret keys (they need NSS to unlock) |
| `TB/mailnews/import/content/aboutImport.js` | `ProfileImporterController`: `_onSelectSource`, `_showProfiles`, `_showItems`, `_showSummary`, `startImport`, `finish`; `ExportController` | **Copy** the step flow |
| `TB/mailnews/export/modules/ProfileExporter.sys.mjs` | `startExport`, `#collectFilesToZip`, `IGNORE_PATHS`, store-only compression, progress every 10 files | **Copy** the idea for our own data dir |

**Thunderbird tests to port:**

- `TB/mailnews/import/test/unit/test_ThunderbirdProfileImporter.js` → `crates/mrv-import/tests/test_thunderbird_profile_importer.rs` (validate directory, zip at root, zip one level down, accounts into an empty profile, server without directory, merge Local Folders, mail only, address books, tags)
- `TB/mailnews/base/test/unit/test_MorkParser.js` → `crates/mrv-import/src/thunderbird/mork/` tests, using `TB/mailnews/test/data/love.msf`, `withjson.msf`, `bugmail-1.msf`
- `TB/mailnews/db/panorama/test/xpcshell/test_summaryFileMigration.js` → `crates/mrv-import/tests/test_msf_flags.rs`, using `TB/mailnews/db/panorama/test/xpcshell/data/migration` and `migration.msf`
- `TB/mailnews/import/test/unit/test_extractZip.js` → zip extraction tests

## Notion Mail design reference

| Surface | Used in steps | Notes |
|---|---|---|
| `import-wizard`, `account-connect` | 29.6.2–29.6.4 | The multi-step flow: source, profile, items, summary, progress, done. Story and comparison from Switch from Evernote (U13); step layout like `account-connect` |
| `settings-row` | 29.6.3, 29.7.3 | Item checkboxes with counts; export options |
| `loading-state` | 29.6.4 | Progress |
| `dialog` | 29.7.3 | Export passphrase prompt, restore confirmation |
| `empty-state` | 29.6.2 | No profiles found |

The import wizard builds on the "Switch from Evernote" page (usage row U13).
If its steps need states that page doesn't show, add a `missing-reference`
entry for `import-wizard` in the catalogue.

**Library entries** (from `design/references/usage-map.md`; `design.py refs 29` lists the exact Figma entries):
every icon comes from **U1** icons (Notion Icons); this phase also builds from **U2** illustrations (Notion Club, Office Club); **U3** delivery and payment illustrations (Ecommerce Club); **U7** welcome and sign-in (Sign Up, Homepage, Personal Use); **U9** option cards and security settings (Pricing, Enterprise); **U10** forms (Contact Sales); **U12** integrations (Connection, Make Integration); **U13** migration flow (Switch from Evernote); **U17** wallpapers (Notion Wallpapers).
Each UI file records the entries it used in its `// design-ref:` line.

## Data model changes

`crates/mrv-store/migrations/2901_import_runs.sql`:

```sql
CREATE TABLE import_runs (id INTEGER PRIMARY KEY,
  source_kind TEXT NOT NULL,                    -- 'thunderbird_dir' | 'thunderbird_zip' | 'mrvmail_backup'
  source_path TEXT NOT NULL, items TEXT NOT NULL, -- JSON ImportItems
  state TEXT NOT NULL DEFAULT 'running',        -- running | done | failed
  started_at INTEGER NOT NULL, finished_at INTEGER,
  report TEXT);                                 -- JSON ImportReport (counts, warnings, needs_sign_in)
CREATE TABLE import_mappings (run_id INTEGER NOT NULL REFERENCES import_runs(id) ON DELETE CASCADE,
  source_key TEXT NOT NULL,                     -- 'server3', 'id2', 'smtp1', 'folder:Mail/Local Folders/Archives.sbd/2024'
  target_kind TEXT NOT NULL,                    -- 'account' | 'identity' | 'server' | 'folder' | 'tag' | 'address_book' | 'filter'
  target_id INTEGER NOT NULL, PRIMARY KEY(run_id, source_key));
```

Both tables are new to [06-data-model.md](../foundations/06-data-model.md);
report them. The import itself runs as `jobs` rows (kind `import.thunderbird`).

## Sub-phases and steps

### 29.1 Reading `prefs.js`

**Outcome:** A profile folder or zip is found, validated, and its prefs are
parsed into typed branches.

- [ ] **29.1.1 Write decision 0069** (`plan/decisions/0069-thunderbird-import.md`):
  - **Passwords are not imported.** Thunderbird keeps them in `logins.json`, encrypted with a key in `key4.db` (NSS), often behind a Primary Password. Reading them means linking NSS or re-implementing its key handling, asking for the Primary Password, and holding every saved password (including unrelated web and chat ones) in memory. OAuth refresh tokens are bound to Thunderbird's client ID, which mrvmail must not use (Phase 7), so they would fail anyway. Accounts are created signed out, and the user signs in once each.
  - OpenPGP and S/MIME secret keys are not imported for the same reason (NSS-protected); the done screen explains how to back them up from Thunderbird and import the file (Phase 25.1.7, 26.1.4).
  - IMAP offline stores (`ImapMail/`) are not copied; sync downloads mail again and the server keeps the flags. POP3 and Local Folders mail is imported with its `.msf` state.
  - The Mork reader is our own Rust port of `MorkParser.sys.mjs`.
  - Import is additive: an account whose (protocol, host, port, user) already exists is skipped (`CreateInBackend.checkIncomingServerAlreadyExists`).

  **Check:** file exists; user accepted.
- [ ] **29.1.2 Find profiles.** `crates/mrv-import/src/thunderbird/profile/locate.rs`: `fn find_profiles(home: &Path) -> Vec<TbProfile { name, path, is_default }>` reading `profiles.ini` (`[ProfileN] Name, IsRelative, Path, Default`, and `[InstallXXXX] Default=`) under `~/.thunderbird/`, `~/.var/app/org.mozilla.Thunderbird/.thunderbird/` and `~/snap/thunderbird/common/.thunderbird/`. **Check:** tests with an `profiles.ini` fixture covering relative and absolute paths.
- [ ] **29.1.3 Validate the source.** `profile/validate.rs`: a directory is a profile if it has any of `prefs.js`, `ImapMail`, `Mail`, `News` (`validateDirectorySource`). `profile/zip_source.rs`: a zip is valid with those entries at the root or inside one lone top folder (`validateSource`, `validateZipSource`); extract to a temp dir under the data dir with a size cap and zip-slip protection (reject `..` and absolute entry names). **Check:** ports of `test_validateSourceDirectory`, `test_validateSourceZipAtRoot`, `test_validateSourceZipAtLevel1`, plus a zip-slip test.
- [ ] **29.1.4 Parse `prefs.js`.** `crates/mrv-import/src/thunderbird/prefs/lexer.rs` and `parser.rs`: `fn parse_prefs(text: &str) -> Result<Vec<Pref { name, value: PrefValue }>, PrefsError>` for `user_pref(…)`, `pref(…)` and `sticky_pref(…)` with string escapes (`\"`, `\\`, `\n`, `\xNN`, `\uNNNN`), negative ints, booleans, and `//`, `/* */` and `#` comments. Bad lines are collected as warnings, not fatal. `user.js` values override `prefs.js`. **Check:** unit tests with every escape form; a fuzz target `crates/mrv-import/fuzz/fuzz_targets/prefs_js.rs` (Phase 27.3 rule).
- [ ] **29.1.5 Group prefs into branches.** `prefs/branches.rs`: `PrefBranches { account_manager, accounts, identities, servers, smtp, smtp_servers, address_books, calendars, other }` keyed by the TB prefix constants, each a `BTreeMap<key, BTreeMap<attr, PrefValue>>` (`server3` → `hostname` → …). `other` drops `IGNORE_PREFS` prefixes. **Check:** test on the fixture `prefs.js` (29.1.6).
- [ ] **29.1.6 Create the fixture profile.** `crates/mrv-testkit/fixtures/tb-profile/` (synthetic, no real data): `prefs.js` with an IMAP account (OAuth2, `imap.example.test`), a POP3 account (`pop.example.test`, mbox store), Local Folders, 3 identities, 1 SMTP server, 6 tags (5 defaults with one recolored, plus `work`), CardDAV and local address books; `Mail/pop.example.test/Inbox` (3 messages) with `Inbox.msf` and `msgFilterRules.dat`; `Mail/Local Folders/` with `migration` and `migration.msf` copied from Panorama's test data (MPL-2.0 note in `README.md`), plus `Archives.sbd/2024`. Binary files are generated by `crates/mrv-testkit/src/tb_profile/` builders at test time: `abook.sqlite` and `history.sqlite` with TB's schema and `_vCard` rows, `pubring.gpg` from the Phase 25 key fixtures, `openpgp.sqlite` with acceptance rows. **Check:** `cargo nextest run -p mrv-testkit tb_profile` builds a temp copy.
- [ ] **29.1.7 Commit.** `feat(import): read thunderbird profiles and prefs.js`.

### 29.2 Accounts and identities

**Outcome:** Thunderbird accounts become mrvmail accounts, identities and
servers, signed out, with their settings.

- [ ] **29.2.1 Map servers.** `crates/mrv-import/src/thunderbird/accounts/servers.rs`: `fn map_incoming(key, attrs) -> Result<IncomingPlan, MapWarning>` for types `imap`, `pop3` and `none` (Local Folders); `nntp` and `rss` become "not supported yet (Phase 33)" warnings; `ews` maps to Phase 21 with `ews_url`. Split a legacy `hostname` holding `host:port`. `socketType` 0/2/3 → `none`/`starttls`/`tls`; `authMethod` 3/4/10/… → `password`/`cram-md5`/`oauth2`/… with GSSAPI and NTLM reported as unsupported. Skip `deferred_to_account` (TB does the same). **Check:** table tests over every `nsMsgSocketType` and `nsMsgAuthMethod` value.
- [ ] **29.2.2 Map SMTP servers and identities.** `accounts/smtp.rs` (`mail.smtpserver.*`: `hostname`, `port`, `try_ssl`, `authMethod`, `username`; `mail.smtp.defaultserver`). `accounts/identities.rs`: `useremail`, `fullName`, `reply_to`, `organization`, `htmlSigText` + `htmlSigFormat` (plain text signatures are HTML-escaped), `smtpServer` → outgoing server, `sig_file` is read only when it is inside the profile (`_getSourceFileFromPaths` rules). **Check:** unit tests on the fixture.
- [ ] **29.2.3 Create accounts in order.** `accounts/apply.rs`: SMTP servers, then identities, then incoming servers, then accounts in `mail.accountmanager.accounts` order (`_importServersAndAccounts`), each in one store transaction through the Phase 6.1 `AccountService`, with `credential_ref` empty so the account starts in `AccountNeedsAuth`. Skip duplicates (decision 0069). Record every created ID in `import_mappings` (migration 2901). The default account follows `mail.accountmanager.defaultaccount` only if the user has none. **Check:** port `test_importAccountsIntoEmptyProfile` and `test_serverWithoutDirectory`; a second run creates nothing new.
- [ ] **29.2.4 Import settings through the pref map.** `accounts/settings_import.rs`: for each `TB_PREF_MAP` entry (Phase 28.1.5) with a matching pref, convert and write it in the right scope (app from `other`, account from `mail.server.serverN.*`, identity from `mail.identity.idN.*`) only when our value is still the default (`_importOtherPrefs` "don't overwrite user values" rule). Unmapped prefs are counted, not copied. **Check:** test that `mail.server.server2.check_time = 3` becomes `biff.check_interval_min = 3` for that account, and a value the user already changed survives.
- [ ] **29.2.5 Commit.** `feat(import): import thunderbird accounts, identities and settings`.

### 29.3 Filters and tags

**Outcome:** Tags arrive with colors, and filters arrive linked to the new
accounts and folders.

- [ ] **29.3.1 Import tags.** `crates/mrv-import/src/thunderbird/tags.rs`: read `mailnews.tags.<key>.tag` and `.color` from `other`; write to the Phase 18.3 `tags` table. An existing tag with the same key is replaced only if it still has its default label and color; `$label1`–`$label5` follow `_importOtherPrefs`. **Check:** port `test_importTags`.
- [ ] **29.3.2 Import filters.** `crates/mrv-import/src/thunderbird/filters.rs`: for each imported incoming server, read `msgFilterRules.dat` from its `directory`/`directory-rel` and call `mrv_filters::import::import_filter_file` (16.7.3a) with a `FolderUriResolver` that maps TB folder URIs (`imap://user@host/INBOX/Sub`, `mailbox://nobody@Local%20Folders/Trash`) through `import_mappings`. A filter whose IMAP target folder doesn't exist yet is imported disabled; the one-shot job `import.resolve_filter_targets` re-links and re-enables it after the account's first folder sync. **Check:** `crates/mrv-import/tests/test_filters_import.rs` (4 filters, 1 waiting for sync, enabled after a fake folder sync).
- [ ] **29.3.3 Commit.** `feat(import): import thunderbird tags and filters`.

### 29.4 Address books

**Outcome:** Local address books, collected addresses and CardDAV books arrive.

- [ ] **29.4.1 Read `abook.sqlite`-style books.** `crates/mrv-import/src/thunderbird/addrbook/sqlite_book.rs`: open read-only, read `properties` grouped by `card`, use `_vCard` when present (TB 102+), else build a vCard from the legacy properties (`FirstName`, `LastName`, `DisplayName`, `PrimaryEmail`, `SecondEmail`, phones); read `lists` and `list_cards`. Hand the vCards to the Phase 22.2 importer. `history.sqlite` goes to collected addresses (Phase 22.3). **Check:** port `test_importAddressBooks`.
- [ ] **29.4.2 Read legacy `.mab` books.** `addrbook/mab_book.rs` uses the Mork reader (29.5.1) for `dirType` 2 books, as `_migrateMabToSqlite` does. **Check:** test with `TB/mail/components/addrbook/test/browser/data/import.mab` copied to fixtures.
- [ ] **29.4.3 Re-create CardDAV books and CalDAV calendars.** Address books with `dirType` 102 and a `carddav.url` become Phase 22.5 CardDAV books; `calendar.registry.*` entries of type `caldav` become Phase 24.2 calendars. Both start signed out. LDAP books and local calendar storage are listed as skipped (TB itself skips local calendars, `_importCalendars`). **Check:** unit test on the fixture's CardDAV book.
- [ ] **29.4.4 Commit.** `feat(import): import thunderbird address books`.

### 29.5 Local folders and `.msf` flags

**Outcome:** POP3 and Local Folders mail is imported with its folder tree and
the read, star, reply and tag state Thunderbird had.

- [ ] **29.5.1 Port the Mork reader.** `crates/mrv-import/src/thunderbird/mork/`: `lexer.rs` (normalize line ends, `\\` and `\)` escapes, line continuations, `$XX` hex escapes, `//` comments), `dict.rs` (`<…>` key and value dictionaries, `(a=c)` scope switches), `table.rs` (`{…}` tables, `[…]` rows, `^XX` references, `@$${…{@` groups), `decode.rs` (`fixEncoding`: UTF-8, else Latin-1). `fn read_mork(bytes) -> Result<MorkDb { tables }, MorkError>` with warnings like `MorkParser.warnings`. Add the MIT header from `MorkParser.sys.mjs` to files ported closely. Add fuzz target `crates/mrv-import/fuzz/fuzz_targets/mork.rs`. **Check:** port all `test_MorkParser.js` cases.
- [ ] **29.5.2 Turn `.msf` rows into message state.** `mork/msf_rows.rs`: `fn msf_messages(db: &MorkDb) -> Vec<MsfMessage { key, message_id, store_token: Option<u64>, flags: MessageFlags, keywords: Vec<String>, date }>` from table `ns:msg:db:row:scope:msgs:all`, decoding hex fields as `readableMsgHdrData` does. Flags copy straight into our bitset (same bits as `nsMsgMessageFlags.idl`, [06-data-model.md](../foundations/06-data-model.md)). **Check:** port `test_summaryFileMigration.js`: two rows, first Read with `$label5` and store token 0, second store token 1143.
- [ ] **29.5.3 Walk the folder tree.** Move 4.4.3's `tb_local_folders/walk.rs` to `crates/mrv-import/src/thunderbird/local_folders/walk.rs` and extend it: a file `Name` with an optional `Name.sbd/` directory is a folder and its children; skip `*.msf`, `*.dat`, `*.html`, `*.json`, `popstate.dat` and dotfiles. Maildir stores (`storeContractID` = `@mozilla.org/msgstore/maildirstore;1`) use folders with `cur/`. Map special names (Inbox, Sent, Drafts, Templates, Trash, Archives, Junk, Unsent Messages) to folder flags (`FolderUtils.sys.mjs` naming via Phase 8.5). **Check:** test on the fixture tree.
- [ ] **29.5.4 Import mail with state.** `local_folders/import_folder.rs`: run the Phase 4.4 mbox (or maildir) importer as a job, with a hook that receives each message's mbox byte offset. Match a `.msf` row by `store_token` = offset, else by Message-ID; apply its flags and keywords (keywords → tags, creating unknown ones). Skip messages whose row or `X-Mozilla-Status` has the Expunged bit (deleted but not compacted). Without a `.msf`, fall back to `X-Mozilla-Status`, `X-Mozilla-Status2` and `X-Mozilla-Keys` (`nsParseMailbox.cpp`). Source Local Folders merge as a subfolder "Local Folders (imported)" when we already have one (`_mergeLocalFolders`). **Check:** `crates/mrv-import/tests/test_msf_flags.rs` imports `migration` and checks flags and tags; port `test_mergeLocalFolders` and `test_importMailOnly`.
- [ ] **29.5.5 Commit.** `feat(import): import local folders with msf state`.

### 29.5a OpenPGP keys

**Outcome:** Public keys and their acceptance arrive; secret keys come later
from a Thunderbird backup file.

- [ ] **29.5a.1 Import public keys and acceptance.** `crates/mrv-import/src/thunderbird/openpgp.rs`: read `pubring.gpg` with the Phase 25.1.7 importer (public only), then copy decisions from `openpgp.sqlite` tables `acceptance_decision` and `acceptance_email` into `openpgp_acceptance`. If `secring.gpg` exists, add a report entry "N secret keys found: in Thunderbird, open OpenPGP Key Manager → Backup Secret Key(s), then import the file here". Identity `openpgp_key_id` prefs are kept in `import_mappings` and linked by `import.link_identity_keys` when a matching secret key is imported later. **Check:** test on the fixture: 2 public keys, acceptance copied, one secret-key note.
- [ ] **29.5a.2 Commit.** `feat(import): import thunderbird openpgp public keys`.

### 29.6 Import UI

**Outcome:** A guided wizard runs the whole import and ends with a clear report.

- [ ] **29.6.1 Orchestrate the run.** `crates/mrv-import/src/thunderbird/run.rs`: `fn plan_import(source, items) -> ImportPlan` (counts for the summary, no writes) and the job `import.thunderbird` that runs accounts, tags, filters, address books, OpenPGP keys and local folders in that order, writes `import_runs`, emits `JobProgress`, and stores the `ImportReport`. `CoreService` methods `import.find_profiles`, `import.plan`, `import.start`, `import.report(run_id)`; Tauri commands in `src-tauri/src/features/import/commands.rs` using path grants (Phase 27.2.4). CLI `mrv import-thunderbird <path> [--items …]`. **Check:** `cargo run -p mrv-cli -- import-thunderbird crates/mrv-testkit/fixtures/tb-profile --data-dir .devdata` prints the report.
- [ ] **29.6.2 Source and profile steps.** `apps/desktop/src/features/import-wizard/` (standard layout), opened from the command palette, the empty-account onboarding screen and Settings: `steps/source-step.tsx` (Thunderbird profile, Thunderbird export zip, mrvmail backup, mailbox files from Phase 4), `steps/profile-step.tsx` (found profiles, "Choose a folder…", "Choose a zip…"), `import-wizard.store.ts` for step history and back (`aboutImport.js` `updateSteps`, `backTo`). **Design refs:** `import-wizard`, `account-connect`, `empty-state`. **Check:** `just test-web`.
- [ ] **29.6.3 Items and summary steps.** `steps/items-step.tsx`: checkboxes for accounts and settings, address books, local mail, filters and tags, OpenPGP public keys, calendars, each with the count from `plan_import`; unsupported items disabled with a reason (`SUPPORTED_ITEMS`). `steps/summary-step.tsx` lists what will be created and what will be skipped. **Design refs:** `account-connect`, `settings-row`. **Check:** `just test-web`.
- [ ] **29.6.4 Progress and done steps.** `steps/progress-step.tsx` follows the job's progress events. `steps/done-step.tsx` shows the report: counts, warnings, "Sign in again" rows per account (each opens the Phase 6.6/7.5 sign-in for that account) with the reason from decision 0069 in two sentences, and the secret-keys note. **Design refs:** `import-wizard`, `account-connect`, `loading-state`. **Check:** Playwright `apps/desktop/e2e/import-wizard.spec.ts` walks all steps with `MockTransport`; manual checks 1–4.
- [ ] **29.6.5 Commit.** `feat(import-wizard): add thunderbird import wizard`.

### 29.7 Export

**Outcome:** All mrvmail data exports to one zip and restores into an empty
data folder.

- [ ] **29.7.1 Write the zip.** `crates/mrv-core/src/backup/export_zip.rs`: `fn export_all(target: &Path, opts: ExportOptions) -> Result<ExportReport, BackupError>` as job `backup.export`: a consistent DB copy through `VACUUM INTO` a temp file, then `manifest.json` (app version, schema version, settings schema version, created_at, counts), `mrvmail.sqlite`, and `blobs/**` stored without compression (already zstd), progress every 100 files (`ProfileExporter.startExport`). Excluded, like `IGNORE_PATHS`: `logs/`, `attachments-cache/`, `-wal`/`-shm`. Passwords and tokens are never included. **Check:** `crates/mrv-core/tests/backup_export.rs` (zip lists expected entries; no file under `logs/`).
- [ ] **29.7.2 Optional secret keys.** With `opts.include_secret_keys` and a backup passphrase, add `secrets/openpgp-secret-keys.asc` (Phase 25.1.7 `export_secret_backup`) and `secrets/smime-<sha256>.p12` (PKCS#12 under the same passphrase). **Check:** test that the files exist only with the option and decrypt with the passphrase.
- [ ] **29.7.3 Restore and UI.** `backup/restore.rs`: `fn restore(zip, data_dir)` only into an empty data dir; rejects a manifest whose schema version is newer than ours; extracts with zip-slip checks; runs migrations; marks every account `AccountNeedsAuth`; imports `secrets/` after asking for the passphrase. UI: Settings → Privacy & Security → "Export all data" (`features/settings/pages/privacy/export-data/`, with the secret-keys option and passphrase dialog) and the wizard's "mrvmail backup" source. CLI `mrv backup export|restore`. **Design refs:** `settings-row`, `dialog`. **Check:** `crates/mrv-core/tests/backup_roundtrip.rs` exports the fixture-imported data, restores into a new dir, and compares message, folder, tag and contact counts; manual check 5.
- [ ] **29.7.4 Commit.** `feat(backup): export and restore all data`.

## Learning site pages

Site: `learn/phase-29/`. Walkthrough topics:

1. `04-walkthrough/01-anatomy-of-a-thunderbird-profile.md`: `profiles.ini`, `prefs.js`, `Mail/`, `ImapMail/`, `.msf`, `abook.sqlite`, `pubring.gpg`, with the fixture tree.
2. `04-walkthrough/02-parsing-prefs-js.md`: `parse_prefs` and `PrefBranches`.
3. `04-walkthrough/03-mapping-accounts.md`: `map_incoming`, socket and auth mappings, the creation order.
4. `04-walkthrough/04-why-passwords-stay-behind.md`: decision 0069 in plain words.
5. `04-walkthrough/05-settings-through-the-pref-map.md`: reuse of `TB_PREF_MAP`.
6. `04-walkthrough/06-filters-and-folder-uris.md`: the folder resolver and the re-link job.
7. `04-walkthrough/07-reading-mork.md`: the Mork format and `read_mork`, next to `MorkParser.sys.mjs`.
8. `04-walkthrough/08-msf-flags-onto-mbox.md`: matching by store token and the X-Mozilla-Status fallback.
9. `04-walkthrough/09-the-import-wizard.md`: steps, plan vs run, the report.
10. `04-walkthrough/10-export-and-restore.md`: `VACUUM INTO`, the manifest, restore checks.

## How to test

**Automated**

| Test | Location | Covers |
|---|---|---|
| Profile discovery | `crates/mrv-import/src/thunderbird/profile/locate.rs` | `profiles.ini` variants |
| Source validation | `crates/mrv-import/tests/test_thunderbird_profile_importer.rs` | Ports of TB validate tests, zip-slip |
| prefs.js parser | `crates/mrv-import/src/thunderbird/prefs/parser.rs` | Escapes, comments, bad lines |
| Account import | `crates/mrv-import/tests/test_thunderbird_profile_importer.rs` | Ports of TB account tests; idempotent re-run |
| Settings import | `crates/mrv-import/src/thunderbird/accounts/settings_import.rs` | Pref map, user values kept |
| Tags and filters | `crates/mrv-import/tests/test_filters_import.rs` | Port of `test_importTags`, folder re-link |
| Address books | `crates/mrv-import/tests/test_thunderbird_profile_importer.rs` | Port of `test_importAddressBooks`, `.mab` |
| Mork | `crates/mrv-import/src/thunderbird/mork/*.rs` | Port of `test_MorkParser.js` |
| `.msf` flags | `crates/mrv-import/tests/test_msf_flags.rs` | Port of `test_summaryFileMigration.js` |
| OpenPGP | `crates/mrv-import/src/thunderbird/openpgp.rs` | Public keys, acceptance |
| Export and restore | `crates/mrv-core/tests/backup_*.rs` | Entries, secrets option, round trip |
| Wizard | `apps/desktop/e2e/import-wizard.spec.ts`, `features/import-wizard/**/*.test.tsx` | All steps |

Command: `just test` (plus `cargo nextest run -p mrv-import`)

**Manual checks**

1. Command palette → "Import from Thunderbird" → found profiles listed (or the empty state with "Choose a folder…").
2. Choose the fixture profile, all items → the summary shows the counts in the visible result.
3. Import → progress, then the done screen with two "Sign in again" rows and the secret-keys note.
4. Open Local Folders → `migration` → the first message is read and tagged "Later" (`$label5`); the second is unread and untagged.
5. Settings → Export all data → zip written; restart with an empty `MRV_DATA_DIR` → wizard → "mrvmail backup" → everything is back, and accounts ask to sign in.
6. Run the import again on the same profile → the report says everything already exists; nothing is duplicated.

## Done criteria

- [ ] The visible result works as described, checked by hand.
- [ ] Every step above is ticked.
- [ ] `just ci` passes (lint, sizes, tests, bindings fresh).
- [ ] Importing the fixture profile takes ≤ 5 s; importing a 100k-message Local Folders mbox with its `.msf` keeps the B7 rate (≥ 1,650 messages/s).
- [ ] A second import of the same profile creates no duplicates.
- [ ] No password, token or secret key is read from the profile (test asserts `logins.json`, `key4.db` and `secring.gpg` are never opened, using a file-access recorder in the importer's file layer).
- [ ] Decision 0069 is Accepted.
- [ ] The learning site `learn/phase-29/` builds with `just learn-phase 29`, all 10 walkthrough pages exist, and all includes resolve.
- [ ] The hub lists Phase 29.

## Post-phase checklist

- [ ] Remove dead code, debug logging and stray `TODO`s (each remaining TODO names a future step).
- [ ] Record any decisions in `plan/decisions/` and any plan changes in `plan/PLAN-CHANGES.md` (sub-phase 29.5a was added beyond the roadmap; add it to `ROADMAP.md`).
- [ ] Update `design/references/catalog.md` (accepted differences, the `import-wizard` missing reference).
- [ ] Design provenance audit: every UI `.tsx` added in this phase starts with a `// design-ref:` line naming real surfaces and library entries, `check_work.py` passes, and no screen was invented where the library had a reference.
- [ ] Take demo screenshots into `learn/phase-29/src/images/` and fill `00-overview.md`.
- [ ] Build the learning site (`just learn`), add the phase row to `learn/hub/src/phases.md`, and merge the glossary.
- [ ] Mark the phase done in `plan/README.md`.
- [ ] Commit: `docs(plan): complete phase 29`.
- [ ] Demo the visible result to the user. List what was built, anything skipped (passwords, secret keys, IMAP offline stores, NNTP/RSS accounts, LDAP books) and why, and any open questions.
