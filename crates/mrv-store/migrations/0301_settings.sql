-- Phase 3: settings and UI state (open tabs, pane sizes, theme). Values are JSON.
-- scope: 'app' | 'account:<id>' | 'identity:<id>' (identities arrive in Phase 6).
CREATE TABLE settings (scope TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,
  PRIMARY KEY(scope, key));
