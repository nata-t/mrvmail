// B4 (13-performance-budgets): scroll the message list in the real WebKitGTK
// window and report average fps and the worst frame. A desktop with other
// apps running varies a lot between runs, so it scrolls several times and the
// median run counts.
import { execSync } from "node:child_process";

import { meetsB4, meetsB4b } from "../../src/features/message-list/virtual/frame-sampler.logic";
import { recordBaseline } from "./baseline";
import { idleBaseline, openPerfPage, scrollOnce, slowFrames, type ScrollRun } from "./page";
import { powerState } from "./power";

const SCROLL_MS = 10_000;
/** Three rows a frame: a brisk fling, so every frame lays out new rows. */
const PX_PER_FRAME = 120;
const RUNS = Number(process.env.MRV_PERF_RUNS ?? 3);
const react = process.env.MRV_PERF_REACT === "development" ? "development" : "production";
/** `MRV_PERF_FOLDER` scrolls the real list on that data folder; else the synthetic page. */
const folder = process.env.MRV_PERF_FOLDER;
const mode = folder ? "folder" : "list";
const source = folder
  ? `the Inbox of ${folder} in the real app`
  : "?perf=list: 200,000 synthetic rows";

function describeRun(run: ScrollRun): string {
  return (
    `${String(run.avgFps)} fps average, worst frame ${String(run.worstMs)} ms, ` +
    `${String(run.slowFrames)} of ${String(run.frames)} frames over 32 ms`
  );
}

describe("B4: scrolling the message list", () => {
  it(`scrolls ${source} for 10 s, ${String(RUNS)} times`, async () => {
    await openPerfPage(mode);
    const runs: ScrollRun[] = [];
    for (let i = 0; i < RUNS; i += 1) {
      const run = await scrollOnce(SCROLL_MS, PX_PER_FRAME);
      console.log(`B4 run ${String(i + 1)}: ${describeRun(run)}`);
      console.log(
        `B4 run ${String(i + 1)} frames over 25 ms: ${JSON.stringify(await slowFrames(25))}`,
      );
      runs.push(run);
    }
    const median = [...runs].sort((a, b) => a.avgFps - b.avgFps).at(Math.floor(runs.length / 2));
    if (!median) throw new Error("no runs");
    const idle = await idleBaseline(3_000);
    const power = powerState();
    // On battery without the performance profile, the softer B4b applies.
    const saving = power.on_ac === false && power.profile !== "performance";
    const budget = !folder ? "B4_synthetic" : saving ? "B4b" : "B4";
    const met = budget === "B4b" ? meetsB4b(median, runs) : meetsB4(median);
    console.log(`B4 idle baseline (nothing moving): ${JSON.stringify(idle)}`);
    console.log(`B4 median: ${describeRun(median)} (${met ? "meets" : "misses"} ${budget})`);
    // The real list on imported mail is B4 (B4b on battery); the synthetic page is kept beside it.
    recordBaseline(budget, {
      budget:
        budget === "B4b"
          ? "median run >= 50 fps, no frame > 66 ms in any run"
          : "60 fps, no frame > 32 ms",
      source: `${source}, ${react} React build, WebKitGTK`,
      measured: new Date().toISOString().slice(0, 10),
      commit: execSync("git rev-parse --short HEAD").toString().trim(),
      scroll: { ms: SCROLL_MS, px_per_frame: PX_PER_FRAME, runs: RUNS },
      power,
      median,
      runs,
      idle_baseline: idle,
      met,
    });
  });
});
