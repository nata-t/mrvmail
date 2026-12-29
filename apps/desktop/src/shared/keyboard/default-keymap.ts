import type { ShortcutContext } from "./shortcut.types";

export interface KeymapEntry {
  commandId: string;
  keys: readonly string[];
  context: ShortcutContext;
  /** Where the key comes from: a Thunderbird key id, or "ours". */
  source: string;
}

const selectTab = Array.from({ length: 8 }, (_, i) => ({
  commandId: `tabs.select${String(i + 1)}`,
  keys: [`Alt+${String(i + 1)}`],
  context: "global" as const,
  source: "NUM_SELECT_TAB_MODIFIER (Alt on GNOME)",
}));

// ANCHOR: default_keymap
/** The keys a new profile starts with: Thunderbird's, from mainKeySet.inc.xhtml. */
export const DEFAULT_KEYMAP: readonly KeymapEntry[] = [
  {
    commandId: "palette.open",
    keys: ["Ctrl+K"],
    context: "global",
    source: "ours (Thunderbird: quick filter)",
  },
  {
    commandId: "tabs.close",
    keys: ["Ctrl+W", "Ctrl+F4"],
    context: "global",
    source: "key_close, key_close2",
  },
  {
    commandId: "tabs.undoClose",
    keys: ["Ctrl+Shift+T"],
    context: "global",
    source: "key_undoCloseTab",
  },
  {
    commandId: "tabs.next",
    keys: ["Ctrl+Tab", "Ctrl+PageDown"],
    context: "global",
    source: "tabmail",
  },
  {
    commandId: "tabs.previous",
    keys: ["Ctrl+Shift+Tab", "Ctrl+PageUp"],
    context: "global",
    source: "tabmail",
  },
  ...selectTab,
  { commandId: "tabs.selectLast", keys: ["Alt+9"], context: "global", source: "key_selectLastTab" },
  {
    commandId: "layout.toggleReader",
    keys: ["F8"],
    context: "mail",
    source: "key_toggleMessagePane",
  },
  { commandId: "list.next", keys: ["F"], context: "mail", source: "key_nextMsg" },
  { commandId: "list.previous", keys: ["B"], context: "mail", source: "key_previousMsg" },
  { commandId: "list.nextUnread", keys: ["N"], context: "mail", source: "key_nextUnreadMsg" },
  {
    commandId: "list.previousUnread",
    keys: ["P"],
    context: "mail",
    source: "key_previousUnreadMsg",
  },
  {
    commandId: "list.expandAllThreads",
    keys: ["*"],
    context: "mail",
    source: "key_expandAllThreads",
  },
  {
    commandId: "list.collapseAllThreads",
    keys: ["\\"],
    context: "mail",
    source: "key_collapseAllThreads",
  },
  { commandId: "message.openInTab", keys: ["Enter"], context: "list", source: "mailMessageTab" },
  {
    commandId: "reader.toggleDetails",
    keys: ["I"],
    context: "mail",
    source: "ours (Thunderbird has no details panel; I for info)",
  },
  {
    commandId: "reader.toggleDetails",
    keys: ["I"],
    context: "message",
    source: "ours, in a message tab too",
  },
  {
    commandId: "message.openInWindow",
    keys: ["Ctrl+O"],
    context: "mail",
    source: "key_openMessage",
  },
  {
    commandId: "message.openConversation",
    keys: ["Ctrl+Shift+O"],
    context: "mail",
    source: "key_openConversation",
  },
  {
    commandId: "compose.new",
    keys: ["Ctrl+N", "Ctrl+M"],
    context: "global",
    source: "key_newMessage2, key_newMessage",
  },
  {
    commandId: "search.open",
    keys: ["Ctrl+Shift+F"],
    context: "global",
    source: "search-messages",
  },
  {
    commandId: "mail.getNewMessages",
    keys: ["F5"],
    context: "global",
    source: "key_getNewMessages",
  },
  { commandId: "settings.open", keys: ["Ctrl+,"], context: "global", source: "ours" },
  { commandId: "shortcuts.show", keys: ["?"], context: "global", source: "ours" },
  {
    commandId: "theme.toggle",
    keys: ["Ctrl+Shift+D"],
    context: "global",
    source: "ours (Ctrl+L is Forward and Ctrl+Shift+L Reply to List in Thunderbird)",
  },
];
// ANCHOR_END: default_keymap
