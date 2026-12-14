import { useTabsStore } from "@/features/tabs";
import { commandRegistry, type CommandRegistry } from "@/shared/keyboard";

import { mailTabType } from "./mail-tab/mail-tab.definition";
import type { MailTabState } from "./three-pane.types";

type Store = typeof useTabsStore;

/** The active tab, if it is a mail tab. */
function activeMailTab(store: Store): { id: string; state: MailTabState } | null {
  const { tabs, activeId } = store.getState();
  const tab = tabs.find((candidate) => candidate.id === activeId);
  return tab?.type === mailTabType.type ? { id: tab.id, state: tab.state as MailTabState } : null;
}

// ANCHOR: layout_commands
/**
 * F8 and the sidebar toggle. Which panes show is the mail tab's own state
 * (Thunderbird's per-tab `messagePaneVisible`), so each tab keeps its choice.
 */
export function registerLayoutCommands(
  commands: CommandRegistry = commandRegistry,
  store: Store = useTabsStore,
): void {
  const toggle = (pane: "readerVisible" | "sidebarVisible") => () => {
    const tab = activeMailTab(store);
    if (tab) store.getState().updateTabState(tab.id, { [pane]: !tab.state[pane] });
  };
  const isEnabled = () => activeMailTab(store) !== null;
  const group = "Layout";
  commands.register({
    id: "layout.toggleReader",
    title: "Show or hide the reader",
    group,
    run: toggle("readerVisible"),
    isEnabled,
  });
  commands.register({
    id: "layout.toggleSidebar",
    title: "Show or hide the sidebar",
    group,
    run: toggle("sidebarVisible"),
    isEnabled,
  });
}
// ANCHOR_END: layout_commands
