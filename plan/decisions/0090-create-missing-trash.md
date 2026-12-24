# 0090: Create a missing Trash folder on the server

- Status: Accepted
- Date: 2026-12-24
- Phase: 8.5

## Context
When folder discovery finds no Trash on an IMAP account, Thunderbird
creates one on the server: `LIST <trash>`, then `CREATE`, plus `SUBSCRIBE`
when auto-subscribe is on, then `LIST` again
(`TB/mailnews/imap/test/unit/test_imapTrashDiscovery.js`, `test_missingTrash`:
one CREATE on the first discovery, none on the second). It does this only
while the account deletes by moving messages to Trash, which is the default.
Without a Trash folder, deleting has nowhere to move messages to.

## Options
1. **Copy Thunderbird**: create Trash on the server when none is found,
   only in move-to-Trash mode.
2. Never create it, and fall back to marking messages `\Deleted`.
3. Ask in the app before creating it.

## Decision
Option 1, chosen by the user on 2026-12-24 ("Create Trash on the server" in
`OPEN-QUESTIONS.md`). Step 8.5.2 creates `Trash` inside the personal
namespace (with the namespace prefix and delimiter) and subscribes it, only
when no folder has the Trash role after the attribute and name matching, and
only while the account's delete model is move-to-Trash.

## Consequences
- A first sync can write to the server: one CREATE, at most once per
  account, because the next discovery finds the folder.
- The ported `test_imapTrashDiscovery.js` checks exactly one CREATE.
- If the CREATE fails (`NO`, quota or permissions), discovery continues
  without a Trash role and the failure is logged; deleting then falls back to
  the delete model Phase 11 defines for that case.
