import { browser } from "@wdio/globals";

import type { FrameStats } from "../../src/features/message-list/virtual/frame-sampler.logic";

interface PerfWindow {
  mrvPerf?: {
    scrollFor: (ms: number, px: number) => Promise<FrameStats>;
    idleFor: (ms: number) => Promise<FrameStats>;
    lastDeltas: () => number[];
    slowFrames: (ms: number) => unknown[];
  };
}

/** One scroll run, with where its slow frames fell and how frame gaps spread. */
export interface ScrollRun extends FrameStats {
  frame_gaps: Record<string, number>;
  slow_frame_positions: number[];
}

/** Frame gaps bucketed by refresh interval, to see where time went. */
function histogram(deltas: readonly number[]): Record<string, number> {
  const buckets = { "<=17ms": 0, "17-25ms": 0, "25-32ms": 0, ">32ms": 0 };
  for (const d of deltas) {
    if (d <= 17) buckets["<=17ms"] += 1;
    else if (d <= 25) buckets["17-25ms"] += 1;
    else if (d <= 32) buckets["25-32ms"] += 1;
    else buckets[">32ms"] += 1;
  }
  return buckets;
}

/**
 * Opens the synthetic page (`list`) or the real app on its data folder
 * (`folder`), and waits until the list shows rows.
 */
export async function openPerfPage(mode: "list" | "folder"): Promise<void> {
  await browser.url(`http://localhost:1420/?perf=${mode}`);
  await browser.waitUntil(
    () =>
      browser.execute(
        () =>
          (window as PerfWindow).mrvPerf !== undefined &&
          document.querySelectorAll('[data-virtual-list] [role="option"]').length > 0,
      ),
    { timeout: 30_000 },
  );
}

/** Scrolls for `ms` at `px` per frame through the page's harness. */
export async function scrollOnce(ms: number, px: number): Promise<ScrollRun> {
  const stats = await browser.execute(
    (ms: number, px: number) => {
      const harness = (window as PerfWindow).mrvPerf;
      if (!harness) throw new Error("no perf harness on the page");
      return harness.scrollFor(ms, px);
    },
    ms,
    px,
  );
  const deltas = await browser.execute(() => (window as PerfWindow).mrvPerf?.lastDeltas() ?? []);
  return {
    ...stats,
    frame_gaps: histogram(deltas),
    slow_frame_positions: deltas.flatMap((d, i) => (d > 32 ? [i] : [])),
  };
}

/** Frames with nothing moving: the most this window can do. */
export async function idleBaseline(ms: number): Promise<FrameStats | undefined> {
  return browser.execute((ms: number) => (window as PerfWindow).mrvPerf?.idleFor(ms), ms);
}

/** The last run's slow frames (over `ms`), with rows added and pages arrived in each. */
export async function slowFrames(ms: number): Promise<unknown[]> {
  return browser.execute((ms: number) => (window as PerfWindow).mrvPerf?.slowFrames(ms) ?? [], ms);
}
