// design-ref: sidebar-item, sidebar, folder-tree | sidebar__default__light__01 (rows 4 apart under a section header, nested pages indented); U4 fig:Ml8zBe:1:132 Left sidebar; folder-node.tsx
import { useCallback } from "react";

import { FolderNode } from "./folder-node/folder-node";
import { flattenVisible } from "./folder-tree.logic";
import { useCollapsedFolders } from "./folder-tree.store";
import type { FolderTreeNode } from "./folder-tree.types";
import { useTreeKeyboard } from "./use-tree-keyboard";

export interface FolderTreeProps {
  /** An account's root node; its children are the folders shown. */
  account: FolderTreeNode;
  selectedId: number | null;
  onSelect: (folder: FolderTreeNode) => void;
}

// ANCHOR: folder_tree
/** One account's folders as a tree. Folders start open; folding is remembered. */
export function FolderTree({ account, selectedId, onSelect }: FolderTreeProps) {
  const { collapsed, setOpen } = useCollapsedFolders();
  const rows = flattenVisible(account.children, collapsed);
  const focusId = rows.some((row) => row.node.id === selectedId) ? selectedId : rows[0]?.node.id;
  const select = useCallback(
    (node: FolderTreeNode) => {
      if (node.selectable) onSelect(node);
    },
    [onSelect],
  );
  const { treeRef, onKeyDown } = useTreeKeyboard({ rows, select, setOpen });
  return (
    <div
      ref={treeRef}
      role="tree"
      data-shortcut-context="tree"
      aria-label={`${account.name} folders`}
      className="flex flex-col gap-0.5"
    >
      {rows.map((row) => (
        <FolderNode
          key={row.node.id}
          {...row}
          selected={row.node.id === selectedId}
          focusable={row.node.id === focusId}
          onSelect={() => {
            select(row.node);
          }}
          onToggle={() => {
            setOpen(row.node.id, !row.expanded);
          }}
          onKeyDown={(event) => {
            onKeyDown(row.node.id, event);
          }}
        />
      ))}
    </div>
  );
}
// ANCHOR_END: folder_tree
