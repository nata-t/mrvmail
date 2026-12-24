import { describe, expect, it } from "vitest";

import { flattenVisible } from "./folder-tree.logic";
import type { FolderTreeNode } from "./folder-tree.types";
import { treeKeyMove } from "./tree-keyboard.logic";

function folder(id: number, children: FolderTreeNode[] = []): FolderTreeNode {
  const base = { id, account_id: 1, parent_id: null, name: `f${String(id)}`, flags: 0 };
  const more = { total_count: 0, unread_count: 0, selectable: true, subscribed: true };
  return { ...base, ...more, remote_path: null, sort_order: null, children };
}

// 1
// 2
//   3
//     4
// 5
const tree = [folder(1), folder(2, [folder(3, [folder(4)])]), folder(5)];
const open = flattenVisible(tree, new Set());
const closed = flattenVisible(tree, new Set([2, 3]));

describe("treeKeyMove", () => {
  it("moves up and down through visible rows and stops at the ends", () => {
    expect(treeKeyMove(open, 2, "ArrowDown")).toEqual({ kind: "focus", id: 3 });
    expect(treeKeyMove(open, 4, "ArrowDown")).toEqual({ kind: "focus", id: 5 });
    expect(treeKeyMove(open, 3, "ArrowUp")).toEqual({ kind: "focus", id: 2 });
    expect(treeKeyMove(open, 5, "ArrowDown")).toBeNull();
    expect(treeKeyMove(open, 1, "ArrowUp")).toBeNull();
    expect(treeKeyMove(closed, 2, "ArrowDown")).toEqual({ kind: "focus", id: 5 });
  });

  it("jumps to the first and last row", () => {
    expect(treeKeyMove(open, 3, "Home")).toEqual({ kind: "focus", id: 1 });
    expect(treeKeyMove(open, 3, "End")).toEqual({ kind: "focus", id: 5 });
    expect(treeKeyMove(open, 5, "End")).toBeNull();
  });

  it("opens a closed folder with Right, then enters it", () => {
    expect(treeKeyMove(closed, 2, "ArrowRight")).toEqual({ kind: "expand", id: 2 });
    expect(treeKeyMove(open, 2, "ArrowRight")).toEqual({ kind: "focus", id: 3 });
    expect(treeKeyMove(open, 4, "ArrowRight")).toBeNull();
  });

  it("closes an open folder with Left, else goes to its parent", () => {
    expect(treeKeyMove(open, 3, "ArrowLeft")).toEqual({ kind: "collapse", id: 3 });
    expect(treeKeyMove(open, 4, "ArrowLeft")).toEqual({ kind: "focus", id: 3 });
    expect(treeKeyMove(open, 1, "ArrowLeft")).toBeNull();
  });

  it("ignores other keys", () => {
    expect(treeKeyMove(open, 1, "Enter")).toBeNull();
    expect(treeKeyMove(open, 1, "a")).toBeNull();
  });
});
