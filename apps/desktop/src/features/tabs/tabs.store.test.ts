import { describe, expect, it } from "vitest";

import { createTabsStore } from "./tabs.store";
import { testRegistry } from "./tabs.test-registry";

describe("tabs store", () => {
  it("runs the tab logic: open, close, undo", () => {
    const store = createTabsStore(testRegistry());
    const { open } = store.getState();
    open({ type: "mail", state: { folderId: 105, first: true } });
    open({ type: "message", state: { messageId: 7 } });
    const message = store.getState().activeId ?? "";
    store.getState().close(message);
    expect(store.getState().tabs).toHaveLength(1);
    store.getState().undoClose();
    expect(store.getState().tabs.map((tab) => tab.type)).toEqual(["mail", "message"]);
    expect(store.getState().tabs[1]?.state).toEqual({ messageId: 7 });
  });

  it("keeps its actions after a replace", () => {
    const store = createTabsStore(testRegistry());
    store
      .getState()
      .replace({ tabs: [], activeId: null, openerId: null, recentlyClosed: [], nextId: 5 });
    store.getState().open({ type: "message", state: { messageId: 1 } });
    expect(store.getState().tabs[0]?.id).toBe("tab-5");
  });
});
