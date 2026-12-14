import { useEffect } from "react";

import { commandRegistry, type CommandRegistry } from "./command-registry";
import { contextsFor, isEditable } from "./shortcut-context.logic";
import { shortcutRegistry, type ShortcutRegistry } from "./shortcut-registry";
import type { ShortcutContext } from "./shortcut.types";

export interface GlobalShortcutOptions {
  /** The active tab's context ("mail", "message"), read at each key press. */
  tabContext: () => ShortcutContext | null;
  shortcuts?: ShortcutRegistry;
  commands?: CommandRegistry;
}

// ANCHOR: use_global_shortcuts
/**
 * The one key listener. It leaves alone keys a component already handled,
 * and plain keys typed into text fields: "n" in a search box types an n.
 * With Ctrl, Alt or Meta held, shortcuts work there too.
 */
export function useGlobalShortcuts({
  tabContext,
  shortcuts = shortcutRegistry,
  commands = commandRegistry,
}: GlobalShortcutOptions): void {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.isComposing) return;
      const chord = event.ctrlKey || event.altKey || event.metaKey;
      if (!chord && isEditable(event.target)) return;
      const contexts = contextsFor(tabContext(), event.target);
      const binding = shortcuts.match(event, contexts);
      if (binding && commands.run(binding.commandId, { contexts })) event.preventDefault();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [tabContext, shortcuts, commands]);
}
// ANCHOR_END: use_global_shortcuts
