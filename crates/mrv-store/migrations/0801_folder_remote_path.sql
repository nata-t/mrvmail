-- Phase 8: one local folder per server mailbox. UNIQUE(account_id, parent_id, name)
-- from 0401 doesn't cover top-level folders, because SQLite treats NULL
-- parent_ids as distinct.
CREATE UNIQUE INDEX folders_remote_path ON folders(account_id, remote_path) WHERE remote_path IS NOT NULL;
