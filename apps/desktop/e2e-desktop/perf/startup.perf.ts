// B1 and B2 (13-performance-budgets): from the app's process starting to the
// Inbox's first rows on screen (`mrv:first-rows`). Cold is the first launch
// after `just bench-prepare`; warm is the launch right after it.
import { browser } from "@wdio/globals";
import { execSync } from "node:child_process";

import { recordBaseline } from "./baseline";
import { powerState } from "./power";
import { newestPid, processStartMs } from "./process-start";

const APP = "mrvmail-desktop";
/**
 * B1 and B2 budget the app's part: the page starting to load to the first
 * rows (the user's choice, 2026-12-16). The process-start time is recorded
 * beside it; about 0.9 s of it is Tauri and WebKitGTK starting.
 */
const COLD_BUDGET = 600;
const WARM_BUDGET = 400;

interface Launch {
  /** Process start to the first rows on screen. */
  total: number;
  /** Process start to the webview starting to load the page (`timeOrigin`). */
  toPage: number;
  /** Every `mrv:` mark, in ms after the page started loading. */
  marks: Record<string, number>;
}

/** From the newest app process starting to its first rows, and where the time went. */
async function launchToFirstRows(): Promise<Launch> {
  const pid = newestPid(APP);
  if (pid === undefined) throw new Error(`no ${APP} process`);
  const started = processStartMs(pid);
  await browser.waitUntil(
    () => browser.execute(() => performance.getEntriesByName("mrv:first-rows").length > 0),
    { timeout: 60_000, timeoutMsg: "the Inbox never showed rows" },
  );
  const [origin, markAt, marks] = await browser.execute(() => {
    const mark = performance.getEntriesByName("mrv:first-rows").at(0);
    // Repeated marks (`mrv:each:openView`) are counted: `name×3` holds the last time.
    const seen = new Map<string, number>();
    const all = performance
      .getEntriesByType("mark")
      .filter((m) => m.name.startsWith("mrv:"))
      .map((m) => {
        const n = (seen.get(m.name) ?? 0) + 1;
        seen.set(m.name, n);
        return [n > 1 ? `${m.name}×${String(n)}` : m.name, Math.round(m.startTime)] as const;
      });
    return [performance.timeOrigin, mark?.startTime ?? 0, Object.fromEntries(all)] as const;
  });
  return {
    total: Math.round(origin + markAt - started),
    toPage: Math.round(origin - started),
    marks,
  };
}

function describeLaunch(name: string, launch: Launch, budget: number): string {
  const page = String(launch.toPage);
  const app = String(launch.total - launch.toPage);
  const marks = JSON.stringify(launch.marks);
  const met = launch.total - launch.toPage <= budget ? "meets" : "misses";
  return `${name}: ${app} ms from the page loading to the first rows (${met} ${String(budget)}); ${String(launch.total)} ms from process start, ${page} ms of it before the page loads; marks after page load ${marks}`;
}

describe("B1 and B2: start to first rows", () => {
  it("measures a cold launch, then a warm one", async () => {
    if (!process.env.MRV_PERF_FOLDER) throw new Error("set MRV_PERF_FOLDER to the prepared data");
    const cold = await launchToFirstRows();
    await browser.reloadSession();
    const warm = await launchToFirstRows();
    console.log(describeLaunch("B1 cold start", cold, COLD_BUDGET));
    console.log(describeLaunch("B2 warm start", warm, WARM_BUDGET));
    const common = {
      source: `${process.env.MRV_PERF_FOLDER}, process start to mrv:first-rows, ${process.env.MRV_PERF_RELEASE === "1" ? "release" : "debug"} app, WebKitGTK`,
      measured: new Date().toISOString().slice(0, 10),
      commit: execSync("git rev-parse --short HEAD").toString().trim(),
      power: powerState(),
    };
    const entry = (launch: Launch, budget: number) => ({
      app_ms: launch.total - launch.toPage,
      process_ms: launch.total,
      to_page_ms: launch.toPage,
      met: launch.total - launch.toPage <= budget,
    });
    const budget = (ms: number) => `page load to first rows <= ${String(ms)} ms`;
    // Only the release app's numbers count: a debug build's unoptimized core
    // is far slower, so its runs are printed but never recorded.
    if (process.env.MRV_PERF_RELEASE !== "1") return;
    recordBaseline("B1", { ...common, budget: budget(COLD_BUDGET), ...entry(cold, COLD_BUDGET) });
    recordBaseline("B2", { ...common, budget: budget(WARM_BUDGET), ...entry(warm, WARM_BUDGET) });
  });
});
