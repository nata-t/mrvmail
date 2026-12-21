-- Phase 6: identities and servers of an account. Mirrors Thunderbird's
-- nsIMsgIdentity and the incoming/outgoing server split (AccountConfig.sys.mjs).
-- Secrets never live here: credential_ref names the keychain entry.
CREATE TABLE identities (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  name TEXT, email TEXT NOT NULL, reply_to TEXT, organization TEXT,
  signature_html TEXT, is_default INTEGER NOT NULL DEFAULT 0, sort_order INTEGER NOT NULL DEFAULT 0);
CREATE TABLE servers (id INTEGER PRIMARY KEY, account_id INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
  role TEXT NOT NULL,                                  -- 'incoming'|'outgoing'
  protocol TEXT NOT NULL, host TEXT NOT NULL, port INTEGER NOT NULL,
  security TEXT NOT NULL,                              -- 'tls'|'starttls'|'none'
  auth TEXT NOT NULL,                                  -- 'password'|'cram-md5'|'oauth2'|'none'
  username TEXT, credential_ref TEXT);                 -- keyring entry name, never the secret
CREATE INDEX identities_account ON identities(account_id);
CREATE INDEX servers_account ON servers(account_id, role);
