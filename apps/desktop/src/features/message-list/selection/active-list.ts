import { createHandlerSlot } from "@/shared/keyboard";

/** What the visible message list can do for the list commands. */
export interface ListActions {
  next: () => void;
  previous: () => void;
  nextUnread: () => void;
  previousUnread: () => void;
  /** Opens the selected message in a tab, or its whole conversation. */
  openSelected: (background: boolean, conversation?: boolean) => void;
  /** Opens the selected message in a window of its own. */
  openSelectedInWindow: () => void;
  /** Opens or closes every thread of a threaded view. */
  setAllThreadsExpanded: (expanded: boolean) => void;
}

/** Filled by the message list of the active tab (message-rows.tsx). */
export const activeList = createHandlerSlot<ListActions>();
