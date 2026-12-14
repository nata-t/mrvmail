import { describe, expect, it } from "vitest";

import { closeTab, MAX_RECENTLY_CLOSED, undoCloseTab } from "./tabs-close.logic";
import { moveTab, openTab, switchTo, updateTabState } from "./tabs.logic";
import { testRegistry } from "./tabs.test-registry";
import { emptyTabs, type TabsState } from "./tabs.types";

const registry = testRegistry();
const mail = { type: "mail", state: { folderId: 105, first: true } };
const message = (messageId: number) => ({ type: "message", state: { messageId } });

/** Tab 0 is the first mail tab; then `count` message tabs opened in the background. */
function withTabs(count: number): TabsState {
  let state = openTab(emptyTabs, registry, mail);
  for (let i = 0; i < count; i += 1)
    state = openTab(state, registry, message(i), { background: true });
  return state;
}

const idAt = (state: TabsState, index: number) => state.tabs[index]?.id ?? "missing";
const titles = (state: TabsState) =>
  state.tabs.map((tab) => registry.get(tab.type)?.title(tab.state));
const active = (state: TabsState) =>
  titles(state)[state.tabs.findIndex((tab) => tab.id === state.activeId)];

describe("browser_closing.js", () => {
  it("returns to the opener when you close a tab you just opened", () => {
    let state = openTab(withTabs(0), registry, message(1)); // tab 1, from tab 0
    state = switchTo(state, idAt(state, 0));
    state = openTab(state, registry, message(2)); // tab 2, from tab 0
    state = closeTab(state, registry, idAt(state, 2));
    expect(active(state)).toBe("Mail");
  });

  it("goes to the neighbour, not the opener, once you switched tabs", () => {
    let state = openTab(withTabs(0), registry, message(1));
    state = switchTo(state, idAt(state, 0));
    state = openTab(state, registry, message(2));
    state = switchTo(state, idAt(state, 1));
    state = switchTo(state, idAt(state, 2));
    state = closeTab(state, registry, idAt(state, 2));
    expect(active(state)).toBe("m1");
  });

  it("test_close_selected_tab_methods: right neighbour, or left for the last tab", () => {
    let state = switchTo(withTabs(4), "tab-5"); // [Mail, m0, m1, m2, m3], m3 selected
    state = closeTab(state, registry, "tab-5");
    expect(active(state)).toBe("m2");
    state = switchTo(state, idAt(state, 2)); // m1
    state = closeTab(state, registry, idAt(state, 2));
    expect(active(state)).toBe("m2");
    expect(titles(state)).toEqual(["Mail", "m0", "m2"]);
  });

  it("test_close_unselected_tab_methods: closing another tab keeps the selection", () => {
    let state = withTabs(3);
    state = closeTab(state, registry, idAt(state, 3));
    state = closeTab(state, registry, idAt(state, 1));
    expect(active(state)).toBe("Mail");
    expect(state.tabs).toHaveLength(2);
  });

  it("never closes the first mail tab", () => {
    const state = withTabs(1);
    expect(closeTab(state, registry, idAt(state, 0))).toBe(state);
  });
});

describe("browser_dragndrop.js", () => {
  it("test_tab_undo: brings tabs back at their place, skipping noUndo closes", () => {
    let state = switchTo(withTabs(5), "tab-3"); // [Mail, m0..m4], m1 selected
    state = closeTab(state, registry, idAt(state, 2)); // m1, undoable
    state = closeTab(state, registry, idAt(state, 2), { noUndo: true }); // m2
    state = closeTab(state, registry, idAt(state, 2)); // m3
    expect(titles(state)).toEqual(["Mail", "m0", "m4"]);
    state = undoCloseTab(state, registry);
    expect(titles(state)).toEqual(["Mail", "m0", "m3", "m4"]);
    expect(active(state)).toBe("m3");
    state = undoCloseTab(state, registry);
    expect(titles(state)).toEqual(["Mail", "m0", "m1", "m3", "m4"]);
    expect(active(state)).toBe("m1");
    expect(undoCloseTab(state, registry)).toBe(state);
  });

  it("test_tab_recentlyClosed: remembers the newest ten", () => {
    let state = withTabs(14);
    for (let i = 0; i < 14; i += 1) state = closeTab(state, registry, idAt(state, 1));
    expect(state.recentlyClosed).toHaveLength(MAX_RECENTLY_CLOSED);
    expect(state.recentlyClosed[0]?.state).toEqual({ messageId: 13 });
    expect(state.recentlyClosed.at(-1)?.state).toEqual({ messageId: 4 });
  });

  it("test_tab_reorder_tabbar: moves a tab, but never in front of the first mail tab", () => {
    let state = withTabs(4); // [Mail, m0, m1, m2, m3]
    state = moveTab(state, registry, idAt(state, 1), 3);
    expect(titles(state)).toEqual(["Mail", "m1", "m2", "m0", "m3"]);
    state = moveTab(state, registry, idAt(state, 3), 0);
    expect(titles(state)[0]).toBe("Mail");
    expect(moveTab(state, registry, idAt(state, 0), 2)).toBe(state);
  });
});

describe("opening tabs", () => {
  it("switches to the open tab when maxTabs is reached", () => {
    let state = openTab(withTabs(1), registry, { type: "settings", state: { pageId: "general" } });
    const settings = state.activeId;
    state = switchTo(state, idAt(state, 0));
    state = openTab(state, registry, { type: "settings", state: { pageId: "about" } });
    expect(state.tabs.filter((tab) => tab.type === "settings")).toHaveLength(1);
    expect(state.activeId).toBe(settings);
  });

  it("keeps the active tab for a background open, and ignores unknown types", () => {
    const state = openTab(withTabs(0), registry, message(1), { background: true });
    expect(active(state)).toBe("Mail");
    expect(openTab(state, registry, { type: "calendar", state: {} })).toBe(state);
  });

  it("does not remember tabs whose type doesn't save them", () => {
    let state = openTab(withTabs(0), registry, { type: "scratch", state: {} });
    state = closeTab(state, registry, state.activeId ?? "");
    expect(state.recentlyClosed).toEqual([]);
  });

  it("merges a patch into a tab's state", () => {
    const state = updateTabState(withTabs(0), "tab-1", { folderId: 106 });
    expect(state.tabs[0]?.state).toEqual({ folderId: 106, first: true });
  });
});
