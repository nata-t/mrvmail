# 0039: Undo send and scheduled send

- Status: Accepted
- Date: 2026-12-29
- Phase: 14.5

## Context
Thunderbird has neither undo send nor scheduled send (10-thunderbird-map), so
both are new. The durable outbox from 14.4 already holds every message with a
`send_at` time and a worker that sends due rows only while online. Both
features can ride on that row: a short delay before `send_at` for undo, and a
user-picked `send_at` for scheduling. Scheduling locally means nothing runs
while mrvmail is closed; a server-side schedule would need a provider API
that plain IMAP/SMTP accounts don't have.

## Options
1. **Delay window in the outbox, local scheduling**: undo is
   `outbox_cancel` before `send_at`; scheduled rows wait for the app; overdue
   rows send at the next start. Works for every account. Mail scheduled for a
   time when the app is closed goes out late.
2. Provider-side scheduling (Gmail, Graph) where available, local elsewhere.
   Two code paths, and the behavior depends on the account.
3. No scheduling, undo only.

## Decision
Option 1, confirmed by the user on 2026-12-29 ("Undo send" in
`OPEN-QUESTIONS.md`). `compose.undo_send_secs` defaults to 10. Scheduled send
runs only while the app is running; a row whose `send_at` passed while the
app was closed is sent at the next start, once online.

## Consequences
- One send path: every send is an outbox row with a `send_at`.
- Undo after the worker marked the row `sending` shows "Already sent".
- The scheduling UI must say that the app needs to be running at the
  scheduled time.
- Revisit provider-side scheduling when Phase 21 (Exchange/Graph) lands.
