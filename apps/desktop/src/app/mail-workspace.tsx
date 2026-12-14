// design-ref: app-frame, sidebar, reader-split | composes three-pane.tsx, sidebar.tsx, folder-tree.tsx and message-pane.tsx; reader-split__selected__light__01 arrangement
import { useCallback, useState, type ReactNode } from "react";

import {
  findFolder,
  firstInbox,
  FoldersError,
  FoldersLoading,
  FolderTree,
  useFolderTree,
} from "@/features/folder-tree";
import { MessagePane } from "@/features/message-list";
import { Sidebar, type SidebarSectionData } from "@/features/sidebar";
import {
  defaultPaneLayout,
  firstMailTab,
  paneLayoutOf,
  ThreePane,
  type MailTabState,
} from "@/features/three-pane";
import { toCoreError, type FolderNode, type MessageRow } from "@/shared/core-client";

export interface MailWorkspaceProps {
  /** The reader for the selected message (3.4.5). */
  reader: (message: MessageRow | null) => ReactNode;
}

/**
 * The mail layout over the demo mailbox. It becomes the `mail` tab type in
 * 3.5.5: the state below moves into the tab store, and `updateTabState`
 * becomes the store's.
 */
export function MailWorkspace({ reader }: MailWorkspaceProps) {
  const folders = useFolderTree();
  const roots = folders.data ?? [];
  const [tab, setTab] = useState<MailTabState>(firstMailTab);
  const [message, setMessage] = useState<MessageRow | null>(null);
  const updateTabState = useCallback((patch: Partial<MailTabState>) => {
    setTab((current) => ({ ...current, ...patch }));
  }, []);
  const folder = findFolder(roots, tab.folderId) ?? firstInbox(roots);
  const selectFolder = useCallback(
    (picked: FolderNode) => {
      updateTabState({ folderId: picked.id, messageId: null });
      setMessage(null);
    },
    [updateTabState],
  );
  const selectMessage = useCallback(
    (picked: MessageRow) => {
      updateTabState({ messageId: picked.id });
      setMessage(picked);
    },
    [updateTabState],
  );
  const sections: SidebarSectionData[] = roots.map((account) => ({
    id: `account:${String(account.account_id)}`,
    title: account.name,
    content: (
      <FolderTree account={account} selectedId={folder?.id ?? null} onSelect={selectFolder} />
    ),
  }));
  return (
    <ThreePane
      layout={paneLayoutOf(tab, defaultPaneLayout.mode)}
      sidebar={sidebarFor(folders, sections)}
      list={<MessagePane folder={folder} selectedId={tab.messageId} onSelect={selectMessage} />}
      reader={reader(message)}
    />
  );
}

/** The sidebar, or what to show while the folders load or after they fail. */
function sidebarFor(folders: ReturnType<typeof useFolderTree>, sections: SidebarSectionData[]) {
  if (folders.isPending) return <FoldersLoading />;
  if (folders.isError) {
    const retry = () => {
      void folders.refetch();
    };
    return <FoldersError message={toCoreError(folders.error).message} onRetry={retry} />;
  }
  return <Sidebar sections={sections} />;
}
