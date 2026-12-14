import { describe, expect, it } from "vitest";

import { createCommandRegistry } from "./command-registry";
import { DEFAULT_KEYMAP } from "./default-keymap";
import { createShortcutRegistry } from "./shortcut-registry";
import { ShortcutConflictError } from "./shortcut.types";

describe("default keymap", () => {
  it("has no conflicts", () => {
    expect(() => {
      createShortcutRegistry().assertNoConflicts();
    }).not.toThrow();
  });

  it("binds Thunderbird's keys", () => {
    const registry = createShortcutRegistry();
    expect(registry.hintsFor("tabs.close")).toEqual(["Ctrl W", "Ctrl F4"]);
    expect(registry.hintsFor("tabs.select8")).toEqual(["Alt 8"]);
    expect(registry.hintsFor("tabs.selectLast")).toEqual(["Alt 9"]);
    expect(registry.hintsFor("compose.new")).toEqual(["Ctrl N", "Ctrl M"]);
    expect(registry.hintsFor("palette.open")).toEqual(["Ctrl K"]);
    expect(registry.hintsFor("theme.toggle")).toEqual(["Ctrl Shift D"]);
    expect(DEFAULT_KEYMAP.every((entry) => entry.source.length > 0)).toBe(true);
  });
});

describe("shortcut registry", () => {
  it("finds a clash with a global binding in any context", () => {
    const registry = createShortcutRegistry([
      { commandId: "a", keys: ["Ctrl+K"], context: "global", source: "test" },
      { commandId: "b", keys: ["Ctrl+k"], context: "list", source: "test" },
    ]);
    expect(() => {
      registry.assertNoConflicts();
    }).toThrow(ShortcutConflictError);
  });

  it("allows the same key in two separate contexts", () => {
    const registry = createShortcutRegistry([
      { commandId: "a", keys: ["Enter"], context: "list", source: "test" },
      { commandId: "b", keys: ["Enter"], context: "tree", source: "test" },
    ]);
    expect(() => {
      registry.assertNoConflicts();
    }).not.toThrow();
    const enter = { key: "Enter", ctrlKey: false, shiftKey: false, altKey: false, metaKey: false };
    expect(registry.match(enter, ["tree"])?.commandId).toBe("b");
  });
});

describe("command registry", () => {
  it("runs enabled commands and keeps the first of two with one id", () => {
    const registry = createCommandRegistry();
    const ran: string[] = [];
    registry.register({ id: "x", title: "X", group: "Test", run: () => ran.push("first") });
    registry.register({ id: "x", title: "X2", group: "Test", run: () => ran.push("second") });
    registry.register({
      id: "off",
      title: "Off",
      group: "Test",
      run: () => ran.push("off"),
      isEnabled: () => false,
    });
    expect(registry.run("x", { contexts: [] })).toBe(true);
    expect(registry.run("off", { contexts: [] })).toBe(false);
    expect(registry.run("missing", { contexts: [] })).toBe(false);
    expect(ran).toEqual(["first"]);
  });
});
