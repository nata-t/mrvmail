-- Phase 9: where each folder's IMAP sync stands. UIDVALIDITY, UIDNEXT and
-- HIGHESTMODSEQ from the last SELECT (RFC 9051 §7.3, RFC 7162 §3.1), when it
-- last synced fully, and the last error for the status popover.
CREATE TABLE folder_sync_state (folder_id INTEGER PRIMARY KEY REFERENCES folders(id) ON DELETE CASCADE,
  uid_validity INTEGER, uid_next INTEGER, highest_modseq INTEGER,
  last_sync_at INTEGER, last_full_sync_at INTEGER, last_error TEXT);
