// design-ref: app-frame, sidebar, reader-split | composes three-pane.tsx, sidebar.tsx, folder-tree.tsx, message-pane.tsx and reader.tsx; reader-split__selected__light__01 arrangement
import { useCallback, useEffect, useState } from "react";

import { useAccounts } from "@/features/account-setup";

import {
  findFolder,
  firstInbox,
  FoldersError,
  FoldersLoading,
  FolderTree,
  useFolderTree,
} from "@/features/folder-tree";
import { MessagePane, type MessageOpener } from "@/features/message-list";
import { messageTabType, Reader } from "@/features/reader";
import { AccountMenu, Sidebar, type SidebarSectionData } from "@/features/sidebar";
import { useTabsStore, type TabRenderProps } from "@/features/tabs";
import { toCoreError, useTransport, type FolderNode, type MessageRow } from "@/shared/core-client";
import { toast } from "@/shared/design-system";

import { defaultPaneLayout, paneLayoutOf } from "../three-pane.logic";
import { ThreePane } from "../three-pane";
import type { MailTabState } from "../three-pane.types";

// ANCHOR: mail_tab
/** A mail tab: sidebar, the folder's messages and the reader, kept in the tab's state. */
export function MailTab({ state, updateState, active }: TabRenderProps<MailTabState>) {
  const folders = useFolderTree();
  const accounts = useAccounts();
  const transport = useTransport();
  const roots = folders.data ?? [];
  const [message, setMessage] = useState<MessageRow | null>(null);
  const folder = findFolder(roots, state.folderId) ?? firstInbox(roots);
  // A new tab shows the first Inbox; record it, so the tab is titled after it.
  useEffect(() => {
    if (state.folderId === null && folder) {
      updateState({ folderId: folder.id, folderName: folder.name });
    }
  }, [state.folderId, folder, updateState]);
  const selectFolder = useCallback(
    (picked: FolderNode) => {
      updateState({ folderId: picked.id, folderName: picked.name, messageId: null });
      setMessage(null);
    },
    [updateState],
  );
  const selectMessage = useCallback(
    (picked: MessageRow) => {
      updateState({ messageId: picked.id });
      setMessage(picked);
    },
    [updateState],
  );
  const openMessage = useCallback<MessageOpener>(
    (picked, { background, conversation, window }) => {
      if (window) {
        transport.openReaderWindow(picked.id).catch((error: unknown) => {
          toast(toCoreError(error).message);
        });
        return;
      }
      const state = { message: picked, conversation: conversation ?? false };
      useTabsStore.getState().open({ type: messageTabType.type, state }, { background });
    },
    [transport],
  );
  const sections: SidebarSectionData[] = roots.map((account) => {
    const summary = accounts.data?.find((a) => a.id === account.account_id);
    return {
      id: `account:${String(account.account_id)}`,
      title: account.name,
      actions: summary && summary.kind !== "local" ? <AccountMenu account={summary} /> : undefined,
      content: (
        <FolderTree account={account} selectedId={folder?.id ?? null} onSelect={selectFolder} />
      ),
    };
  });
  return (
    <ThreePane
      layout={paneLayoutOf(state, defaultPaneLayout.mode)}
      sidebar={sidebarFor(folders, sections)}
      list={
        <MessagePane
          folder={folder}
          selectedId={state.messageId}
          onSelect={selectMessage}
          onOpen={openMessage}
          active={active}
        />
      }
      reader={<Reader message={message?.id === state.messageId ? message : null} />}
    />
  );
}
// ANCHOR_END: mail_tab

/** The sidebar, or what to show while the folders load or after they fail. */
function sidebarFor(folders: ReturnType<typeof useFolderTree>, sections: SidebarSectionData[]) {
  if (folders.isPending) return <FoldersLoading />;
  if (folders.isError) {
    const retry = () => {
      folders.refetch();
    };
    return <FoldersError message={toCoreError(folders.error).message} onRetry={retry} />;
  }
  return <Sidebar sections={sections} />;
}
