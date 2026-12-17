import { commandRegistry, createHandlerSlot, type CommandRegistry } from "@/shared/keyboard";

/** Opens or closes a reader panel by id; provided by the mounted reader (reader-side-panel.tsx). */
export const readerPanelToggle = createHandlerSlot<(id: string) => void>();

// ANCHOR: reader_commands
/** "Show or hide message details" (I), next to F8's "Show or hide the reader". */
export function registerReaderCommands(commands: CommandRegistry = commandRegistry): void {
  commands.register({
    id: "reader.toggleDetails",
    title: "Show or hide message details",
    group: "Layout",
    keywords: ["info", "panel", "message-id", "parts"],
    run: () => readerPanelToggle.get()?.("details"),
    isEnabled: () => readerPanelToggle.get() !== null,
  });
}
// ANCHOR_END: reader_commands
