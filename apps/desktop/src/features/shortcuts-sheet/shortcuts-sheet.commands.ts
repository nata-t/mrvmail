import { commandRegistry, type CommandRegistry } from "@/shared/keyboard";

import { useShortcutsSheetStore } from "./shortcuts-sheet.store";

/** `?` shows every shortcut. */
export function registerShortcutsSheetCommands(commands: CommandRegistry = commandRegistry): void {
  commands.register({
    id: "shortcuts.show",
    title: "Show keyboard shortcuts",
    group: "View",
    keywords: ["keys", "help"],
    run: () => {
      useShortcutsSheetStore.getState().setOpen(true);
    },
  });
}
