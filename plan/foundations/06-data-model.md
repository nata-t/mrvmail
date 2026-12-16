# Data model

One SQLite database, `mrvmail.sqlite`. It is modeled on Thunderbird's Panorama
schema (`TB/mailnews/db/panorama/src/DatabaseCore.cpp`, `CreateNewDatabase()`),
with additions for sync, the offline queue, search and AI.

## Conventions

- **Primary keys** are `INTEGER PRIMARY KEY` (rowid). The Rust newtypes in
  `mrv-types` wrap them: `AccountId(i64)`, `FolderId(i64)`, and so on.
- **Timestamps** are `INTEGER` Unix milliseconds in UTC.
- **Flags** are `INTEGER` bitsets. The bit values match Thunderbird's so that
  importing is a straight copy:
  - `TB/mailnews/base/public/nsMsgFolderFlags.idl` for folders,
  - `TB/mailnews/base/public/nsMsgMessageFlags.idl` for messages.

  Rust mirrors them as `bitflags` types in `mrv-types/src/flags/`.
- **Extra key-value data** goes in a `*_properties` table, the same pattern as
  Panorama's `folder_properties` and `message_properties`. It is never added as
  ad-hoc columns.
- **Migrations:**
  - Each lives in `crates/mrv-store/migrations/PPNN_<name>.sql`, where `PP` is
    the two-digit phase number and `NN` counts up within that phase. Examples:
    `0101_app_meta.sql` (Phase 1), `0401_mail_core.sql` (Phase 4). Sorting by
    name gives the order they run in, and phases never collide.
  - Each is applied by `rusqlite_migration` and tracked with `user_version`.
  - A migration is never edited after it is committed; add a new one instead.
- **Pragmas when a connection opens:**
  - `journal_mode=WAL`
  - `synchronous=NORMAL`
  - `foreign_keys=ON`
  - `cache_size=-200000`, the same value as Panorama
  - `temp_store=MEMORY`
  - `PRAGMA optimize` on shutdown, as Panorama does

## Tables by phase

Each phase creates only its own tables. This document is the target, and phase
files repeat the exact DDL they add.

### Phase 1: bootstrap

```sql
CREATE TABLE app_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
-- rows: created_at, core_version_at_create
```

### Phase 3: settings (UI state such as open tabs, theme and pane sizes)

```sql
CREATE TABLE settings (scope TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,  -- JSON
  PRIMARY KEY(scope, key));                            -- scope: 'app' | 'account:<id>' | 'identity:<id>'
```

From Phase 28, this table stores only values the user changed. Defaults live in
the typed settings schema, and `app_meta.settings_schema_version` tracks
settings migrations.

### Phase 4: local mail

