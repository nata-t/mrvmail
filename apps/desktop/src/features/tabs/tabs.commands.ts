import { commandRegistry, type Command, type CommandRegistry } from "@/shared/keyboard";

import { stepTab, tabAt } from "./tabs-step.logic";
import { useTabsStore } from "./tabs.store";

type Store = typeof useTabsStore;
const group = "Tabs";

function closingCommands(store: Store): Command[] {
  return [
    {
      id: "tabs.close",
      title: "Close tab",
      group,
      run: () => {
        const { activeId, close } = store.getState();
        if (activeId !== null) close(activeId);
      },
    },
    {
      id: "tabs.undoClose",
      title: "Reopen closed tab",
      group,
      run: () => {
        store.getState().undoClose();
      },
      isEnabled: () => store.getState().recentlyClosed.length > 0,
    },
  ];
}

function movingCommands(store: Store): Command[] {
  const go = (pick: (state: ReturnType<Store["getState"]>) => string | null) => () => {
    const id = pick(store.getState());
    if (id !== null) store.getState().switchTo(id);
  };
  const byPosition = Array.from({ length: 8 }, (_, i) => ({
    id: `tabs.select${String(i + 1)}`,
    title: `Go to tab ${String(i + 1)}`,
    group,
    run: go((state) => tabAt(state, i)),
    inPalette: false,
  }));
  return [
    { id: "tabs.next", title: "Next tab", group, run: go((state) => stepTab(state, 1)) },
    { id: "tabs.previous", title: "Previous tab", group, run: go((state) => stepTab(state, -1)) },
    ...byPosition,
    {
      id: "tabs.selectLast",
      title: "Go to last tab",
      group,
      run: go((state) => tabAt(state, -1)),
      inPalette: false,
    },
  ];
}

// ANCHOR: tab_commands
/** Closing, reopening and moving between tabs. */
export function registerTabCommands(
  commands: CommandRegistry = commandRegistry,
  store: Store = useTabsStore,
): void {
  for (const command of [...closingCommands(store), ...movingCommands(store)]) {
    commands.register(command);
  }
}
// ANCHOR_END: tab_commands
