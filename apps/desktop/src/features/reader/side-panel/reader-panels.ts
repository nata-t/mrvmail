import type { ReactNode } from "react";

import type { MessageDetail, MessageRow } from "@/shared/core-client";
import type { IconName } from "@/shared/design-system";

/** What a panel is shown for: the reader's message, and its detail once loaded. */
export interface ReaderPanelContext {
  message: MessageRow;
  detail: MessageDetail | undefined;
}

// ANCHOR: reader_panel
/**
 * A panel beside the reader (09-ai-readiness): "Details" now, the summary
 * (Phase 36) and chat (Phase 39) later. Its button sits in the reader's
 * toolbar; at most one panel is open.
 */
export interface ReaderPanel {
  id: string;
  title: string;
  icon: IconName;
  render: (context: ReaderPanelContext) => ReactNode;
}
// ANCHOR_END: reader_panel

const panels = new Map<string, ReaderPanel>();

/** Adds a panel; returns a function that removes it (tests). Ids are unique. */
export function registerReaderPanel(panel: ReaderPanel): () => void {
  if (panels.has(panel.id)) throw new Error(`reader panel "${panel.id}" is already registered`);
  panels.set(panel.id, panel);
  return () => {
    panels.delete(panel.id);
  };
}

/** Every registered panel, in the order they were added. */
export function readerPanels(): ReaderPanel[] {
  return [...panels.values()];
}
