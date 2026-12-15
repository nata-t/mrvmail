// B4 (13-performance-budgets): scroll the message list for 10 s in the real
// WebKitGTK window and report average fps and the worst frame.
import { browser } from "@wdio/globals";
import { execSync } from "node:child_process";

import type { FrameStats } from "../../src/features/message-list/virtual/frame-sampler.logic";
import { recordBaseline } from "./baseline";

const SCROLL_MS = 10_000;
/** Three rows a frame: a brisk fling, so every frame lays out new rows. */
const PX_PER_FRAME = 120;

interface PerfWindow {
  mrvPerf?: { scrollFor: (ms: number, px: number) => Promise<FrameStats> };
}

describe("B4: scrolling the message list", () => {
  it("scrolls 200k synthetic rows for 10 s", async () => {
    await browser.url("http://localhost:1420/?perf=list");
    await browser.waitUntil(() =>
      browser.execute(() => (window as PerfWindow).mrvPerf !== undefined),
    );
    const stats = await browser.execute(
      (ms: number, px: number) => {
        const harness = (window as PerfWindow).mrvPerf;
        if (!harness) throw new Error("no perf harness on the page");
        return harness.scrollFor(ms, px);
      },
      SCROLL_MS,
      PX_PER_FRAME,
    );
    const met = stats.avgFps >= 59 && stats.slowFrames === 0;
    console.log(
      `B4: ${String(stats.avgFps)} fps average, worst frame ${String(stats.worstMs)} ms, ` +
        `${String(stats.slowFrames)} of ${String(stats.frames)} frames over 32 ms ` +
        `(${met ? "meets" : "misses"} 60 fps, no frame > 32 ms)`,
    );
    recordBaseline("B4", {
      budget: "60 fps, no frame > 32 ms",
      source: "?perf=list: 200,000 synthetic rows, debug build, WebKitGTK",
      measured: new Date().toISOString().slice(0, 10),
      commit: execSync("git rev-parse --short HEAD").toString().trim(),
      scroll: { ms: SCROLL_MS, px_per_frame: PX_PER_FRAME },
      avg_fps: stats.avgFps,
      worst_frame_ms: stats.worstMs,
      slow_frames: stats.slowFrames,
      frames: stats.frames,
      met,
    });
  });
});
