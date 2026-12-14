import { describe, expect, it } from "vitest";

import { createCommandRegistry } from "@/shared/keyboard";

import { registerTabCommands } from "./tabs.commands";
import { createTabsStore } from "./tabs.store";
import { testRegistry } from "./tabs.test-registry";

function setup() {
  const store = createTabsStore(testRegistry());
  store.getState().open({ type: "mail", state: { folderId: 105, first: true } });
  for (const messageId of [1, 2, 3]) {
    store.getState().open({ type: "message", state: { messageId } }, { background: true });
  }
  const commands = createCommandRegistry();
  registerTabCommands(commands, store);
  const run = (id: string) => commands.run(id, { contexts: [] });
  const active = () =>
    store.getState().tabs.findIndex((tab) => tab.id === store.getState().activeId);
  return { store, run, active };
}

describe("tab commands", () => {
  it("tabs.next and tabs.previous move one tab, wrapping around", () => {
    const { run, active } = setup();
    run("tabs.previous");
    expect(active()).toBe(3);
    run("tabs.next");
    expect(active()).toBe(0);
    run("tabs.next");
    expect(active()).toBe(1);
  });

  it("tabs.select1…8 go to a position and tabs.selectLast to the end", () => {
    const { run, active } = setup();
    run("tabs.select3");
    expect(active()).toBe(2);
    run("tabs.select8");
    expect(active()).toBe(2);
    run("tabs.selectLast");
    expect(active()).toBe(3);
  });

  it("tabs.close closes the active tab, and tabs.undoClose brings it back", () => {
    const { store, run, active } = setup();
    expect(run("tabs.undoClose")).toBe(false);
    run("tabs.select2");
    run("tabs.close");
    expect(store.getState().tabs).toHaveLength(3);
    expect(run("tabs.undoClose")).toBe(true);
    expect(store.getState().tabs).toHaveLength(4);
    expect(active()).toBe(1);
  });

  it("tabs.close leaves the first mail tab open", () => {
    const { store, run } = setup();
    run("tabs.select1");
    run("tabs.close");
    expect(store.getState().tabs).toHaveLength(4);
  });
});