```sql
CREATE TABLE accounts (
  id INTEGER PRIMARY KEY, kind TEXT NOT NULL,          -- 'local'|'imap'|'pop3'|'ews'|'graph'|'nntp'|'feeds'
  display_name TEXT NOT NULL, email TEXT, color TEXT, sort_order INTEGER NOT NULL DEFAULT 0,
  created_at INTEGER NOT NULL);
CREATE TABLE folders (
  id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  parent_id INTEGER REFERENCES folders(id) ON DELETE CASCADE,
  name TEXT NOT NULL, remote_path TEXT, delimiter TEXT,
  flags INTEGER NOT NULL DEFAULT 0,                    -- nsMsgFolderFlags bits
  sort_order INTEGER, total_count INTEGER NOT NULL DEFAULT 0, unread_count INTEGER NOT NULL DEFAULT 0,
  UNIQUE(account_id, parent_id, name));
CREATE TABLE folder_properties (folder_id INTEGER REFERENCES folders(id) ON DELETE CASCADE,
  name TEXT NOT NULL, value ANY, PRIMARY KEY(folder_id, name));
CREATE TABLE messages (
  id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  rfc_message_id TEXT, thread_id INTEGER REFERENCES threads(id),
  date INTEGER NOT NULL, received_at INTEGER NOT NULL,
  sender TEXT, sender_name TEXT, recipients TEXT, cc_list TEXT, bcc_list TEXT, reply_to TEXT,
  subject TEXT, subject_key TEXT,                      -- subject_key = subject with reply prefixes stripped (TB StripSubjectReplyPrefixes)
  snippet TEXT, size INTEGER NOT NULL DEFAULT 0,
  flags INTEGER NOT NULL DEFAULT 0,                    -- nsMsgMessageFlags bits
  priority INTEGER, has_attachments INTEGER NOT NULL DEFAULT 0,
  body_state INTEGER NOT NULL DEFAULT 0,               -- 0 none, 1 headers, 2 partial, 3 full
  blob_hash TEXT);                                     -- blake3 of the raw message, NULL if not downloaded
CREATE TABLE message_locations (                       -- where a message lives (Gmail labels = many rows)
  message_id INTEGER NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
  folder_id INTEGER NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
  remote_uid INTEGER, modseq INTEGER,
  PRIMARY KEY(folder_id, message_id));
CREATE UNIQUE INDEX message_locations_uid ON message_locations(folder_id, remote_uid) WHERE remote_uid IS NOT NULL;
CREATE TABLE message_references (message_id INTEGER REFERENCES messages(id) ON DELETE CASCADE,
  position INTEGER NOT NULL, ref_rfc_id TEXT NOT NULL, PRIMARY KEY(message_id, position));
CREATE TABLE threads (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  root_message_id INTEGER, subject_key TEXT, last_date INTEGER NOT NULL,
  message_count INTEGER NOT NULL DEFAULT 0, unread_count INTEGER NOT NULL DEFAULT 0);
CREATE TABLE message_properties (message_id INTEGER REFERENCES messages(id) ON DELETE CASCADE,
  name TEXT NOT NULL, value ANY, PRIMARY KEY(message_id, name));
CREATE TABLE attachments (id INTEGER PRIMARY KEY, message_id INTEGER NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
  part_id TEXT NOT NULL, filename TEXT, mime_type TEXT NOT NULL, size INTEGER,
  content_id TEXT, is_inline INTEGER NOT NULL DEFAULT 0);
CREATE TABLE tags (id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, label TEXT NOT NULL,
  color TEXT, sort_order INTEGER NOT NULL DEFAULT 0);
CREATE TABLE message_tags (message_id INTEGER REFERENCES messages(id) ON DELETE CASCADE,
  tag_id INTEGER REFERENCES tags(id) ON DELETE CASCADE, PRIMARY KEY(message_id, tag_id));
CREATE TABLE jobs (id INTEGER PRIMARY KEY, kind TEXT NOT NULL, payload TEXT NOT NULL,   -- JSON
  priority INTEGER NOT NULL DEFAULT 100, state TEXT NOT NULL DEFAULT 'queued',          -- queued|running|done|failed
  attempts INTEGER NOT NULL DEFAULT 0, run_after INTEGER NOT NULL, progress_done INTEGER, progress_total INTEGER,
  last_error TEXT, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
-- indexes (same idea as Panorama's messages_* indexes)
CREATE INDEX messages_thread ON messages(thread_id);
CREATE INDEX messages_date ON messages(date);
CREATE INDEX messages_rfc_id ON messages(account_id, rfc_message_id);
CREATE INDEX message_locations_message ON message_locations(message_id);
CREATE INDEX jobs_claim ON jobs(state, priority, run_after);
```

### Phase 6: accounts and identities

