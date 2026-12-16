// B1 and B2 (13-performance-budgets): from the app's process starting to the
// Inbox's first rows on screen (`mrv:first-rows`). Cold is the first launch
// after `just bench-prepare`; warm is the launch right after it.
import { browser } from "@wdio/globals";
import { execSync } from "node:child_process";

import { recordBaseline } from "./baseline";
import { powerState } from "./power";
import { newestPid, processStartMs } from "./process-start";

const APP = "mrvmail-desktop";

interface Launch {
  /** Process start to the first rows on screen. */
  total: number;
  /** Process start to the webview starting to load the page (`timeOrigin`). */
  toPage: number;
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
  const [origin, markAt] = await browser.execute(() => {
    const mark = performance.getEntriesByName("mrv:first-rows").at(0);
    return [performance.timeOrigin, mark?.startTime ?? 0] as const;
  });
  return { total: Math.round(origin + markAt - started), toPage: Math.round(origin - started) };
}

function describeLaunch(name: string, launch: Launch, budget: number): string {
  const page = String(launch.toPage);
  const app = String(launch.total - launch.toPage);
  return `${name}: ${String(launch.total)} ms (budget ${String(budget)}): ${page} ms to the page loading, ${app} ms from there to the first rows`;
}

describe("B1 and B2: start to first rows", () => {
  it("measures a cold launch, then a warm one", async () => {
    if (!process.env.MRV_PERF_FOLDER) throw new Error("set MRV_PERF_FOLDER to the prepared data");
    const cold = await launchToFirstRows();
    await browser.reloadSession();
    const warm = await launchToFirstRows();
    console.log(describeLaunch("B1 cold start", cold, 1000));
    console.log(describeLaunch("B2 warm start", warm, 500));
    const common = {
      source: `${process.env.MRV_PERF_FOLDER}, process start to mrv:first-rows, production React build, WebKitGTK`,
      measured: new Date().toISOString().slice(0, 10),
      commit: execSync("git rev-parse --short HEAD").toString().trim(),
      power: powerState(),
    };
    const entry = (launch: Launch, budget: number) => ({
      ms: launch.total,
      to_page_ms: launch.toPage,
      met: launch.total <= budget,
    });
    recordBaseline("B1", { ...common, budget: "cold start <= 1.0 s", ...entry(cold, 1000) });
    recordBaseline("B2", { ...common, budget: "warm start <= 0.5 s", ...entry(warm, 500) });
  });
});
