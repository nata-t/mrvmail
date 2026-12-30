// 10.5.4: with "Close to tray" on, closing the main window hides it and the
// app keeps running. Needs a StatusNotifierItem host on the session bus (the
// close only hides when the tray icon can bring the window back), so it is
// skipped where there is none, such as a headless CI session.
import { spawnSync } from "node:child_process";

import { $, browser } from "@wdio/globals";

function trayHostRunning(): boolean {
  const names = spawnSync("busctl", ["--user", "list"], { encoding: "utf8" });
  return names.status === 0 && names.stdout.includes("org.kde.StatusNotifierWatcher");
}

/** Invokes a command from the page and resolves to its answer. */
async function invoke(command: string, args: Record<string, unknown> = {}): Promise<unknown> {
  return browser.execute(
    async (name: string, payload: Record<string, unknown>) => {
      const internals = (
        window as unknown as {
          __TAURI_INTERNALS__: { invoke: (c: string, a: unknown) => Promise<unknown> };
        }
      ).__TAURI_INTERNALS__;
      return internals.invoke(name, payload);
    },
    command,
    args,
  );
}

const describeWithTray = trayHostRunning() ? describe : describe.skip;

describeWithTray("close to tray", () => {
  it("hides the main window instead of closing it", async () => {
    await $('[role="tab"]').waitForDisplayed({ timeout: 60_000 });
    const main = await browser.getWindowHandle();
    expect(await invoke("plugin:window|is_visible", { label: "main" })).toBe(true);
    await invoke("settings_set", { scope: "app", key: "general.close_to_tray", value: true });

    // What Tauri sends the page when the title bar's close button is pressed
    // (WebDriver's own close destroys the page without asking it).
    await invoke("plugin:event|emit_to", {
      target: { kind: "AnyLabel", label: "main" },
      event: "tauri://close-requested",
      payload: null,
    });

    await browser.waitUntil(
      async () => (await invoke("plugin:window|is_visible", { label: "main" })) === false,
      { timeout: 15_000, timeoutMsg: "the main window is still showing" },
    );
    expect(await browser.getWindowHandles()).toEqual([main]);
    // The page is alive: the core still answers.
    expect(await invoke("close_to_tray")).toBe(true);
  });
});
