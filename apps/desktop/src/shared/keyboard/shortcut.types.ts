/** A key with its modifiers, as `ShortcutsManager` describes a shortcut. */
export interface KeyCombo {
  /** `KeyboardEvent.key`, lower-case for letters: "t", "F8", "Enter", ",", "?". */
  key: string;
  ctrl: boolean;
  shift: boolean;
  alt: boolean;
  meta: boolean;
}

/**
 * Where a shortcut works. `global` works everywhere; the others only while
 * that kind of tab, or that part of it, has focus.
 */
export type ShortcutContext = "global" | "mail" | "message" | "list" | "tree";

/** A command bound to a key in a context. */
export interface ShortcutBinding {
  commandId: string;
  combo: KeyCombo;
  context: ShortcutContext;
}

/** The parts of a keyboard event the matcher reads. */
export interface KeyEventLike {
  key: string;
  ctrlKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
  metaKey: boolean;
}

/** Thrown when one key press matches two shortcuts (ShortcutsManager.matches). */
export class ShortcutConflictError extends Error {
  readonly commandIds: string[];

  constructor(commandIds: string[], combo: string) {
    super(`Shortcuts ${commandIds.join(", ")} all match ${combo}`);
    this.name = "ShortcutConflictError";
    this.commandIds = commandIds;
  }
}
