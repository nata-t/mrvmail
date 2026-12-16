-- Phase 5: attachment rows are read and replaced per message
-- (attachments_of, save_body_summary). Without this index each lookup scans
-- every attachment, which makes a 500,000-message import quadratic.
CREATE INDEX attachments_message ON attachments(message_id);
