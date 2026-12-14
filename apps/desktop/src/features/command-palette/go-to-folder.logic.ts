import type { TabsStore } from "@/features/tabs";
import type { FolderNode } from "@/shared/core-client";

/**
 * Shows a folder in the active mail tab, or in the first mail tab when
 * another kind of tab is active, and switches to that tab.
 */
export function goToFolder(state: TabsStore, mailType: string, folder: FolderNode): void {
  const active = state.tabs.find((tab) => tab.id === state.activeId && tab.type === mailType);
  const target = active ?? state.tabs.find((tab) => tab.type === mailType);
  if (!target) return;
  state.switchTo(target.id);
  state.updateTabState(target.id, {
    folderId: folder.id,
    folderName: folder.name,
    messageId: null,
  });
}
