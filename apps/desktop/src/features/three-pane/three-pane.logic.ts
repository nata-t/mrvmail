import type { ContentPane, MailTabState, PaneLayout, PanePlan } from "./three-pane.types";

// ANCHOR: panels_for
/**
 * Which panes show, and how. `focus` matters only in full view: it says
 * whether the list or the open message fills the content area.
 */
export function panelsFor(layout: PaneLayout, focus: ContentPane = "list"): PanePlan {
  const sidebar = layout.sidebarVisible;
  if (layout.mode === "full") {
    const pane: ContentPane = layout.readerVisible && focus === "reader" ? "reader" : "list";
    return { sidebar, orientation: "horizontal", panes: [pane], backToList: pane === "reader" };
  }
  const orientation = layout.mode === "split-vertical" ? "horizontal" : "vertical";
  const panes: ContentPane[] = layout.readerVisible ? ["list", "reader"] : ["list"];
  return { sidebar, orientation, panes, backToList: false };
}
// ANCHOR_END: panels_for

export const defaultPaneLayout: PaneLayout = {
  mode: "split-vertical",
  sidebarVisible: true,
  readerVisible: true,
};

export const firstMailTab: MailTabState = {
  folderId: null,
  folderName: null,
  messageId: null,
  sidebarVisible: true,
  readerVisible: true,
  first: true,
};

/** A mail tab's panes, in the window's layout mode. */
export function paneLayoutOf(tab: MailTabState, mode: PaneLayout["mode"]): PaneLayout {
  return { mode, sidebarVisible: tab.sidebarVisible, readerVisible: tab.readerVisible };
}
