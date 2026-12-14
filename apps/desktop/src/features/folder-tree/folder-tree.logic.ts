import { FolderFlag, hasFlag, type FolderNode } from "@/shared/core-client";

// ANCHOR: sort_folders
/**
 * Special folders first, in Thunderbird's order (`SpecialFlagsOrder` in
 * `FolderComparator.cpp`); the first matching flag wins.
 */
const SPECIAL_ORDER: readonly number[] = [
  FolderFlag.Inbox,
  FolderFlag.Drafts,
  FolderFlag.Templates,
  FolderFlag.SentMail,
  FolderFlag.Archive,
  FolderFlag.Junk,
  FolderFlag.Trash,
  FolderFlag.Virtual,
  FolderFlag.Queue,
];

/** Names compare ignoring case and accents, like `AppCollator::CompareBase`. */
const collator = new Intl.Collator(undefined, { sensitivity: "base" });

export function specialRank(flags: number): number {
  const rank = SPECIAL_ORDER.findIndex((flag) => hasFlag(flags, flag));
  return rank === -1 ? SPECIAL_ORDER.length : rank;
}

export function compareFolders(a: FolderNode, b: FolderNode): number {
  return specialRank(a.flags) - specialRank(b.flags) || collator.compare(a.name, b.name);
}

/** Sorts every level of the tree. Ordinals from manual moves come in Phase 18. */
export function sortFolders(nodes: readonly FolderNode[]): FolderNode[] {
  return [...nodes]
    .sort(compareFolders)
    .map((node) => ({ ...node, children: sortFolders(node.children) }));
}
/** Sorts each account's folders; the accounts keep the order the core gives them. */
export function sortAccountFolders(roots: readonly FolderNode[]): FolderNode[] {
  return roots.map((root) => ({ ...root, children: sortFolders(root.children) }));
}
// ANCHOR_END: sort_folders

export interface VisibleFolder {
  node: FolderNode;
  depth: number;
  hasChildren: boolean;
  expanded: boolean;
}

/** The rows a tree shows: each folder, then its children if it is expanded. */
export function flattenVisible(
  nodes: readonly FolderNode[],
  expanded: ReadonlySet<number>,
  depth = 0,
): VisibleFolder[] {
  return nodes.flatMap((node) => {
    const hasChildren = node.children.length > 0;
    const open = hasChildren && expanded.has(node.id);
    const row: VisibleFolder = { node, depth, hasChildren, expanded: open };
    return open ? [row, ...flattenVisible(node.children, expanded, depth + 1)] : [row];
  });
}

/** Every folder that has subfolders: a tree starts with all of them open. */
export function parentIds(nodes: readonly FolderNode[]): number[] {
  return nodes.flatMap((node) =>
    node.children.length > 0 ? [node.id, ...parentIds(node.children)] : [],
  );
}

/** The folder with this id, anywhere under these roots. */
export function findFolder(nodes: readonly FolderNode[], id: number | null): FolderNode | null {
  for (const node of nodes) {
    if (node.id === id) return node;
    const found = findFolder(node.children, id);
    if (found) return found;
  }
  return null;
}

/** Where a new mail tab starts: the first account's Inbox, as in Thunderbird. */
export function firstInbox(roots: readonly FolderNode[]): FolderNode | null {
  const children = roots[0]?.children ?? [];
  return children.find((node) => hasFlag(node.flags, FolderFlag.Inbox)) ?? children[0] ?? null;
}
