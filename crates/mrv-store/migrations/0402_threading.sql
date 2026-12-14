-- Phase 4: threading support (plan/phases/phase-04-local-store-import.md).
-- JWZ keeps a parent per message, like Panorama's threadParent column.
ALTER TABLE messages ADD COLUMN thread_parent_id INTEGER REFERENCES messages(id) ON DELETE SET NULL;
CREATE INDEX messages_thread_parent ON messages(thread_parent_id);
-- "Which messages reference this Message-ID?" (correct threading, placeholder siblings)
CREATE INDEX message_references_ref ON message_references(ref_rfc_id);
-- Subject threading when mail.strict_threading is off
CREATE INDEX messages_subject_key ON messages(account_id, subject_key);
