// design-ref: app-frame, sidebar, reader-split | composes three-pane.tsx, sidebar.tsx and folder-tree.tsx; reader-split__selected__light__01 arrangement
import { useState, type ReactNode } from "react";

import { FolderTree, useFolderTree } from "@/features/folder-tree";
import { Sidebar, type SidebarSectionData } from "@/features/sidebar";
import { defaultPaneLayout, ThreePane } from "@/features/three-pane";
import type { FolderNode } from "@/shared/core-client";

/**
 * The mail layout over the demo mailbox. It becomes the `mail` tab type in
 * 3.5.5, where the selected folder moves into the tab's state (3.3.4).
 */
export function MailWorkspace({ list, reader }: { list: ReactNode; reader: ReactNode }) {
  const folders = useFolderTree();
  const [selected, setSelected] = useState<FolderNode | null>(null);
  const sections: SidebarSectionData[] = (folders.data ?? []).map((account) => ({
    id: `account:${String(account.account_id)}`,
    title: account.name,
    content: (
      <FolderTree account={account} selectedId={selected?.id ?? null} onSelect={setSelected} />
    ),
  }));
  return (
    <ThreePane
      layout={defaultPaneLayout}
      sidebar={<Sidebar sections={sections} />}
      list={list}
      reader={reader}
    />
  );
}
