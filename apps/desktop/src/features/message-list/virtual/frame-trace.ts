/** What happened in one frame of a traced scroll. */
export interface TracedFrame {
  /** When the frame started, ms since the scroll began. */
  at: number;
  /** Time since the previous frame. */
  ms: number;
  /** Rows that came into the DOM during it. */
  rowsAdded: number;
  /** Pages of rows that arrived from the core during it (`mrv:page` marks). */
  pages: number;
}

// ANCHOR: frame_trace
/**
 * Follows a scroll frame by frame, so a slow frame can be matched to its
 * cause: rows mounting, or a page arriving from the core.
 */
export function startFrameTrace(scroller: HTMLElement) {
  const frames: TracedFrame[] = [];
  const start = performance.now();
  let last = start;
  let rowsAdded = 0;
  const observer = new MutationObserver((records) => {
    for (const record of records) rowsAdded += record.addedNodes.length;
  });
  observer.observe(scroller, { childList: true, subtree: true });
  return {
    frame(now: number) {
      const pages = performance
        .getEntriesByName("mrv:page")
        .filter((mark) => mark.startTime > last && mark.startTime <= now).length;
      frames.push({ at: Math.round(now - start), ms: Math.round(now - last), rowsAdded, pages });
      last = now;
      rowsAdded = 0;
    },
    stop(): TracedFrame[] {
      observer.disconnect();
      return frames;
    },
  };
}
// ANCHOR_END: frame_trace
