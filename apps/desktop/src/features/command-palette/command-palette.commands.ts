import { commandRegistry, type CommandRegistry } from "@/shared/keyboard";

import { usePaletteStore } from "./command-palette.store";

/** Ctrl+K opens the palette. */
export function registerPaletteCommands(commands: CommandRegistry = commandRegistry): void {
  commands.register({
    id: "palette.open",
    title: "Open command palette",
    group: "View",
    run: () => {
      usePaletteStore.getState().setOpen(true);
    },
  });
}
