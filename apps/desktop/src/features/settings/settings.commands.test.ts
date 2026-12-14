import { beforeEach, describe, expect, it } from "vitest";

import { emptyTabs, tabRegistry, useTabsStore } from "@/features/tabs";
import { createCommandRegistry, createShortcutRegistry } from "@/shared/keyboard";

import { registerSettingsCommands } from "./settings.commands";
import { settingsTabType } from "./settings-tab.definition";

tabRegistry.register(settingsTabType);

beforeEach(() => {
  useTabsStore.getState().replace(emptyTabs);
});

describe("settings.open", () => {
  it("is bound to Ctrl+, and opens the settings tab on General", () => {
    const commands = createCommandRegistry();
    registerSettingsCommands(commands);
    expect(createShortcutRegistry().hintsFor("settings.open")).toEqual(["Ctrl ,"]);
    expect(commands.run("settings.open", { contexts: [] })).toBe(true);
    const { tabs, activeId } = useTabsStore.getState();
    expect(tabs).toHaveLength(1);
    expect(tabs[0]).toMatchObject({ type: "settings", state: { pageId: "general" } });
    expect(activeId).toBe(tabs[0]?.id);
  });
});
