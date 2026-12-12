import { useCallback, useEffect, useRef } from "react";
import { z } from "zod";

import { useSetting } from "@/shared/core-client";

const pixels = z.number().positive().nullable();

/**
 * `ui.panes`, in pixels; `null` means "use the default". The reader has no
 * entry: it takes whatever the others leave. As in Thunderbird, sizes are
 * global, shared by every mail tab; which panes show is per tab.
 */
const paneSizesSchema = z.object({
  sidebarWidth: pixels,
  /** The list beside the reader (split-vertical). */
  listWidth: pixels,
  /** The list above the reader (split-horizontal). */
  listHeight: pixels,
});

export type PaneSizes = z.infer<typeof paneSizesSchema>;
export type PaneSize = keyof PaneSizes;

const defaultSizes: PaneSizes = { sidebarWidth: null, listWidth: null, listHeight: null };

/** Quiet time after a resize before it is saved. */
export const PANE_SAVE_DELAY_MS = 300;

// ANCHOR: use_pane_sizes
/**
 * The saved pane sizes, and `resized(pane, px)` to report a size the user
 * chose. Reports are merged and saved 300 ms after the last one, or at once
 * when the layout unmounts.
 */
export function usePaneSizes() {
  const [sizes, setSizes, { isLoading }] = useSetting("ui.panes", paneSizesSchema, defaultSizes);
  const saved = useRef(sizes);
  const pending = useRef<Partial<PaneSizes>>({});
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => {
    saved.current = sizes;
  }, [sizes]);
  const flush = useCallback(() => {
    clearTimeout(timer.current);
    timer.current = undefined;
    if (Object.keys(pending.current).length === 0) return;
    setSizes({ ...saved.current, ...pending.current });
    pending.current = {};
  }, [setSizes]);
  const resized = useCallback(
    (pane: PaneSize, px: number) => {
      pending.current = { ...pending.current, [pane]: Math.round(px) };
      clearTimeout(timer.current);
      timer.current = setTimeout(flush, PANE_SAVE_DELAY_MS);
    },
    [flush],
  );
  useEffect(() => flush, [flush]);
  return { sizes, isLoading, resized };
}
// ANCHOR_END: use_pane_sizes
