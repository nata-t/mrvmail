import type { TabRegistry } from "./tab-registry";
import { canClose, switchTo } from "./tabs.logic";
import type { ClosedTab, TabsState } from "./tabs.types";

/** Ctrl+Shift+T remembers this many closed tabs (`recentlyClosedTabs`). */
export const MAX_RECENTLY_CLOSED = 10;

function remember(state: TabsState, registry: TabRegistry, index: number): ClosedTab[] {
  const tab = state.tabs[index];
  const saved = tab ? registry.get(tab.type)?.persist(tab.state) : null;
  if (!tab || saved === null || saved === undefined) return state.recentlyClosed;
  return [{ type: tab.type, state: saved, index }, ...state.recentlyClosed].slice(
    0,
    MAX_RECENTLY_CLOSED,
  );
}

// ANCHOR: close_tab
/**
 * Closes a tab unless its type says it can't close. If it was the active
 * tab, its opener comes back when the user hasn't switched since opening it;
 * otherwise the tab now at its place, or the one before when it was last
 * (tabmail.js `closeTab`). A closed tab is remembered for undo unless closed
 * with `noUndo` or its type doesn't save it.
 */
export function closeTab(
  state: TabsState,
  registry: TabRegistry,
  id: string,
  options: { noUndo?: boolean } = {},
): TabsState {
  const index = state.tabs.findIndex((tab) => tab.id === id);
  const tab = state.tabs[index];
  if (!tab || !canClose(registry, tab)) return state;
  const tabs = state.tabs.filter((other) => other.id !== id);
  const recentlyClosed =
    options.noUndo === true ? state.recentlyClosed : remember(state, registry, index);
  const base = { ...state, tabs, recentlyClosed, openerId: null };
  if (state.activeId !== id) return base;
  const opener = tabs.find((other) => other.id === state.openerId);
  const neighbour = tabs[Math.min(index, tabs.length - 1)];
  return { ...base, activeId: (opener ?? neighbour)?.id ?? null };
}
// ANCHOR_END: close_tab

/**
 * Brings back the newest closed tab at its old place (or the end) and
 * selects it. A saved state its type no longer accepts is dropped.
 */
export function undoCloseTab(state: TabsState, registry: TabRegistry): TabsState {
  const [entry, ...older] = state.recentlyClosed;
  if (!entry) return state;
  const restored = registry.get(entry.type)?.restore(entry.state);
  if (restored === null || restored === undefined) return { ...state, recentlyClosed: older };
  const tab = { id: `tab-${String(state.nextId)}`, type: entry.type, state: restored };
  const at = Math.min(entry.index, state.tabs.length);
  const tabs = [...state.tabs.slice(0, at), tab, ...state.tabs.slice(at)];
  const next = { ...state, tabs, recentlyClosed: older, nextId: state.nextId + 1 };
  return switchTo(next, tab.id);
}