```sql
CREATE TABLE identities (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  name TEXT, email TEXT NOT NULL, reply_to TEXT, organization TEXT,
  signature_html TEXT, is_default INTEGER NOT NULL DEFAULT 0, sort_order INTEGER NOT NULL DEFAULT 0);
CREATE TABLE servers (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  role TEXT NOT NULL,                                  -- 'incoming'|'outgoing'
  protocol TEXT NOT NULL, host TEXT NOT NULL, port INTEGER NOT NULL,
  security TEXT NOT NULL,                              -- 'tls'|'starttls'|'none'
  auth TEXT NOT NULL,                                  -- 'password'|'cram-md5'|'oauth2'|'none'
  username TEXT, credential_ref TEXT);                 -- keyring entry name, never the secret
```

### Phases 9 and 11: sync and the offline queue

```sql
CREATE TABLE folder_sync_state (folder_id INTEGER PRIMARY KEY REFERENCES folders(id) ON DELETE CASCADE,
  uid_validity INTEGER, uid_next INTEGER, highest_modseq INTEGER,
  last_sync_at INTEGER, last_full_sync_at INTEGER, last_error TEXT);
CREATE TABLE pending_ops (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,                                  -- set_flags|move|copy|delete|append|expunge|create_folder|...
  payload TEXT NOT NULL, state TEXT NOT NULL DEFAULT 'pending',   -- pending|in_flight|done|failed
  attempts INTEGER NOT NULL DEFAULT 0, next_attempt_at INTEGER NOT NULL,
  undo_group TEXT, created_at INTEGER NOT NULL, last_error TEXT);
```

### Phase 12: views

```sql
CREATE TABLE views (id INTEGER PRIMARY KEY, name TEXT NOT NULL, icon TEXT,
  query TEXT NOT NULL,                                 -- JSON ViewQuery (folders, filters, search)
  sort TEXT NOT NULL, group_by TEXT, sort_order INTEGER NOT NULL DEFAULT 0);
CREATE TABLE view_hits (view_id INTEGER REFERENCES views(id) ON DELETE CASCADE,   -- like Panorama search_folder_hits
  message_id INTEGER REFERENCES messages(id) ON DELETE CASCADE, PRIMARY KEY(view_id, message_id));
```

### Phase 14: send queue

```sql
CREATE TABLE outbox (id INTEGER PRIMARY KEY, identity_id INTEGER NOT NULL REFERENCES identities(id),
  blob_hash TEXT NOT NULL, send_at INTEGER NOT NULL, state TEXT NOT NULL DEFAULT 'scheduled',
  attempts INTEGER NOT NULL DEFAULT 0, last_error TEXT, created_at INTEGER NOT NULL);
```

### Phase 15: indexing pipeline (AI-ready)

```sql
CREATE TABLE message_text (message_id INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE,
  body_text TEXT NOT NULL, attachment_names TEXT, extractor_version INTEGER NOT NULL, extracted_at INTEGER NOT NULL);
CREATE VIRTUAL TABLE message_fts USING fts5(
  subject, sender, recipients, body_text, attachment_names,
  content='', tokenize='unicode61 remove_diacritics 2');           -- contentless; rowid = message id
CREATE TABLE text_chunks (id INTEGER PRIMARY KEY, source_kind TEXT NOT NULL,  -- 'message'|'attachment'
  source_id INTEGER NOT NULL, chunk_index INTEGER NOT NULL, text TEXT NOT NULL,
  token_count INTEGER NOT NULL, chunker_version INTEGER NOT NULL,
  UNIQUE(source_kind, source_id, chunk_index));
```

### Every migration

The phase file holds the exact DDL. Phases not listed add no tables, only
settings keys or `message_properties` / `folder_properties` names.

