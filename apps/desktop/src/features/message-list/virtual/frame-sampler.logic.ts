/** WebKitGTK has no long-animation-frame API, so smoothness is measured from
 * the gaps between `requestAnimationFrame` callbacks (13-performance-budgets). */

/** A frame slower than this is a visible hitch (B4: none over 32 ms). */
export const SLOW_FRAME_MS = 32;

export interface FrameStats {
  frames: number;
  /** Frames per second over the whole run. */
  avgFps: number;
  /** The longest gap between two frames, in ms. */
  worstMs: number;
  /** Gaps longer than {@link SLOW_FRAME_MS}. */
  slowFrames: number;
}

// ANCHOR: summarize_frames
/** Sums up frame gaps (ms between consecutive rAF callbacks). */
export function summarizeFrames(deltas: readonly number[]): FrameStats {
  const total = deltas.reduce((sum, delta) => sum + delta, 0);
  return {
    frames: deltas.length,
    avgFps: total > 0 ? Math.round((deltas.length * 1000 * 10) / total) / 10 : 0,
    worstMs: Math.round(Math.max(0, ...deltas) * 10) / 10,
    slowFrames: deltas.filter((delta) => delta > SLOW_FRAME_MS).length,
  };
}
// ANCHOR_END: summarize_frames

/** Whether a run meets B4: 60 fps on average (a 1 fps margin for timer noise) and no slow frame. */
export function meetsB4(stats: FrameStats): boolean {
  return stats.avgFps >= 59 && stats.slowFrames === 0;
}

/**
 * Records frame gaps until the returned function is called, which stops and
 * returns them. `raf` and `now` are injectable for tests.
 */
export function startFrameSampler(
  raf: (callback: (time: number) => void) => number = requestAnimationFrame,
  cancel: (handle: number) => void = cancelAnimationFrame,
): () => number[] {
  const deltas: number[] = [];
  let last: number | null = null;
  let handle = 0;
  const tick = (time: number) => {
    if (last !== null) deltas.push(time - last);
    last = time;
    handle = raf(tick);
  };
  handle = raf(tick);
  return () => {
    cancel(handle);
    return deltas;
  };
}
