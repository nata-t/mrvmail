import { useCallback, useRef, type KeyboardEvent } from "react";

import type { VisibleFolder } from "./folder-tree.logic";
import type { FolderTreeNode } from "./folder-tree.types";
import { treeKeyMove } from "./tree-keyboard.logic";

export interface TreeKeyboardOptions {
  rows: readonly VisibleFolder[];
  /** Arrow keys select as they move, as in Thunderbird's folder pane. */
  select: (node: FolderTreeNode) => void;
  setOpen: (id: number, open: boolean) => void;
}

/**
 * Keyboard support for a folder tree with a roving tabindex: only one row is
 * in the Tab order, and the arrow keys move focus (and selection) between rows.
 */
export function useTreeKeyboard({ rows, select, setOpen }: TreeKeyboardOptions) {
  const treeRef = useRef<HTMLDivElement>(null);
  const onKeyDown = useCallback(
    (id: number, event: KeyboardEvent) => {
      const move = treeKeyMove(rows, id, event.key);
      if (!move) return;
      event.preventDefault();
      if (move.kind !== "focus") {
        setOpen(move.id, move.kind === "expand");
        return;
      }
      const row = rows.find((candidate) => candidate.node.id === move.id);
      if (row) select(row.node);
      treeRef.current?.querySelector<HTMLElement>(`[data-folder-id="${String(move.id)}"]`)?.focus();
    },
    [rows, select, setOpen],
  );
  return { treeRef, onKeyDown };
}
