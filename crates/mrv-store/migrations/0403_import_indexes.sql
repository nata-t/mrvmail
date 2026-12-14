-- Phase 4: indexes import relies on.
-- Import skips a message whose raw bytes are already in the folder
-- (message_ids_in_folder_with_blob). Without this index each check scans the
-- whole folder, which makes a 100,000-message import quadratic.
CREATE INDEX messages_blob_hash ON messages(blob_hash) WHERE blob_hash IS NOT NULL;
-- folders has UNIQUE(account_id, parent_id, name), but SQLite treats NULLs as
-- distinct, so two top-level folders could share a name. This closes that gap.
CREATE UNIQUE INDEX folders_top_level_name ON folders(account_id, name) WHERE parent_id IS NULL;
