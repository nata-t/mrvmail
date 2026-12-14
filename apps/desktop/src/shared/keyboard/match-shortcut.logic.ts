import { formatCombo } from "./format-combo.logic";
import { normalizeKey } from "./parse-combo.logic";
import {
  ShortcutConflictError,
  type KeyCombo,
  type KeyEventLike,
  type ShortcutBinding,
  type ShortcutContext,
} from "./shortcut.types";

/**
 * Punctuation such as "?" is typed with Shift on many layouts; the character
 * already says so, so Shift isn't compared for it. For letters it is:
 * N and Shift+N are different shortcuts.
 */
function shiftMatters(key: string): boolean {
  return key.length !== 1 || /[\p{L}\p{N}]/u.test(key);
}

export function comboMatches(combo: KeyCombo, event: KeyEventLike): boolean {
  if (normalizeKey(event.key) !== combo.key) return false;
  if (shiftMatters(combo.key) && event.shiftKey !== combo.shift) return false;
  return event.ctrlKey === combo.ctrl && event.altKey === combo.alt && event.metaKey === combo.meta;
}

// ANCHOR: match_shortcut
/**
 * The binding a key press triggers, or null. Ports ShortcutsManager.matches:
 * the key compares case-insensitively, every modifier must match exactly,
 * and a binding applies only in its context (`global` everywhere). Two
 * matches are a bug in the keymap, so they throw.
 */
export function matchShortcut(
  bindings: readonly ShortcutBinding[],
  event: KeyEventLike,
  active: readonly ShortcutContext[],
): ShortcutBinding | null {
  const found = bindings.filter(
    (binding) =>
      (binding.context === "global" || active.includes(binding.context)) &&
      comboMatches(binding.combo, event),
  );
  const [first, second] = found;
  if (first && second) {
    throw new ShortcutConflictError(
      found.map((binding) => binding.commandId),
      formatCombo(first.combo),
    );
  }
  return first ?? null;
}
// ANCHOR_END: match_shortcut
