# 0026: Folder reconciliation: the server is the source of truth

- Status: Accepted
- Date: 2026-12-24
- Phase: 8.6

## Context
After every folder discovery the local `folders` table has to match what the
IMAP server listed. Panorama's `FolderDatabase::Reconcile`
(`TB/mailnews/db/panorama/src/FolderDatabase.cpp`) does this per parent:
delete the children not in the list unless they are `Virtual`, insert the
missing ones, and leaves an open TODO about NFC-normalizing names. Its test,
`test_reconcile.js`, covers insert, keep and delete with a non-ASCII name.
Thunderbird's IMAP code adds two rules worth keeping: a discovery that broke
off must not remove folders (`test_imapOutOfStepResponse.js`), and the roles a
user chose win over what the server says (`mLockedFlags` in
`nsImapMailFolder::SetBoxFlags`).

## Options
1. **The server is the source of truth for IMAP folders.** Reconcile on the
   full remote path: insert, update and delete to match a complete listing;
   never touch `Virtual` or local-only folders. A server-side rename is a
   delete plus an insert.
2. The database is the source of truth (the direction of Panorama's TODO):
   only add folders, and let the user remove the rest by hand.
3. Match renames by `UIDVALIDITY` during reconciliation, so a renamed folder
   keeps its row and its messages.

## Decision
Option 1. `plan_reconcile(local, remote)` in
`crates/mrv-sync/src/folder_sync/reconcile.rs` is a pure function over a
complete listing; `apply_reconcile` writes the plan in one transaction. Paths
compare in NFC. The flags the client owns (`Virtual`, `Favorite`, `CheckNew`,
`Offline`, `OfflineEvents`, `Elided`) are kept; every other flag follows the
server. User-chosen roles are applied to the listing before planning
(`RoleChoices`), which is what `mLockedFlags` achieves in Thunderbird.

## Consequences
- A folder renamed on the server disappears and reappears empty until Phase
  18 matches renames (by `UIDVALIDITY`, option 3) and moves the messages.
- A failed listing never reaches the planner, so a flaky connection can't
  empty the sidebar; the supervisor just stays on the last tree.
- Deleting a folder locally means deleting its messages; Phase 9 confirms
  that the message rows go with the folder (`ON DELETE CASCADE`) and Phase 11
  replays the delete to the server.
