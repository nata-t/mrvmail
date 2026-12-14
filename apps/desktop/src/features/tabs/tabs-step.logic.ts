import type { TabsState } from "./tabs.types";

/** The tab `delta` places from the active one, wrapping around (Ctrl+Tab). */
export function stepTab(state: TabsState, delta: number): string | null {
  const count = state.tabs.length;
  if (count === 0) return null;
  const index = state.tabs.findIndex((tab) => tab.id === state.activeId);
  return state.tabs[(((index + delta) % count) + count) % count]?.id ?? null;
}

/** The tab at `index`; a negative index counts from the end (`selectTabByIndex`). */
export function tabAt(state: TabsState, index: number): string | null {
  return state.tabs[index < 0 ? state.tabs.length + index : index]?.id ?? null;
}
