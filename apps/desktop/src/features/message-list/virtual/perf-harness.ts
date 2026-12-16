import { startFrameSampler, summarizeFrames, type FrameStats } from "./frame-sampler.logic";
import { startFrameTrace, type TracedFrame } from "./frame-trace";

/** What the perf scripts call in the page (`window.mrvPerf`). */
export interface PerfHarness {
  /** Scrolls the list for `ms`, `pxPerFrame` each frame, bouncing at the ends. */
  scrollFor: (ms: number, pxPerFrame: number) => Promise<FrameStats>;
  /** Samples frames with nothing moving: the most the window can do. */
  idleFor: (ms: number) => Promise<FrameStats>;
  /** Every frame gap of the last run, in ms, for a histogram. */
  lastDeltas: () => number[];
  /** The last run's frames slower than `ms`, with what happened in them. */
  slowFrames: (ms: number) => TracedFrame[];
}

declare global {
  interface Window {
    mrvPerf?: PerfHarness;
  }
}

// ANCHOR: scroll_for
/**
 * Scrolls `scroller` like a steady fling while sampling frame gaps. Each frame
 * moves the list, so every frame has to lay out and paint new rows.
 */
let lastRun: number[] = [];
let lastTrace: TracedFrame[] = [];

export function scrollFor(scroller: HTMLElement, ms: number, pxPerFrame: number) {
  return new Promise<FrameStats>((resolve) => {
    const stop = startFrameSampler();
    const trace = startFrameTrace(scroller);
    const end = performance.now() + ms;
    let direction = 1;
    const step = (time: number) => {
      trace.frame(time);
      if (time >= end) {
        lastTrace = trace.stop();
        lastRun = stop();
        resolve(summarizeFrames(lastRun));
        return;
      }
      const max = scroller.scrollHeight - scroller.clientHeight;
      const next = scroller.scrollTop + direction * pxPerFrame;
      if (next <= 0 || next >= max) direction = -direction;
      scroller.scrollTop = Math.min(max, Math.max(0, next));
      requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  });
}
// ANCHOR_END: scroll_for

function idleFor(ms: number) {
  return new Promise<FrameStats>((resolve) => {
    const stop = startFrameSampler();
    setTimeout(() => {
      lastRun = stop();
      resolve(summarizeFrames(lastRun));
    }, ms);
  });
}

/** Puts the harness on `window` for the WebdriverIO script. */
export function installPerfHarness(scroller: () => HTMLElement | null): () => void {
  window.mrvPerf = {
    scrollFor: (ms, pxPerFrame) => {
      const element = scroller();
      if (!element) return Promise.reject(new Error("the list isn't on screen"));
      return scrollFor(element, ms, pxPerFrame);
    },
    idleFor,
    lastDeltas: () => lastRun,
    slowFrames: (ms) => lastTrace.filter((frame) => frame.ms > ms),
  };
  return () => {
    delete window.mrvPerf;
  };
}
