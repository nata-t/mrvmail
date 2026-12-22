import { useTabsStore } from "@/features/tabs";

import { accountSetupTabType } from "./account-setup-tab.definition";

/** Opens the Add Account tab, or switches to it: there is one at most. */
export function openAccountSetup(store: typeof useTabsStore = useTabsStore): void {
  const open = store.getState().tabs.find((tab) => tab.type === accountSetupTabType.type);
  if (open) {
    store.getState().switchTo(open.id);
    return;
  }
  store.getState().open({ type: accountSetupTabType.type, state: {} });
}

/** "Open inbox" after success: closes the Add Account tab and shows the first tab. */
export function closeAccountSetup(store: typeof useTabsStore = useTabsStore): void {
  const open = store.getState().tabs.find((tab) => tab.type === accountSetupTabType.type);
  if (open) store.getState().close(open.id, { noUndo: true });
  const first = store.getState().tabs[0];
  if (first) store.getState().switchTo(first.id);
}
