/** One open tab. Its state belongs to its type and is plain data. */
export interface Tab {
  id: string;
  type: string;
  state: unknown;
}

/** A closed tab that Ctrl+Shift+T can bring back: its saved state and place. */
export interface ClosedTab {
  type: string;
  state: unknown;
  index: number;
}

export interface TabsState {
  tabs: Tab[];
  activeId: string | null;
  /**
   * The tab that was active when the newest tab opened. Closing that new tab
   * goes back here, unless the user switched tabs in between
   * (`mLastTabOpener` in tabmail.js).
   */
  openerId: string | null;
  /** Newest first, at most 10. */
  recentlyClosed: ClosedTab[];
  /** For the next tab's id. */
  nextId: number;
}

export const emptyTabs: TabsState = {
  tabs: [],
  activeId: null,
  openerId: null,
  recentlyClosed: [],
  nextId: 1,
};
