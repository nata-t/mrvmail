import { describe, expect, it } from "vitest";

import { ariaKeyshortcuts, formatCombo, hintShortcut } from "./format-combo.logic";
import { parseCombo } from "./parse-combo.logic";

describe("parseCombo", () => {
  it("reads modifiers and the key, letters in lower case", () => {
    expect(parseCombo("Ctrl+Shift+T")).toEqual({
      key: "t",
      ctrl: true,
      shift: true,
      alt: false,
      meta: false,
    });
    expect(parseCombo("F8")).toEqual({
      key: "F8",
      ctrl: false,
      shift: false,
      alt: false,
      meta: false,
    });
    expect(parseCombo("Alt+9").alt).toBe(true);
    expect(parseCombo("Ctrl+,").key).toBe(",");
    expect(parseCombo("Ctrl++")).toMatchObject({ key: "+", ctrl: true });
    expect(parseCombo("Control+PageDown")).toMatchObject({ key: "PageDown", ctrl: true });
  });

  it("rejects unknown modifiers and missing keys", () => {
    expect(() => parseCombo("Hyper+K")).toThrow(/not a modifier/);
    expect(() => parseCombo("")).toThrow(/no key/);
  });
});

describe("formatCombo and ariaKeyshortcuts", () => {
  it("writes hints the kbd-hint way, and aria values the ARIA way", () => {
    expect(formatCombo(parseCombo("Ctrl+Shift+T"))).toBe("Ctrl Shift T");
    expect(formatCombo(parseCombo("Ctrl+PageDown"))).toBe("Ctrl Page Down");
    expect(formatCombo(parseCombo("?"))).toBe("?");
    expect(ariaKeyshortcuts(parseCombo("Ctrl+Shift+T"))).toBe("Control+Shift+T");
    expect(ariaKeyshortcuts(parseCombo("F8"))).toBe("F8");
    expect(hintShortcut(parseCombo("Ctrl+Shift+T"))).toBe("ctrl+shift+t");
    expect(hintShortcut(parseCombo("F8"))).toBe("F8");
  });
});
