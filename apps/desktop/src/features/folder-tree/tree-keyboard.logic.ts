import type { VisibleFolder } from "./folder-tree.logic";

/** What a key press does to the tree. */
export type TreeMove =
  { kind: "focus"; id: number } | { kind: "expand"; id: number } | { kind: "collapse"; id: number };

/** The nearest row above `index` one level up. */
function parentOf(rows: readonly VisibleFolder[], index: number): VisibleFolder | undefined {
  const depth = rows[index]?.depth ?? 0;
  for (let above = index - 1; above >= 0; above -= 1) {
    if (rows[above]?.depth === depth - 1) return rows[above];
  }
  return undefined;
}

function sideways(rows: readonly VisibleFolder[], index: number, key: string): TreeMove | null {
  const row = rows[index];
  if (!row) return null;
  if (key === "ArrowRight") {
    if (!row.hasChildren) return null;
    const child = rows[index + 1];
    return row.expanded && child
      ? { kind: "focus", id: child.node.id }
      : { kind: "expand", id: row.node.id };
  }
  if (row.expanded) return { kind: "collapse", id: row.node.id };
  const parent = parentOf(rows, index);
  return parent ? { kind: "focus", id: parent.node.id } : null;
}

// ANCHOR: tree_key_move
/**
 * The WAI-ARIA tree keys: Up and Down move, Right opens a folder or enters
 * it, Left closes it or goes to its parent, Home and End jump to the ends.
 * Returns null for keys the tree doesn't handle.
 */
export function treeKeyMove(
  rows: readonly VisibleFolder[],
  currentId: number,
  key: string,
): TreeMove | null {
  const index = rows.findIndex((row) => row.node.id === currentId);
  const target = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: rows.length - 1 }[key];
  if (target !== undefined) {
    const row = rows[target];
    return row && target !== index ? { kind: "focus", id: row.node.id } : null;
  }
  return key === "ArrowRight" || key === "ArrowLeft" ? sideways(rows, index, key) : null;
}
// ANCHOR_END: tree_key_move
