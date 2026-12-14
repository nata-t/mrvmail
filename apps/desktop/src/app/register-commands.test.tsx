import { act, render } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { emptyTabs, useTabsStore } from "@/features/tabs";
import { ThemeProvider } from "@/shared/design-system";
import { createCommandRegistry, DEFAULT_KEYMAP } from "@/shared/keyboard";

import { registerAppCommands, ThemeCommands } from "./register-commands";
import { registerAppTabTypes } from "./tab-types";

/** Bound in the keymap, registered by the steps that build them. */
const LATER = new Set(["palette.open", "shortcuts.show", "settings.open"]);

registerAppTabTypes(undefined, true);

function setup(dev = true) {
  const commands = createCommandRegistry();
  registerAppCommands(commands, dev);
  const run = (id: string) => {
    let ran = false;
    act(() => {
      ran = commands.run(id, { contexts: [] });
    });
    return ran;
  };
  return { commands, run };
}

const openTypes = () => useTabsStore.getState().tabs.map((tab) => tab.type);

beforeEach(() => {
  useTabsStore.getState().replace(emptyTabs);
});

describe("app commands", () => {
  it("registers a command for every key in the default keymap", () => {
    const { commands } = setup();
    const missing = DEFAULT_KEYMAP.map((entry) => entry.commandId).filter(
      (id) => commands.get(id) === undefined && !LATER.has(id),
    );
    expect(missing).toEqual([]);
  });

  it("compose.new and search.open open their tabs", () => {
    const { run } = setup();
    run("compose.new");
    run("search.open");
    expect(openTypes()).toEqual(["compose", "search"]);
  });

  it("dev.openDesignPreview opens one preview tab, in dev builds only", () => {
    const { run } = setup();
    run("dev.openDesignPreview");
    run("dev.openDesignPreview");
    expect(openTypes()).toEqual(["design-preview"]);
    expect(setup(false).commands.get("dev.openDesignPreview")).toBeUndefined();
  });

  it("theme.toggle switches between light and dark", () => {
    const { run } = setup();
    render(
      <ThemeProvider initial={{ theme: "light" }}>
        <ThemeCommands />
      </ThemeProvider>,
    );
    run("theme.toggle");
    expect(document.documentElement).toHaveAttribute("data-theme", "dark");
    run("theme.toggle");
    expect(document.documentElement).toHaveAttribute("data-theme", "light");
  });
});
