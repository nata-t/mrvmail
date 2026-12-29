# Architecture

```text
 mrv-imap (protocol)            mrv-sync (engine)                 mrv-store / mrv-mailbox
 ──────────────────             ─────────────────                 ──────────────────────
 select_mailbox   ──────►  MailBackend::select
 search_all_uids  ──────►  MailBackend::search_all_uids           folder_sync_state
 fetch_headers    ──────►  MailBackend::fetch_headers   ──┐       message_locations (UID cache)
 fetch_previews   ──────►  MailBackend::fetch_previews    │
 flags_from_imap           choose_strategy                 ├──►   to_prepared ──► IngestBatch::commit
                           initial_sync ◄── AdaptiveSize ──┘             │
                           fill_snippets (job sync.snippets)             ▼
                           SyncEvents ───────────────────────────► EventBus → CoreEvent::SyncProgress
```

- **mrv-imap** speaks protocol only. It knows commands and replies, never
  the database. Every function here takes an `ImapConnection` and returns
  protocol-neutral types from `mrv-types` (`FetchedHeader`, `SelectInfo`,
  `UidSet`).
- **`MailBackend`** (in mrv-sync) is the seam: POP3 and Exchange implement
  the same methods later, and every message method defaults to
  `Unsupported` so a backend adds what its protocol has.
- **mrv-sync** owns the sync logic and is the only crate here that writes
  to the store, through the repositories in `mrv-store` and the ingest path
  in `mrv-mailbox`, so a synced message and an imported one are the same
  kind of row.
- **Events** flow one way: `SyncEvents` extends `MailboxEvents`, mrv-core's
  bus implements both, and the desktop app mirrors `SyncProgress` to the
  webview for the status footer (9.9).

Sub-phases 9.3 to 9.6 add the incremental strategies and the reset on the
same seam; 9.7 and 9.8 add body fetches behind `fetch_message` and
`fetch_part`.
