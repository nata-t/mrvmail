// 5.5.6: a blocked message loads nothing from the network; "Show once" loads
// its remote content. The image points at mrv-testkit's HTTP probe, which
// counts every request it gets.
import { $, browser } from "@wdio/globals";
import { spawn, type ChildProcess } from "node:child_process";
import path from "node:path";

import { openFixtureMessage, waitForBody } from "./reader.helpers";

const root = path.resolve(import.meta.dirname, "../../..");
/** The port in `fixtures/reader-e2e/03-remote.eml`. */
const COUNT_URL = "http://127.0.0.1:47321/__count";

let probe: ChildProcess | undefined;

async function requests(): Promise<number> {
  return Number(await (await fetch(COUNT_URL)).text());
}

async function startProbe(): Promise<void> {
  probe = spawn("cargo", ["run", "-q", "-p", "mrv-testkit", "--bin", "http-probe", "47321"], {
    cwd: root,
    stdio: "inherit",
  });
  await browser.waitUntil(
    async () => {
      try {
        return (await requests()) === 0;
      } catch {
        return false; // Not listening yet.
      }
    },
    { timeout: 120_000, interval: 500, timeoutMsg: "the HTTP probe never started" },
  );
}

describe("remote content", () => {
  before(startProbe);
  after(() => {
    probe?.kill();
  });

  // ANCHOR: no_leak
  it("loads nothing until Show once", async () => {
    await openFixtureMessage("E2E remote");
    const banner = $('[role="status"][aria-label="Remote content blocked"]');
    await banner.waitForDisplayed({ timeout: 10_000 });
    expect(await banner.getText()).toContain("1 item");
    // Give a stray load every chance to happen.
    await browser.pause(1500);
    expect(await requests()).toBe(0);

    await banner.$("button=Show once").click();
    await banner.waitForDisplayed({ reverse: true, timeout: 10_000 });
    await waitForBody();
    await browser.waitUntil(async () => (await requests()) === 1, {
      timeout: 10_000,
      timeoutMsg: "Show once didn't load the image",
    });
    await browser.pause(1000);
    expect(await requests()).toBe(1);
  });
  // ANCHOR_END: no_leak
});
