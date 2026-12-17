import { commandRegistry, type CommandRegistry } from "@/shared/keyboard";

import { activeList, type ListActions } from "./selection/active-list";

const LIST_COMMANDS: readonly { id: string; title: string; action: (list: ListActions) => void }[] =
  [
    {
      id: "list.next",
      title: "Next message",
      action: (list) => {
        list.next();
      },
    },
    {
      id: "list.previous",
      title: "Previous message",
      action: (list) => {
        list.previous();
      },
    },
    {
      id: "list.nextUnread",
      title: "Next unread message",
      action: (list) => {
        list.nextUnread();
      },
    },
    {
      id: "list.previousUnread",
      title: "Previous unread message",
      action: (list) => {
        list.previousUnread();
      },
    },
    {
      id: "list.expandAllThreads",
      title: "Expand all threads",
      action: (list) => {
        list.setAllThreadsExpanded(true);
      },
    },
    {
      id: "list.collapseAllThreads",
      title: "Collapse all threads",
      action: (list) => {
        list.setAllThreadsExpanded(false);
      },
    },
    {
      id: "message.openInTab",
      title: "Open message in a new tab",
      action: (list) => {
        list.openSelected(false);
      },
    },
    {
      id: "message.openInWindow",
      title: "Open message in a new window",
      action: (list) => {
        list.openSelectedInWindow();
      },
    },
    {
      id: "message.openConversation",
      title: "Open conversation in a new tab",
      action: (list) => {
        list.openSelected(false, true);
      },
    },
  ];

// ANCHOR: list_commands
/** F, B, N, P, `*`, `\`, Enter, Ctrl+O and Ctrl+Shift+O, acting on the list of the visible tab. */
export function registerListCommands(commands: CommandRegistry = commandRegistry): void {
  for (const { id, title, action } of LIST_COMMANDS) {
    commands.register({
      id,
      title,
      group: "Messages",
      run: () => {
        const list = activeList.get();
        if (list) action(list);
      },
      isEnabled: () => activeList.get() !== null,
    });
  }
}
// ANCHOR_END: list_commands
