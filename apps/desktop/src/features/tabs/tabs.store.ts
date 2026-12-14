import { create } from "zustand";

import { tabRegistry, type TabRegistry } from "./tab-registry";
import { closeTab, undoCloseTab } from "./tabs-close.logic";
import { moveTab, openTab, switchTo, updateTabState, type OpenOptions } from "./tabs.logic";
import { emptyTabs, type TabsState } from "./tabs.types";

export interface TabsActions {
  open: (request: { type: string; state: unknown }, options?: OpenOptions) => void;
  close: (id: string, options?: { noUndo?: boolean }) => void;
  undoClose: () => void;
  move: (id: string, toIndex: number) => void;
  switchTo: (id: string) => void;
  updateTabState: (id: string, patch: object) => void;
  /** Replaces everything, as session restore does (3.5.6). */
  replace: (state: TabsState) => void;
}

export type TabsStore = TabsState & TabsActions;

// ANCHOR: tabs_store
/** The open tabs. Every action is one pure function from tabs.logic. */
export function createTabsStore(registry: TabRegistry = tabRegistry) {
  return create<TabsStore>()((set) => ({
    ...emptyTabs,
    open: (request, options) => {
      set((state) => openTab(state, registry, request, options));
    },
    close: (id, options) => {
      set((state) => closeTab(state, registry, id, options));
    },
    undoClose: () => {
      set((state) => undoCloseTab(state, registry));
    },
    move: (id, toIndex) => {
      set((state) => moveTab(state, registry, id, toIndex));
    },
    switchTo: (id) => {
      set((state) => switchTo(state, id));
    },
    updateTabState: (id, patch) => {
      set((state) => updateTabState(state, id, patch));
    },
    replace: (next) => {
      set(next);
    },
  }));
}
// ANCHOR_END: tabs_store

/** The app's tabs. */
export const useTabsStore = createTabsStore();
