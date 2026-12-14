import { commandRegistry, type CommandRegistry } from "@/shared/keyboard";

import { openSettings } from "./open-settings";

/** Ctrl+, opens settings. */
export function registerSettingsCommands(commands: CommandRegistry = commandRegistry): void {
  commands.register({
    id: "settings.open",
    title: "Open settings",
    group: "View",
    keywords: ["preferences", "options"],
    run: () => {
      openSettings();
    },
  });
}
