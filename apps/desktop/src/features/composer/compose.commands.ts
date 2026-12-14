import { useTabsStore } from "@/features/tabs";
import { commandRegistry, type CommandRegistry } from "@/shared/keyboard";

import { composeTabType } from "./compose-tab.definition";

/** Ctrl+N and Ctrl+M: a new compose tab. */
export function registerComposeCommands(
  commands: CommandRegistry = commandRegistry,
  store: typeof useTabsStore = useTabsStore,
): void {
  commands.register({
    id: "compose.new",
    title: "New message",
    group: "Compose",
    run: () => {
      store.getState().open({ type: composeTabType.type, state: {} });
    },
  });
}
