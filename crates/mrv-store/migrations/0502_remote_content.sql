-- Phase 5: senders and domains allowed (or denied) to load remote content.
-- Mirrors Thunderbird's "image" permissions on
-- chrome://messenger/content/email=<pattern> (nsMsgContentPolicy.cpp).
CREATE TABLE remote_content_senders (
  pattern TEXT PRIMARY KEY,        -- 'user@example.com' or '@example.com' (domain lowercase ACE)
  action INTEGER NOT NULL,         -- 1 allow, 2 deny (nsIPermissionManager values)
  created_at INTEGER NOT NULL);
