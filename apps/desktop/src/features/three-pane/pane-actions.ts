import type { PaneLayout, PaneMode } from "./three-pane.types";

// ANCHOR: pane_actions
/**
 * Pane commands. Each returns a new layout for the mail tab to keep: which
 * panes show is per tab, as Thunderbird's `restoreState` saves
 * `folderPaneVisible` and `messagePaneVisible` per tab. Sizes stay global.
 */
export function toggleSidebar(layout: PaneLayout): PaneLayout {
  return { ...layout, sidebarVisible: !layout.sidebarVisible };
}

/** F8, `cmd_toggleMessagePane`. */
export function toggleReader(layout: PaneLayout): PaneLayout {
  return { ...layout, readerVisible: !layout.readerVisible };
}

const MODE_ORDER: readonly PaneMode[] = ["split-vertical", "split-horizontal", "full"];

/** Split view, reader below, full view, and round again. */
export function cycleLayoutMode(layout: PaneLayout): PaneLayout {
  const next = MODE_ORDER[(MODE_ORDER.indexOf(layout.mode) + 1) % MODE_ORDER.length];
  return { ...layout, mode: next ?? "split-vertical" };
}
// ANCHOR_END: pane_actions
