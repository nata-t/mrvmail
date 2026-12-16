# Architecture

Phase 4 puts real mail behind the view contract Phase 3 defined. The webview
didn't change shape: it still opens views and asks for windows of rows. What
answers is now the core.

```text
 webview (React)               desktop shell (Tauri)     mrv-core
 ───────────────               ─────────────────────     ────────
 import dialog ── start_import ──▶ JobService ──▶ job queue (mrv-jobs, SQLite)
                                                    │ runs
                                                    ▼
                                    mrv-import: mbox · eml · maildir · tb-local
                                                    │ raw messages
                                                    ▼
                                    mrv-mailbox ingest: parse (mrv-mime, rayon)
                                      ├─ blobs ──▶ BlobStore (files, batched syncfs)
                                      └─ rows ───▶ writer actor ──▶ SQLite (WAL)
                                                    │ MessagesIngested
                                                    ▼
 message list ── open_view ──────▶ LiveViews (keys in memory) ◀── read pool
              ── view_window ────▶   window = one id lookup
              ◀─ MessagesChanged ──  views whose filter matches new mail
```

- **One writer, many readers.** Every write goes through one actor thread with
  one connection; reads come from a pool of read-only connections. SQLite in
  WAL mode lets them run side by side (decision 0015).
- **Bodies outside the database.** Raw messages live in a content-addressed
  blob store; the database keeps headers, flags and locations.
- **Threads as mail arrives.** Ingest threads each message the moment it is
  written, in Thunderbird's lookup order (decision 0017).
- **Views hold keys, not rows.** An open view keeps its ordered message IDs;
  a window is one lookup of at most a few hundred rows (decision 0018).
- **Imports are jobs.** A durable queue claims, retries and resumes them after
  a crash, and reports progress at most a few times a second.

New crates: `mrv-mime` (headers and charsets), `mrv-import` (the readers),
`mrv-mailbox` (ingest, threading, live views), `mrv-jobs` (the queue) and
`mrv-bench` (the budgets). New commands: `list_folders`, `open_view`,
`update_view`, `set_thread_expanded`, `set_all_threads_expanded`,
`view_window`, `view_count`, `close_view`, `start_import`, `cancel_job` and
`list_jobs`.
