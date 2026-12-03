# 0006: Local-first: the UI reads only the local database

- Status: Accepted
- Date: 2026-12-03
- Phase: plan

## Context
Thunderbird can work offline: `TB/mailnews/imap/src/nsImapOfflineSync.cpp`
replays operations recorded while offline. That is an optional mode, though.
Online, many actions wait for the server.

## Options
1. Online-first, with an offline mode (Thunderbird's model): simpler at the
   start, but two code paths, and the UI waits on the network.
2. Local-first: the UI only reads the local database, and every action writes
   locally first, then reaches the server through a queue.

## Decision
Local-first. The network fills the database in the background. User actions
change the database first and are queued in `pending_ops` (Phase 11), which
replays them to the server.

## Consequences
- The UI is fast and works the same online and offline.
- Conflicts must be resolved when replaying: the server wins for folders (0026),
  and ops are retried with backoff.
- Tests can drive the UI from a database fixture, with no server.
