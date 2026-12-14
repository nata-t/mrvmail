import type { TabRegistry } from "./tab-registry";
import type { Tab, TabsState } from "./tabs.types";

export interface OpenOptions {
  /** Open without switching to it (Ctrl+Enter, Ctrl+click). */
  background?: boolean;
}

function newTab(state: TabsState, type: string, tabState: unknown): [Tab, TabsState] {
  const tab = { id: `tab-${String(state.nextId)}`, type, state: tabState };
  return [tab, { ...state, nextId: state.nextId + 1 }];
}

// ANCHOR: open_tab
/**
 * Adds a tab at the end. The active tab becomes its opener, even for a
 * background open. When the type's `maxTabs` is reached, switches to the
 * first tab of that type instead (tabmail.js `openTab`).
 */
export function openTab(
  state: TabsState,
  registry: TabRegistry,
  request: { type: string; state: unknown },
  options: OpenOptions = {},
): TabsState {
  const def = registry.get(request.type);
  if (!def) return state;
  const sameType = state.tabs.filter((tab) => tab.type === request.type);
  if (def.maxTabs !== undefined && sameType.length >= def.maxTabs) {
    return sameType[0] ? switchTo(state, sameType[0].id) : state;
  }
  const [tab, next] = newTab(state, request.type, request.state);
  return {
    ...next,
    tabs: [...state.tabs, tab],
    openerId: state.activeId,
    activeId: options.background === true && state.activeId !== null ? state.activeId : tab.id,
  };
}
// ANCHOR_END: open_tab

/** Any real switch forgets the opener (tabmail.js `updateCurrentTab`). */
export function switchTo(state: TabsState, id: string): TabsState {
  if (id === state.activeId || !state.tabs.some((tab) => tab.id === id)) return state;
  return { ...state, activeId: id, openerId: null };
}

/**
 * Moves a tab to `toIndex` in the final order. Tabs that can't close (the
 * first mail tab) stay where they are, and nothing moves in front of them.
 */
export function moveTab(
  state: TabsState,
  registry: TabRegistry,
  id: string,
  toIndex: number,
): TabsState {
  const from = state.tabs.findIndex((tab) => tab.id === id);
  const moving = state.tabs[from];
  if (!moving || !canClose(registry, moving)) return state;
  const pinned = state.tabs.findIndex((tab) => canClose(registry, tab));
  const rest = state.tabs.filter((tab) => tab.id !== id);
  const target = Math.min(Math.max(toIndex, pinned === -1 ? 0 : pinned), rest.length);
  if (target === from) return state;
  return { ...state, tabs: [...rest.slice(0, target), moving, ...rest.slice(target)] };
}

/** Merges `patch` into a tab's state. */
export function updateTabState(state: TabsState, id: string, patch: object): TabsState {
  return {
    ...state,
    tabs: state.tabs.map((tab) =>
      tab.id === id ? { ...tab, state: { ...(tab.state as object), ...patch } } : tab,
    ),
  };
}

export function canClose(registry: TabRegistry, tab: Tab): boolean {
  return registry.get(tab.type)?.canClose(tab.state) ?? true;
}
