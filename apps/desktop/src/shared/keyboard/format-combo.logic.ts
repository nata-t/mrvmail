import type { KeyCombo } from "./shortcut.types";

const KEY_NAMES: Record<string, string> = {
  " ": "Space",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
  PageUp: "Page Up",
  PageDown: "Page Down",
  Escape: "Esc",
};

function keyLabel(key: string): string {
  return KEY_NAMES[key] ?? (key.length === 1 ? key.toUpperCase() : key);
}

/** In Thunderbird's order (`getShortcutStrings`): Meta, Ctrl, Shift, Alt, key. */
function parts(combo: KeyCombo, names: [string, string, string, string]): string[] {
  const [meta, ctrl, shift, alt] = names;
  return [combo.meta && meta, combo.ctrl && ctrl, combo.shift && shift, combo.alt && alt].filter(
    (part): part is string => typeof part === "string",
  );
}

// ANCHOR: format_combo
/**
 * What a shortcut hint shows: "Ctrl Shift T", the kbd-hint style (no plus
 * signs, catalog.md § command-palette).
 */
export function formatCombo(combo: KeyCombo): string {
  return [...parts(combo, ["Super", "Ctrl", "Shift", "Alt"]), keyLabel(combo.key)].join(" ");
}

/** The text `KbdHint` takes: "ctrl+shift+t" (it formats it per platform). */
export function hintShortcut(combo: KeyCombo): string {
  return [...parts(combo, ["meta", "ctrl", "shift", "alt"]), combo.key].join("+");
}

/** The `aria-keyshortcuts` value: "Control+Shift+T". */
export function ariaKeyshortcuts(combo: KeyCombo): string {
  const key =
    combo.key === " " ? "Space" : combo.key.length === 1 ? combo.key.toUpperCase() : combo.key;
  return [...parts(combo, ["Meta", "Control", "Shift", "Alt"]), key].join("+");
}
// ANCHOR_END: format_combo
