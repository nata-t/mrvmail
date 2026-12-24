# Architecture

```
apps/desktop (sidebar, folder-tree, account menu, status dot)
   │  folders_tree · sync_refresh_folders · events
   ▼
mrv-core   SyncService: one AccountSupervisor per account, started at launch,
   │       followed as accounts come and go
   ▼
mrv-sync   MailBackend ── ImapBackend ── ImapPool ── AccountConnector
   │       refresh: list → plan_reconcile → apply_reconcile → counts
   ▼                                  │
mrv-imap   connect, auth, session     ▼
           setup, LIST, STATUS     mrv-store  folders, folder_properties
```

- **`mrv-imap`** speaks protocol only. It returns `RemoteMailbox` and
  `RemoteFolder` values and never sees the store.
- **`mrv-sync`** owns the sync: the `MailBackend` trait, its IMAP
  implementation over the pool, the pure reconcile planner, the writer that
  applies a plan, the count fetcher and the supervisors.
- **`mrv-core`** wires accounts to supervisors (`SyncService`) and turns
  `SyncEvents` into `CoreEvent::FolderTreeChanged`, `FolderCountsChanged`
  and `AccountStatusChanged`.
- **The desktop app** asks for one account's folder rows at a time and
  nests them itself; the tree refetches on the events.

The fake IMAP server in `mrv-testkit` stands in for every real server in
the unit tests; Dovecot, Stalwart and GreenMail run in Docker for the
`integration` profile.
