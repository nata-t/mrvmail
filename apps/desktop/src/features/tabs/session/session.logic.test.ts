import { describe, expect, it } from "vitest";

import { closeTab } from "../tabs-close.logic";
import { openTab, switchTo } from "../tabs.logic";
import { testRegistry } from "../tabs.test-registry";
import { emptyTabs } from "../tabs.types";
import { persistTabs, restoreTabs } from "./session.logic";

const registry = testRegistry();
const first = { type: "mail", state: { folderId: 105, first: true } };

function session() {
  let state = openTab(emptyTabs, registry, first);
  state = openTab(state, registry, { type: "message", state: { messageId: 7 } });
  state = openTab(state, registry, { type: "scratch", state: {} }, { background: true });
  state = openTab(
    state,
    registry,
    { type: "settings", state: { pageId: "about" } },
    { background: true },
  );
  return state; // [Mail, m7 (active), Scratch, Settings]
}

const summary = (state: ReturnType<typeof restoreTabs>) => ({
  tabs: state.tabs.map((tab) => [tab.type, tab.state]),
  active: state.tabs.findIndex((tab) => tab.id === state.activeId),
});

describe("persistTabs", () => {
  it("saves each tab its type agrees to save, with the selected index into that list", () => {
    const saved = persistTabs(switchTo(session(), "tab-4"), registry);
    expect(saved).toEqual({
      rev: 1,
      selectedIndex: 2,
      tabs: [
        { type: "mail", state: first.state },
        { type: "message", state: { messageId: 7 } },
        { type: "settings", state: { pageId: "about" } },
      ],
    });
  });
});

describe("restoreTabs", () => {
  it("round-trips the tabs, their order and the selected tab", () => {
    const restored = restoreTabs(persistTabs(session(), registry), registry, first);
    expect(summary(restored)).toEqual({
      tabs: [
        ["mail", first.state],
        ["message", { messageId: 7 }],
        ["settings", { pageId: "about" }],
      ],
      active: 1,
    });
    expect(restored.nextId).toBe(4);
  });

  it("skips unknown types and states their type rejects, keeping the selection on its tab", () => {
    const raw = {
      rev: 1,
      selectedIndex: 3,
      tabs: [
        first,
        { type: "calendar", state: {} },
        { type: "message", state: { messageId: "x" } },
        { type: "message", state: { messageId: 9 } },
      ],
    };
    expect(summary(restoreTabs(raw, registry, first))).toEqual({
      tabs: [
        ["mail", first.state],
        ["message", { messageId: 9 }],
      ],
      active: 1,
    });
  });

  it("starts with the first mail tab even when the session lost it", () => {
    const raw = { rev: 1, selectedIndex: 0, tabs: [{ type: "message", state: { messageId: 1 } }] };
    const restored = restoreTabs(raw, registry, first);
    expect(summary(restored).tabs.map(([type]) => type)).toEqual(["mail", "message"]);
    expect(summary(restored).active).toBe(1);
  });

  it.each([
    ["BAD SESSION FILE"],
    [null],
    [undefined],
    [{ rev: 2, tabs: [] }],
    [{ rev: 1, tabs: "x" }],
  ])("falls back to the first tab alone for %j", (raw) => {
    expect(summary(restoreTabs(raw, registry, first))).toEqual({
      tabs: [["mail", first.state]],
      active: 0,
    });
  });

  it("selects the first tab when the selected one wasn't saved", () => {
    let state = session();
    state = closeTab(state, registry, "tab-2");
    state = switchTo(state, "tab-3"); // Scratch: never saved
    expect(summary(restoreTabs(persistTabs(state, registry), registry, first)).active).toBe(0);
  });
});
