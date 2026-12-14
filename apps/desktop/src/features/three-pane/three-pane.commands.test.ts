import { describe, expect, it } from "vitest";

import { createTabRegistry, createTabsStore, type TabsStore } from "@/features/tabs";
import { createCommandRegistry } from "@/shared/keyboard";

import { mailTabType } from "./mail-tab/mail-tab.definition";
import { registerLayoutCommands } from "./three-pane.commands";
import { firstMailTab } from "./three-pane.logic";

function setup() {
  const registry = createTabRegistry();
  registry.register(mailTabType);
  registry.register({ ...mailTabType, type: "message", isDefault: false });
  const store = createTabsStore(registry);
  store.getState().open({ type: "mail", state: firstMailTab });
  const commands = createCommandRegistry();
  registerLayoutCommands(commands, store);
  const mail = (state: TabsStore) => state.tabs[0]?.state as typeof firstMailTab;
  return { store, commands, mail };
}

describe("layout commands", () => {
  it("layout.toggleReader hides and shows the active mail tab's reader", () => {
    const { store, commands, mail } = setup();
    commands.run("layout.toggleReader", { contexts: ["mail"] });
    expect(mail(store.getState()).readerVisible).toBe(false);
    commands.run("layout.toggleReader", { contexts: ["mail"] });
    expect(mail(store.getState()).readerVisible).toBe(true);
  });

  it("layout.toggleSidebar hides the sidebar", () => {
    const { store, commands, mail } = setup();
    commands.run("layout.toggleSidebar", { contexts: ["mail"] });
    expect(mail(store.getState()).sidebarVisible).toBe(false);
  });

  it("is disabled when the active tab isn't a mail tab", () => {
    const { store, commands } = setup();
    store.getState().open({ type: "message", state: firstMailTab });
    expect(commands.run("layout.toggleReader", { contexts: ["message"] })).toBe(false);
  });
});
