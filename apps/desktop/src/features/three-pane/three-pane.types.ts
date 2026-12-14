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

/**
 * What a mail tab keeps, as Thunderbird's `mail3PaneTab` persists `folderURI`,
 * `folderPaneVisible` and `messagePaneVisible`. The first mail tab can't close.
 * Registered as the `mail` tab type in 3.5.5.
 */
export interface MailTabState {
  folderId: number | null;
  /** The folder's name, for the tab title. */
  folderName: string | null;
  /** The selected message; selecting another folder clears it. */
  messageId: number | null;
  sidebarVisible: boolean;
  readerVisible: boolean;
  first: boolean;
}
