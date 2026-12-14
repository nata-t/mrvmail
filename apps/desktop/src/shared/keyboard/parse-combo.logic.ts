import type { KeyCombo } from "./shortcut.types";

const MODIFIERS: Record<string, keyof Omit<KeyCombo, "key">> = {
  ctrl: "ctrl",
  control: "ctrl",
  shift: "shift",
  alt: "alt",
  meta: "meta",
  super: "meta",
  cmd: "meta",
};

/** Letters are stored lower-case so "T" and "t" mean the same key. */
export function normalizeKey(key: string): string {
  return key.length === 1 ? key.toLowerCase() : key;
}

// ANCHOR: parse_combo
/**
 * Reads "Ctrl+Shift+T", "F8", "Ctrl+," or "?" into a `KeyCombo`. The key is
 * the last part, so "Ctrl++" means Ctrl and the plus key.
 */
export function parseCombo(text: string): KeyCombo {
  const plus = text.endsWith("++") ? text.length - 2 : text.lastIndexOf("+");
  const key = plus === -1 ? text : text.slice(plus + 1);
  const modifiers = plus === -1 ? [] : text.slice(0, plus).split("+");
  if (key === "") throw new Error(`"${text}" has no key`);
  const combo: KeyCombo = {
    key: normalizeKey(key),
    ctrl: false,
    shift: false,
    alt: false,
    meta: false,
  };
  for (const name of modifiers) {
    const modifier = MODIFIERS[name.toLowerCase()];
    if (!modifier) throw new Error(`"${name}" in "${text}" is not a modifier`);
    combo[modifier] = true;
  }
  return combo;
}
// ANCHOR_END: parse_combo
