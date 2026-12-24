import { FolderFlag, hasFlag, type FolderNodeDto } from "@/shared/core-client";

import type { FolderTreeNode } from "./folder-tree.types";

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
const collator = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });

export function specialRank(flags: number): number {
  const rank = SPECIAL_ORDER.findIndex((flag) => hasFlag(flags, flag));
  return rank === -1 ? SPECIAL_ORDER.length : rank;
}

/**
 * `compareFolders`: the server order the core stored (`sort_order`) when
 * both have one, else roles then names. Local accounts have no order yet.
 */
export function compareFolders(a: FolderTreeNode, b: FolderTreeNode): number {
  if (a.sort_order !== null && b.sort_order !== null) return a.sort_order - b.sort_order;
  return specialRank(a.flags) - specialRank(b.flags) || collator.compare(a.name, b.name);
}

/** Sorts every level of the tree. Ordinals from manual moves come in Phase 18. */
export function sortFolders(nodes: readonly FolderTreeNode[]): FolderTreeNode[] {
  return [...nodes]
    .sort(compareFolders)
    .map((node) => ({ ...node, children: sortFolders(node.children) }));
}
// ANCHOR_END: sort_folders

// ANCHOR: build_nested_tree
export interface BuildOptions {
  /** Show folders the account isn't subscribed to (`imap.use_subscription` off). */
  showUnsubscribed?: boolean;
}

/**
 * The flat rows of `folders_tree` as a sorted tree. A folder whose parent
 * is missing (or hidden) sits at the top rather than vanishing. Unsubscribed
 * folders are left out unless asked for; a hidden folder's children go with it.
 */
export function buildNestedTree(
  rows: readonly FolderNodeDto[],
  accountId: number,
  options: BuildOptions = {},
): FolderTreeNode[] {
  const shown = rows.filter((row) => options.showUnsubscribed || row.subscribed || !row.selectable);
  const known = new Set(shown.map((row) => row.id));
  const byParent = new Map<number | null, FolderTreeNode[]>();
  for (const row of shown) {
    const parent = row.parent_id !== null && known.has(row.parent_id) ? row.parent_id : null;
    const siblings = byParent.get(parent) ?? [];
    siblings.push(nodeOf(row, accountId));
    byParent.set(parent, siblings);
  }
  const attach = (parent: number | null): FolderTreeNode[] =>
    sortFolders(byParent.get(parent) ?? []).map((node) => ({
      ...node,
      children: attach(node.id),
    }));
  return attach(null);
}
// ANCHOR_END: build_nested_tree

function nodeOf(row: FolderNodeDto, accountId: number): FolderTreeNode {
  return {
    id: row.id,
    account_id: accountId,
    parent_id: row.parent_id,
    name: row.name,
    flags: row.flags,
    total_count: row.total,
    unread_count: row.unread,
    selectable: row.selectable,
    subscribed: row.subscribed,
    remote_path: row.remote_path,
    sort_order: row.sort_order,
    children: [],
  };
}

export interface VisibleFolder {
  node: FolderTreeNode;
  depth: number;
  hasChildren: boolean;
  expanded: boolean;
}

/** The rows a tree shows: each folder, then its children unless it is collapsed. */
export function flattenVisible(
  nodes: readonly FolderTreeNode[],
  collapsed: ReadonlySet<number>,
  depth = 0,
): VisibleFolder[] {
  return nodes.flatMap((node) => {
    const hasChildren = node.children.length > 0;
    const open = hasChildren && !collapsed.has(node.id);
    const row: VisibleFolder = { node, depth, hasChildren, expanded: open };
    return open ? [row, ...flattenVisible(node.children, collapsed, depth + 1)] : [row];
  });
}

/** The folder with this id, anywhere under these roots. */
export function findFolder(
  nodes: readonly FolderTreeNode[],
  id: number | null,
): FolderTreeNode | null {
  for (const node of nodes) {
    if (node.id === id) return node;
    const found = findFolder(node.children, id);
    if (found) return found;
  }
  return null;
}

/** Where a new mail tab starts: the first account's Inbox, as in Thunderbird. */
export function firstInbox(roots: readonly FolderTreeNode[]): FolderTreeNode | null {
  const children = roots[0]?.children ?? [];
  return children.find((node) => hasFlag(node.flags, FolderFlag.Inbox)) ?? children[0] ?? null;
}
