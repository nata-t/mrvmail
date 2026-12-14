import { useTabsStore } from "@/features/tabs";
import { commandRegistry, type CommandRegistry } from "@/shared/keyboard";

import { searchTabType } from "./search-tab.definition";

/** Ctrl+Shift+F: a search tab. */
export function registerSearchCommands(
  commands: CommandRegistry = commandRegistry,
  store: typeof useTabsStore = useTabsStore,
): void {
  commands.register({
    id: "search.open",
    title: "Search messages",
    group: "Search",
    run: () => {
      store.getState().open({ type: searchTabType.type, state: {} });
    },
  });
}
