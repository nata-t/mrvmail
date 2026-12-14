-- Phase 4: local mail. Copied byte for byte from the "Phase 4: local mail"
-- block of plan/foundations/06-data-model.md.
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
