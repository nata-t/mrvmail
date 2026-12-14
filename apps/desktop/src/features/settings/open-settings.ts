import { useTabsStore } from "@/features/tabs";

import type { SettingsPageId } from "./settings-pages";
import { settingsTabType } from "./settings-tab.definition";

/** Opens the settings tab, or switches to it, on `pageId` when given. */
export function openSettings(
  pageId?: SettingsPageId,
  store: typeof useTabsStore = useTabsStore,
): void {
  const open = store.getState().tabs.find((tab) => tab.type === settingsTabType.type);
  if (!open) {
    store.getState().open({ type: settingsTabType.type, state: { pageId: pageId ?? "general" } });
    return;
  }
  store.getState().switchTo(open.id);
  if (pageId) store.getState().updateTabState(open.id, { pageId });
}