| Migration | Phase | Adds |
|---|---|---|
| `0101_app_meta` | 1 | `app_meta` |
| `0301_settings` | 3 | `settings` |
| `0401_mail_core` | 4 | the Phase 4 block above |
| `0402_threading` | 4 | `messages.thread_parent_id`; indexes on `message_references(ref_rfc_id)` and `messages(account_id, subject_key)` |
| `0403_import_indexes` | 4 | index on `messages(blob_hash)`; unique top-level folder names per account |
| `0501_attachment_index` | 5 | index `attachments(message_id)` for per-message reads and replaces |
| `0502_remote_content` | 5 | `remote_content_senders` (sender/domain allow list) |
| `0601_accounts` | 6 | `identities`, `servers` |
| `0801_folder_remote_path` | 8 | unique index on `folders(account_id, remote_path)` |
| `0901_folder_sync_state` | 9 | `folder_sync_state` |
| `1101_pending_ops` | 11 | `pending_ops` (kinds grow in 14, 18, 19) |
| `1201_views` | 12 | `views`, `view_hits` |
| `1301_collected_addresses` | 13 | `collected_addresses` (moved into contacts in 22.3) |
| `1401_outbox` | 14 | `outbox` |
| `1501_search` | 15 | `message_text` (plus `segments`, `source_body_state`), `message_fts` (contentless delete), `text_chunks`, cleanup triggers |
| `1601_filters` | 16 | `filters`, `filter_log` |
| `1701_junk` | 17 | `junk_tokens`, `junk_training`, `junk_corpus` |
| `1901_gmail_messages` | 19 | `gmail_messages` (dedupe by X-GM-MSGID) |
| `2001_pop3_uidl` | 20 | `pop3_uidl` (replaces `popstate.dat`) |
| `2101_remote_item_ids` | 21 | `remote_item_ids` (text IDs for Exchange) |
| `2201_contacts` | 22 | `address_books`, `address_book_properties`, `contacts`, `contact_emails` |
| `2301_calendar_core` | 23 | `calendars`, `events` |
| `2401_calendar` | 24 | `calendar_properties`, `alarm_state`; CalDAV and recurrence columns on `events` |
| `2501_openpgp_keys` | 25 | `openpgp_certs`, `openpgp_cert_emails`, `openpgp_acceptance`, `openpgp_collected_keys`, `openpgp_collected_sources` |
| `2502_autocrypt_peers` | 25 | `autocrypt_peers` |
| `2503_message_security` | 25 | `message_security` (also used by S/MIME) |
| `2601_smime_certs` | 26 | `smime_certs`, `smime_cert_emails` |
| `2901_import_runs` | 29 | `import_runs`, `import_mappings` |
| `3301_news_groups` | 33 | `news_groups_available` |
| `3302_feeds` | 33 | `feed_subscriptions`, `feed_items` |
| `3401_plugins` | 34 | `plugins`, `plugin_grants`, `plugin_storage` |
| `3501_ai` | 35 | `embeddings` (with `chunker_version`), `ai_vector_index`, `ai_requests`. The sqlite-vec table `vec_chunks_d<dim>` is created at runtime, because its dimension depends on the chosen model |
| `3601_ai_summaries` | 36 | `ai_summaries`, `ai_digests` |
| `3901_ai_chat` | 39 | `ai_chat_conversations`, `ai_chat_messages`, `ai_chat_citations` |

**Property names shared across phases:**

- Junk results use Thunderbird's names: `junkscore`, `junkpercent` and
  `junkscoreorigin` (Phase 17).
- Safety results: `safety.report.v1`, `safety.phishing_ignored` and
  `privacy.trackers_blocked` (Phase 27).
- Encryption status lives in `message_security` (Phase 25).

The AI privacy policy (Phase 35) reads all of these.

## Blob store (`mrv-store/src/blobs/`)

- Raw RFC 5322 bytes are compressed with zstd (level 3) and written to
  `blobs/<h[0..2]>/<h[2..4]>/<blake3-hex>.eml.zst`.
- The same bytes always produce the same file, so duplicates (for example the
  same message under several Gmail labels) take no extra space.
- Writes go to a temp file, then `fsync`, then rename. This is the same
  commit-or-roll-back idea as Thunderbird's
  `TB/mailnews/base/src/MboxMsgOutputStream.cpp`.
- Deleting a message deletes its blob only when no `messages` row still uses
  that `blob_hash`. The check runs in the compaction job (Phase 18.5).
