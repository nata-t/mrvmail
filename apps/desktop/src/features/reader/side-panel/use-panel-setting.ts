import { z } from "zod";

import { useSetting } from "@/shared/core-client";

/** `ui.reader.panel`: which panel is open, and its width in pixels. */
export const READER_PANEL = "ui.reader.panel";

/** Page 2's side panel is 356 px wide at 1x. */
export const DEFAULT_PANEL_WIDTH = 356;

const panelSchema = z.object({
  open: z.string().nullable(),
  width: z.number().min(200).max(1200),
});

export type PanelSetting = z.infer<typeof panelSchema>;

const closed: PanelSetting = { open: null, width: DEFAULT_PANEL_WIDTH };

/** The open panel and its width, kept across runs. */
export function usePanelSetting() {
  return useSetting(READER_PANEL, panelSchema, closed);
}
