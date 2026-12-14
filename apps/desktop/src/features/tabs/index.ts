export { TabBar, type TabBarProps } from "./tab-bar/tab-bar";
export { TabHost, type TabHostProps } from "./tab-host/tab-host";
export {
  createTabRegistry,
  registerTabType,
  restoreWith,
  tabRegistry,
  type AnyTabType,
  type TabRegistry,
  type TabRenderProps,
  type TabTypeDefinition,
} from "./tab-registry";
export { closeTab, MAX_RECENTLY_CLOSED, undoCloseTab } from "./tabs-close.logic";
export {
  canClose,
  moveTab,
  openTab,
  switchTo,
  updateTabState,
  type OpenOptions,
} from "./tabs.logic";
export { createTabsStore, useTabsStore, type TabsActions, type TabsStore } from "./tabs.store";
export { emptyTabs, type ClosedTab, type Tab, type TabsState } from "./tabs.types";
