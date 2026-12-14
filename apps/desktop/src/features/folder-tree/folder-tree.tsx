// design-ref: sidebar-item, sidebar | sidebar__default__light__01 (rows 4 apart under a section header); U4 fig:Ml8zBe:1:132 Left sidebar; folder-row.tsx
import { useCallback, useState } from "react";

import type { FolderNode } from "@/shared/core-client";

import { FolderRow } from "./folder-row/folder-row";
import { flattenVisible, parentIds } from "./folder-tree.logic";
import { useTreeKeyboard } from "./use-tree-keyboard";

export interface FolderTreeProps {
  /** An account's root node; its children are the folders shown. */
  account: FolderNode;
  selectedId: number | null;
  onSelect: (folder: FolderNode) => void;
}

/** One account's folders as a tree. Folders with subfolders start open. */
export function FolderTree({ account, selectedId, onSelect }: FolderTreeProps) {
  const [expanded, setExpanded] = useState<ReadonlySet<number>>(
    () => new Set(parentIds(account.children)),
  );
  const rows = flattenVisible(account.children, expanded);
  const focusId = rows.some((row) => row.node.id === selectedId) ? selectedId : rows[0]?.node.id;
  const setOpen = useCallback((id: number, open: boolean) => {
    setExpanded((current) => {
      const next = new Set(current);
      if (open) next.add(id);
      else next.delete(id);
      return next;
    });
  }, []);
  const { treeRef, onKeyDown } = useTreeKeyboard({ rows, select: onSelect, setOpen });
  return (
    <div
      ref={treeRef}
      role="tree"
      data-shortcut-context="tree"
      aria-label={`${account.name} folders`}
      className="flex flex-col gap-0.5"
    >
      {rows.map((row) => (
        <FolderRow
          key={row.node.id}
          {...row}
          selected={row.node.id === selectedId}
          focusable={row.node.id === focusId}
          onSelect={() => {
            onSelect(row.node);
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
