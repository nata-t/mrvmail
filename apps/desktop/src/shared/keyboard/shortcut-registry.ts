import { DEFAULT_KEYMAP, type KeymapEntry } from "./default-keymap";
import { formatCombo } from "./format-combo.logic";
import { comboMatches, matchShortcut } from "./match-shortcut.logic";
import { parseCombo } from "./parse-combo.logic";
import {
  ShortcutConflictError,
  type KeyCombo,
  type KeyEventLike,
  type ShortcutBinding,
  type ShortcutContext,
} from "./shortcut.types";

/** A key press that would type the combo: used to compare two combos. */
function asEvent(combo: KeyCombo): KeyEventLike {
  const { key, ctrl, shift, alt, meta } = combo;
  return { key, ctrlKey: ctrl, shiftKey: shift, altKey: alt, metaKey: meta };
}

function overlap(a: ShortcutBinding, b: ShortcutBinding): boolean {
  const sameContext = a.context === b.context || a.context === "global" || b.context === "global";
  return sameContext && comboMatches(a.combo, asEvent(b.combo));
}

export interface ShortcutRegistry {
  bindings: readonly ShortcutBinding[];
  /** The binding a key press triggers in these contexts, or null. */
  match: (event: KeyEventLike, contexts: readonly ShortcutContext[]) => ShortcutBinding | null;
  /** A command's keys, for hints: "Ctrl W". */
  hintsFor: (commandId: string) => string[];
  /** The first combo bound to a command, for `aria-keyshortcuts`. */
  comboFor: (commandId: string) => KeyCombo | undefined;
  /** Throws if one key press could match two bindings. */
  assertNoConflicts: () => void;
}

// ANCHOR: create_shortcut_registry
export function createShortcutRegistry(
  keymap: readonly KeymapEntry[] = DEFAULT_KEYMAP,
): ShortcutRegistry {
  const bindings: ShortcutBinding[] = keymap.flatMap((entry) =>
    entry.keys.map((keys) => ({
      commandId: entry.commandId,
      combo: parseCombo(keys),
      context: entry.context,
    })),
  );
  return {
    bindings,
    match: (event, contexts) => matchShortcut(bindings, event, contexts),
    hintsFor: (commandId) =>
      bindings
        .filter((binding) => binding.commandId === commandId)
        .map((binding) => formatCombo(binding.combo)),
    comboFor: (commandId) => bindings.find((binding) => binding.commandId === commandId)?.combo,
    assertNoConflicts: () => {
      bindings.forEach((a, i) => {
        const b = bindings.slice(i + 1).find((other) => overlap(a, other));
        if (b) throw new ShortcutConflictError([a.commandId, b.commandId], formatCombo(a.combo));
      });
    },
  };
}
// ANCHOR_END: create_shortcut_registry

/** The app's keymap. */
export const shortcutRegistry = createShortcutRegistry();
