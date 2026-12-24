# The folder tree UI

**In one sentence:** the sidebar shows each account's real folders from the
`folders` table, nested and ordered as the server listed them, with role
icons, unread counts, remembered folding and an account menu.

**Where it lives:** `apps/desktop/src/features/folder-tree/` ·
`apps/desktop/src/features/sidebar/accounts-section/` ·
`apps/desktop/src-tauri/src/features/folders/commands.rs`

## From rows to a tree

```rust,ignore
{{#include ../../../../apps/desktop/src-tauri/src/features/folders/commands.rs:folder_node_dto}}
```

`folders_tree(account_id)` hands the webview flat rows: parent, flags,
counts, subscription, whether the folder can be opened, the server path and
the position the core gave it (`compareFolders`, 8.6.3). The webview nests
them:

```ts,ignore
{{#include ../../../../apps/desktop/src/features/folder-tree/folder-tree.logic.ts:build_nested_tree}}
```

Rows with a stored order keep it; a local account, which has none, falls
back to roles then names (`compareFolders` again, in TypeScript this time).
Unsubscribed folders stay out of the tree unless the account's
`imap.use_subscription` is off. A `\Noselect` level such as Gmail's
`[Gmail]` is kept so its children have a home, but it can't be opened.

## One query per account

```ts,ignore
{{#include ../../../../apps/desktop/src/features/folder-tree/use-folder-tree.ts:use_account_folders}}
```

`FolderTreeChanged { account }` refetches one account's rows;
`FolderCountsChanged` refetches them all, since counts live in the rows.
The sidebar's hook builds one root per account from the account list, and
`boot.ts` prefetches every account's rows right after the list, so the
first paint waits on nothing else (B1).

```ts,ignore
{{#include ../../../../apps/desktop/src/features/folder-tree/use-folder-tree.ts:show_unsubscribed}}
```

## Icons, rows and folding

```ts,ignore
{{#include ../../../../apps/desktop/src/features/folder-tree/folder-icon.logic.ts:folder_icon}}
```

The icon follows the folder's role, as `getFolderIcon` does, drawn from the
Notion Icons set (U1): Inbox, Drafts, Sent, All Mail, Archive, Junk, Trash
and a plain folder. The row itself is the sidebar row of Page 1 (U4): 32
tall, a 20px icon, the label in `--text-secondary`, the selected fill
`--surface-selected-nav`, and the page-tree caret that appears on hover for
a folder with subfolders.

```tsx,ignore
{{#include ../../../../apps/desktop/src/features/folder-tree/folder-tree.store.ts:folder_tree_store}}
```

Folding is kept in `ui.folder_tree.collapsed`: a list of folded folders,
so a folder discovered later starts open and the setting stays small.

## The account menu and the status dot

```tsx,ignore
{{#include ../../../../apps/desktop/src/features/sidebar/accounts-section/account-menu.tsx:account_menu}}
```

**Refresh folders** calls `sync_refresh_folders`, which asks the account's
supervisor to list again; the tree arrives through `FolderTreeChanged`.
**Show unsubscribed folders** flips `imap.use_subscription`, Thunderbird's
"Show only subscribed folders" the other way round.

```tsx,ignore
{{#include ../../../../apps/desktop/src/features/sidebar/accounts-section/account-status-dot.tsx:account_status_dot}}
```

The dot after an account's name shows what its supervisor last reported:
online, offline (with the error in the tooltip), needs sign-in, or
connecting. No reference shows such an indicator yet; it is derived from
the colored view icons of the sidebar reference and recorded as
`missing-reference` under `sync-status` in the catalogue.

## Folders the store hasn't filled yet

Clicking a folder opens its message list. Until Phase 9 syncs messages, a
synced folder has none locally; when the server reported some, the list
says "Messages for this folder haven't been downloaded yet" instead of
"Nothing here", with the server's count.

## Try it

```bash
pnpm -C apps/desktop vitest run folder-tree
pnpm -C apps/desktop e2e --project=chromium e2e/folder-tree.spec.ts
```
