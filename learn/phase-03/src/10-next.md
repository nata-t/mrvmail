# What's next

**Phase 4: Local store, import, threading and live views** replaces the demo
mailbox with the real one:

- The SQLite store gains a writer actor, a read pool and a blob store.
- Importers read mbox, eml, maildir and Thunderbird's Local Folders, with JWZ
  threading.
- Live views answer the view contract this phase defined. The list, the
  sidebar counts and the palette's folder group switch from the demo source to
  the core (`TODO(phase-4.6.7)`), and date groups come to the list.
- A benchmark corpus of 100,000 messages and the first budget numbers: the
  list must scroll it smoothly and re-sort at once.

The shell doesn't change shape: the core sends `MessagesChanged` and
`FolderCountsChanged`, and the invalidation rules from this phase refetch the
right windows.
