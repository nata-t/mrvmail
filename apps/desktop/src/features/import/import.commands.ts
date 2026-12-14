import { commandRegistry, type CommandRegistry } from "@/shared/keyboard";

import { useImportDialogStore } from "./import.store";

/** "Import mail" in the palette opens the import dialog. */
export function registerImportCommands(commands: CommandRegistry = commandRegistry): void {
  commands.register({
    id: "import.open",
    title: "Import mail",
    group: "File",
    keywords: ["mbox", "maildir", "eml", "thunderbird", "migrate"],
    run: () => {
      useImportDialogStore.getState().setOpen(true);
    },
  });
}
