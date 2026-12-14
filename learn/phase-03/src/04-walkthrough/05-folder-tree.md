# The folder tree

**In one sentence:** each account's folders are sorted the way Thunderbird
sorts them, flattened into rows, and driven with the keyboard the way the
WAI-ARIA tree pattern describes.

**Where it lives:** `apps/desktop/src/features/folder-tree/` ·
`apps/desktop/src/features/sidebar/`

## The idea

Thunderbird always lists an account's special folders first and in a fixed
order: Inbox, Drafts, Templates, Sent, Archives, Junk, Trash, saved searches,
then the Outbox. Everything else follows by name.
`FolderComparator.cpp` in Panorama does this with `SpecialFlagsOrder`: it checks
the folder's flags in that order, and the first one that matches decides the
rank. Names compare with a collator that ignores case and accents, so "ëcho"
sorts before "Foxtrot". A folder the user dragged into place has an *ordinal*
that beats both; that comes with folder management in Phase 18.

The core returns one root node per account, with its folders below it. The
sidebar draws one collapsible section per account. Inside a section the tree
is flattened into a list of rows: each folder, followed by its children if it
is open. A flat list is easy to render, and easy to move through with the
keyboard.

## The code

**File:** `apps/desktop/src/features/folder-tree/folder-tree.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/folder-tree/folder-tree.logic.ts:sort_folders}}
```

**What it does:** ranks each folder by its first special flag, then by name,
at every level. The accounts themselves keep the order the core gives them.

**Why it's written this way:** the test ports `testSpecialFolders` from
`TB/mailnews/db/panorama/test/xpcshell/test_sort.js`. It uses the same twelve
folders with the same flags and expects the same order.

**File:** `apps/desktop/src/features/folder-tree/tree-keyboard.logic.ts`

```ts
{{#include ../../../../apps/desktop/src/features/folder-tree/tree-keyboard.logic.ts:tree_key_move}}
```

**What it does:** turns a key press into a move: focus another row, open a
folder, or close one.

**Why it's written this way:** the rules are a pure function over the
flattened rows, so each key is tested without rendering anything.
`use-tree-keyboard.ts` applies the move. Moving focus also selects the
folder, as Thunderbird's folder pane does. Only one row is in the Tab order at
a time (a *roving tabindex*), so Tab leaves the tree in one press instead of
stopping on every folder.

**File:** `apps/desktop/src/features/folder-tree/folder-tree.queries.ts`

```ts
{{#include ../../../../apps/desktop/src/features/folder-tree/folder-tree.queries.ts:folder_counts_rule}}
```

**What it does:** when the core says folder counts changed, the tree is
fetched again, so the unread numbers update.

## Try it

```bash
just dev-web
```

Click a folder in the sidebar, then use the arrow keys. Left on "Projects"
closes it, Right opens it again, and Right once more moves into "Launch".
Collapse the "Work" section and reload: it stays collapsed (`ui.sidebar`).
