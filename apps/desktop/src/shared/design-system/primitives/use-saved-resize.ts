import { useCallback, useRef } from "react";

/**
 * Wires one panel to `save`: the panel reports its size as it changes, and
 * its group says when a layout change is finished. Only changes the user made
 * (dragging or the keyboard) are saved, as Thunderbird saves a splitter size
 * on `splitter-resized`: a window too small for the minimums never
 * overwrites the sizes the user chose.
 */
export function useSavedResize(save: (px: number) => void) {
  const latest = useRef<number | null>(null);
  const onResize = useCallback((size: { inPixels: number }) => {
    latest.current = size.inPixels;
  }, []);
  const onLayoutChanged = useCallback(
    (_layout: unknown, meta: { isUserInteraction: boolean }) => {
      if (meta.isUserInteraction && latest.current !== null) {
        save(latest.current);
      }
    },
    [save],
  );
  return { onResize, onLayoutChanged };
}
