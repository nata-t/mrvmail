// design-ref: sidebar-item, sidebar | sidebar__default__light__01 (rows 4 apart under a section header); U4 fig:Ml8zBe:1:132 Left sidebar; folder-row.tsx
import { useState } from "react";

import type { FolderNode } from "@/shared/core-client";

import { FolderRow } from "./folder-row/folder-row";
import { flattenVisible, parentIds } from "./folder-tree.logic";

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
  const toggle = (id: number) => {
    setExpanded((open) => {
      const next = new Set(open);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  };
  return (
    <div role="tree" aria-label={`${account.name} folders`} className="flex flex-col gap-0.5">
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
            toggle(row.node.id);
          }}
        />
      ))}
    </div>
  );
}
