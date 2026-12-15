import { useEffect, useRef } from "react";

import type { ViewHandle } from "@/shared/core-client";

/** The mark the B1 and B4 scripts read (13-performance-budgets). */
export const FIRST_ROWS_MARK = "mrv:first-rows";

// ANCHOR: first_rows_mark
/**
 * Marks the moment a view's first rows are on screen: once per opened view,
 * on the frame after they arrive, so the mark lands after the paint.
 */
export function useFirstRowsMark(handle: ViewHandle | null, hasRows: boolean): void {
  const marked = useRef<ViewHandle | null>(null);
  useEffect(() => {
    if (handle === null || !hasRows || marked.current === handle) return undefined;
    marked.current = handle;
    const frame = requestAnimationFrame(() => {
      performance.mark(FIRST_ROWS_MARK, { detail: { view: handle } });
    });
    return () => {
      cancelAnimationFrame(frame);
    };
  }, [handle, hasRows]);
}
// ANCHOR_END: first_rows_mark
