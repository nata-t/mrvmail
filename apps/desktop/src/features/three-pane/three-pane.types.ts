/**
 * - `split-vertical`: list and reader side by side (Notion's split view,
 *   Thunderbird's vertical layout, `mail.pane_config.dynamic` 2).
 * - `split-horizontal`: the reader below the list (Thunderbird's classic layout, 0).
 * - `full`: the list, or the reader with a back button, never both (Notion's
 *   full view). Thunderbird's wide layout (1) is skipped.
 */
export type PaneMode = "split-vertical" | "split-horizontal" | "full";

export interface PaneLayout {
  mode: PaneMode;
  sidebarVisible: boolean;
  readerVisible: boolean;
}

export type ContentPane = "list" | "reader";

/** What `ThreePane` renders for a layout. */
export interface PanePlan {
  sidebar: boolean;
  /** How list and reader share the content area. */
  orientation: "horizontal" | "vertical";
  /** One or two panes, in order. */
  panes: ContentPane[];
  /** Full view showing the reader: offer a way back to the list. */
  backToList: boolean;
}
