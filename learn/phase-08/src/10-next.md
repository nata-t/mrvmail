# What's next

- **Phase 9, IMAP message sync:** headers for every synced folder, newest
  first, with QRESYNC and CONDSTORE where the server has them, bodies on
  open and in the background, and the "Syncing Inbox" footer. The pool, the
  backend and the supervisor from this phase carry it.
- **Phase 10, live updates:** IDLE on the INBOX connection the pool already
  keeps apart, and desktop notifications.
- **Phase 11, actions and offline:** creating, renaming, deleting and
  subscribing folders, which this phase only mirrors.

Open from this phase:

- No capture shows an account status indicator; the dot is derived and
  recorded as `missing-reference` under `sync-status`.
- Gmail's `\Important` and `\Flagged` folders have no icon of their own.
- The Microsoft registration is still deferred ("Microsoft directory" in
  `OPEN-QUESTIONS.md`).
