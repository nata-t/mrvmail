// design-ref: app-frame | no UI: wires each feature's commands, and the theme toggle inside the theme provider
import { useCallback } from "react";

import { registerPaletteCommands } from "@/features/command-palette";
import { registerComposeCommands } from "@/features/composer";
import { designPreviewTabType } from "@/features/design-preview";
import { registerImportCommands } from "@/features/import";
import { registerListCommands } from "@/features/message-list";
import { registerReaderCommands } from "@/features/reader";
import { registerSearchCommands } from "@/features/search";
import { registerSettingsCommands } from "@/features/settings";
import { registerShortcutsSheetCommands } from "@/features/shortcuts-sheet";
import { registerCheckMailCommands } from "@/features/sync-status";
import { registerTabCommands, useTabsStore } from "@/features/tabs";
import { registerLayoutCommands } from "@/features/three-pane";
import { useTheme } from "@/shared/design-system";
import { commandRegistry, createHandlerSlot, type CommandRegistry } from "@/shared/keyboard";

/** The theme toggle, provided from inside the theme provider (ThemeCommands). */
const themeToggle = createHandlerSlot<() => void>();

// ANCHOR: register_commands
/** Every command the app has. */
export function registerAppCommands(
  commands: CommandRegistry = commandRegistry,
  dev = import.meta.env.DEV,
): void {
  registerPaletteCommands(commands);
  registerTabCommands(commands);
  registerLayoutCommands(commands);
  registerReaderCommands(commands);
  registerListCommands(commands);
  registerComposeCommands(commands);
  registerSearchCommands(commands);
  registerShortcutsSheetCommands(commands);
  registerSettingsCommands(commands);
  registerImportCommands(commands);
  registerCheckMailCommands(commands);
  commands.register({
    id: "theme.toggle",
    title: "Toggle theme",
    group: "View",
    keywords: ["dark", "light", "appearance"],
    run: () => themeToggle.get()?.(),
    isEnabled: () => themeToggle.get() !== null,
  });
  if (!dev) return;
  commands.register({
    id: "dev.openDesignPreview",
    title: "Open Design Preview",
    group: "Developer",
    run: () => {
      useTabsStore.getState().open({ type: designPreviewTabType.type, state: {} });
    },
  });
}
// ANCHOR_END: register_commands

/** Lets `theme.toggle` switch between the light and the dark theme. */
export function ThemeCommands() {
  const { resolvedTheme, setTheme } = useTheme();
  const toggle = useCallback(() => {
    setTheme(resolvedTheme === "dark" ? "light" : "dark");
  }, [resolvedTheme, setTheme]);
  themeToggle.useProvide(toggle);
  return null;
}
