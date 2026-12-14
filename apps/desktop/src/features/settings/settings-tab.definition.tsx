// design-ref: settings-modal | the settings tab type: renders settings.tsx; U1 "settings" icon for its tab
import { z } from "zod";

import { restoreWith, type TabTypeDefinition } from "@/features/tabs";

import { AppearancePage } from "./appearance/appearance-page";
import { SETTINGS_PAGE_IDS, type SettingsPageId } from "./settings-pages";
import { SettingsView } from "./settings";

export interface SettingsTabState {
  pageId: SettingsPageId;
}

// ANCHOR: settings_tab_type
/** The settings tab: one at most, remembering its page. */
export const settingsTabType: TabTypeDefinition<SettingsTabState> = {
  type: "settings",
  maxTabs: 1,
  canClose: () => true,
  title: () => "Settings",
  icon: "settings",
  render: ({ state, updateState }) => (
    <SettingsView
      pageId={state.pageId}
      onPageChange={(pageId) => {
        updateState({ pageId });
      }}
      pages={{ appearance: <AppearancePage /> }}
    />
  ),
  persist: (state) => state,
  restore: restoreWith(z.object({ pageId: z.enum(SETTINGS_PAGE_IDS) })),
};
// ANCHOR_END: settings_tab_type
