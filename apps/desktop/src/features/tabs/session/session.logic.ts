import { z } from "zod";

import type { TabRegistry } from "../tab-registry";
import { emptyTabs, type Tab, type TabsState } from "../tabs.types";

/** `ui.tabs`: the shape of Thunderbird's `persistTabs`. */
const savedSession = z.object({
  rev: z.literal(1),
  /** Index into `tabs` below (not into the open tabs: unsaved tabs are left out). */
  selectedIndex: z.number().int().nullable(),
  tabs: z.array(z.object({ type: z.string(), state: z.unknown() })),
});

export type SavedSession = z.infer<typeof savedSession>;

/** The tab every window starts with: the first mail tab. */
export interface FirstTab {
  type: string;
  state: unknown;
}

// ANCHOR: persist_tabs
/** What to save for the open tabs: each tab its type agrees to save. */
export function persistTabs(state: TabsState, registry: TabRegistry): SavedSession {
  const tabs: SavedSession["tabs"] = [];
  let selectedIndex: number | null = null;
  for (const tab of state.tabs) {
    const saved = registry.get(tab.type)?.persist(tab.state);
    if (saved === null || saved === undefined) continue;
    if (tab.id === state.activeId) selectedIndex = tabs.length;
    tabs.push({ type: tab.type, state: saved });
  }
  return { rev: 1, selectedIndex, tabs };
}
// ANCHOR_END: persist_tabs

function restoredEntries(saved: SavedSession, registry: TabRegistry) {
  return saved.tabs.flatMap((entry, index) => {
    const state = registry.get(entry.type)?.restore(entry.state);
    return state === null || state === undefined ? [] : [{ type: entry.type, state, index }];
  });
}

// ANCHOR: restore_tabs
/**
 * Tabs from a saved session. Entries of unknown types, or whose type rejects
 * the saved state, are skipped. The window always starts with the first mail
 * tab; anything unreadable gives just that tab, never an error
 * (`test_bad_session_file_simple`).
 */
export function restoreTabs(raw: unknown, registry: TabRegistry, first: FirstTab): TabsState {
  const parsed = savedSession.safeParse(raw);
  const entries = parsed.success ? restoredEntries(parsed.data, registry) : [];
  const head = entries[0];
  const startsWithFirst =
    head?.type === first.type && registry.get(head.type)?.canClose(head.state) === false;
  const all = startsWithFirst ? entries : [{ ...first, index: -1 }, ...entries];
  const tabs: Tab[] = all.map((entry, i) => ({
    id: `tab-${String(i + 1)}`,
    type: entry.type,
    state: entry.state,
  }));
  const selected = parsed.success
    ? all.findIndex((entry) => entry.index === parsed.data.selectedIndex)
    : -1;
  return {
    ...emptyTabs,
    tabs,
    activeId: tabs[Math.max(selected, 0)]?.id ?? null,
    nextId: tabs.length + 1,
  };
}
// ANCHOR_END: restore_tabs
