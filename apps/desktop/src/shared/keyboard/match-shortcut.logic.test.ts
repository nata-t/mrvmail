import { describe, expect, it } from "vitest";

import { matchShortcut } from "./match-shortcut.logic";
import { parseCombo } from "./parse-combo.logic";
import {
  ShortcutConflictError,
  type KeyEventLike,
  type ShortcutBinding,
  type ShortcutContext,
} from "./shortcut.types";

const bind = (
  commandId: string,
  combo: string,
  context: ShortcutContext = "global",
): ShortcutBinding => ({
  commandId,
  combo: parseCombo(combo),
  context,
});

function press(key: string, modifiers: Partial<Omit<KeyEventLike, "key">> = {}): KeyEventLike {
  return { key, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...modifiers };
}

const keymap = [
  bind("tabs.undoClose", "Ctrl+Shift+T"),
  bind("tabs.close", "Ctrl+W"),
  bind("layout.toggleReader", "F8"),
  bind("list.nextUnread", "N", "list"),
  bind("shortcuts.show", "?"),
];

describe("matchShortcut", () => {
  it("compares the key case-insensitively and the modifiers exactly", () => {
    expect(
      matchShortcut(keymap, press("T", { ctrlKey: true, shiftKey: true }), [])?.commandId,
    ).toBe("tabs.undoClose");
    expect(matchShortcut(keymap, press("w", { ctrlKey: true }), [])?.commandId).toBe("tabs.close");
    expect(matchShortcut(keymap, press("w", { ctrlKey: true, altKey: true }), [])).toBeNull();
    expect(matchShortcut(keymap, press("t", { ctrlKey: true }), [])).toBeNull();
    expect(matchShortcut(keymap, press("F8"), [])?.commandId).toBe("layout.toggleReader");
  });

  it("keeps Shift significant for letters", () => {
    expect(matchShortcut(keymap, press("n"), ["list"])?.commandId).toBe("list.nextUnread");
    expect(matchShortcut(keymap, press("N", { shiftKey: true }), ["list"])).toBeNull();
  });

  it("matches punctuation however it was typed", () => {
    expect(matchShortcut(keymap, press("?", { shiftKey: true }), [])?.commandId).toBe(
      "shortcuts.show",
    );
    expect(matchShortcut(keymap, press("?"), [])?.commandId).toBe("shortcuts.show");
  });

  it("applies a binding only in its context; global ones everywhere", () => {
    expect(matchShortcut(keymap, press("n"), [])).toBeNull();
    expect(matchShortcut(keymap, press("n"), ["tree"])).toBeNull();
    expect(matchShortcut(keymap, press("F8"), ["mail", "list"])?.commandId).toBe(
      "layout.toggleReader",
    );
  });

  it("throws when two shortcuts match one key press", () => {
    const clash = [...keymap, bind("list.next", "N", "list")];
    expect(() => matchShortcut(clash, press("n"), ["list"])).toThrow(ShortcutConflictError);
    try {
      matchShortcut(clash, press("n"), ["list"]);
    } catch (error) {
      expect((error as ShortcutConflictError).commandIds).toEqual(["list.nextUnread", "list.next"]);
    }
  });
});
