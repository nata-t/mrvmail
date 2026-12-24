# Folder reconciliation

**In one sentence:** after every folder listing, `plan_reconcile` works out
what differs between the server and the `folders` table, and
`apply_reconcile` writes exactly that in one transaction.

**Where it lives:** `crates/mrv-sync/src/folder_sync/` · `reconcile.rs` ·
`apply.rs` · `sort_order.rs` · `counts.rs` · `refresh.rs`

## The idea

The server is the source of truth for IMAP folders (decision 0026). A
refresh lists everything, then makes the local tree equal to the listing:
insert what is new, update what changed, delete what is gone. Two things
are never deleted: saved searches (`Virtual`) and folders with no
`remote_path`, which only exist locally.

Planning and writing are separate steps. The planner is a pure function
over a *complete* listing, so a listing that broke off never reaches it. A
lost connection leaves the sidebar as it was, which is what
`test_imapOutOfStepResponse.js` demands.

## Planning

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/folder_sync/reconcile.rs:plan_reconcile}}
```

Rows and listing entries are matched by full remote path, normalized to
NFC. Panorama's `FolderDatabase::Reconcile` works per parent and compares
names byte for byte, with a comment that it should normalize; a server that
sends `siblîng` decomposed would otherwise look like a new folder every
time.

Flags are merged, not copied. The server decides the special-use roles and
the IMAP structure flags; the client keeps the flags it owns (`Favorite`,
`CheckNew`, `Offline`, `Virtual`). A role the user chose is applied to the
listing before planning (`RoleChoices` in `special_names.rs`), which is
what `mLockedFlags` achieves in `nsImapMailFolder::SetBoxFlags`.

## Writing

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/folder_sync/apply.rs:apply_reconcile}}
```

Inserts go shallow paths first, so every parent has a row before its
children look it up. Deletes come last; a child of a deleted parent goes
with the cascade, and both count as deleted. Then every sibling group gets
its `sort_order`.

## Sort order

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/folder_sync/sort_order.rs:sort_orders}}
```

This is `compareFolders` from `FolderUtils.sys.mjs`: the special folders
first in a fixed order (Inbox, Drafts, Templates, Sent, Archive, Junk,
Trash), then names under the ICU root collation with numeric ordering, so
`Folder 2` sorts before `Folder 10`. Thunderbird's `folderNameCollator` is
an `Intl.Collator` with `numeric: true`; `icu_collator` gives the same
order in Rust.

## Counts

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/folder_sync/counts.rs:fetch_counts}}
```

After the tree is written, every selectable folder gets a `STATUS`, or all
of them at once through `LIST … RETURN (STATUS …)` when the server has
LIST-STATUS (RFC 5819). `\Noselect` folders are skipped, as
`test_dontStatNoSelect.js` checks, and a folder the server won't report
doesn't stop the others. Phase 9 recomputes these counts from local rows
after each message sync.

## The whole refresh

```rust,ignore
{{#include ../../../../crates/mrv-sync/src/folder_sync/refresh.rs:refresh_folders}}
```

`FolderTreeChanged` is emitted once per refresh that changed anything, and
`FolderCountsChanged` names only the folders whose counts moved, so an idle
account costs the UI nothing.
