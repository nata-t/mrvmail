import type { FolderNode } from "@/shared/core-client";
import type { IconName } from "@/shared/design-system";

/** Each command group's icon: commands don't carry their own (U1 Notion Icons). */
const GROUP_ICONS: Record<string, IconName> = {
  Tabs: "views",
  Layout: "sidebar",
  Messages: "mail",
  Compose: "compose",
  Search: "search",
  View: "eye",
  Developer: "settings",
};

export function groupIcon(group: string): IconName {
  return GROUP_ICONS[group] ?? "list";
}

export interface FolderItem {
  folder: FolderNode;
  /** "Archives — Work": the folder and its account, shown and searched. */
  label: string;
}

/** Every folder of every account, for "Go to folder". */
export function folderItems(roots: readonly FolderNode[]): FolderItem[] {
  const walk = (nodes: readonly FolderNode[], account: string): FolderItem[] =>
    nodes.flatMap((folder) => [
      { folder, label: `${folder.name} — ${account}` },
      ...walk(folder.children, account),
    ]);
  return roots.flatMap((root) => walk(root.children, root.name));
}

/** Groups commands by their `group`, keeping the order they were registered in. */
export function byGroup<T extends { group: string }>(items: readonly T[]): [string, T[]][] {
  const groups = new Map<string, T[]>();
  for (const item of items) groups.set(item.group, [...(groups.get(item.group) ?? []), item]);
  return [...groups.entries()];
}
