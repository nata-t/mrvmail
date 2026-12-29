# What's next

- **Phase 10** adds IDLE and desktop notifications on top of the sync loop
  built here: the Inbox connection waits for the server instead of polling,
  and a new message becomes a notification.
- **Phase 11** writes back: flag changes, moves and deletes made in the app
  go to the server, with the offline queue and undo.
- **Open from this phase:** the Microsoft directory for the live Microsoft
  checks is still deferred (OPEN-QUESTIONS, 0023 amendment); the sync status
  surface still has no capture from Notion Mail (`missing-reference`).
