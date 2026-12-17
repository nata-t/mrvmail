// 5.8.2: Ctrl+O opens the selected message in a window of its own, which
// shows only the reader and may call only the reader's commands
// (capabilities/reader-window.json); closing it leaves the app as it was.
import { $, browser } from "@wdio/globals";

import { openFixtureMessage, waitForBody } from "./reader.helpers";

/** Calls a command from the page; resolves to "ok" or the error text. */
async function tryCommand(command: string, args: Record<string, unknown> = {}): Promise<string> {
  return browser.execute(
    async (name: string, payload: Record<string, unknown>) => {
      const internals = (
        window as unknown as {
          __TAURI_INTERNALS__: { invoke: (c: string, a: unknown) => Promise<unknown> };
        }
      ).__TAURI_INTERNALS__;
      try {
        await internals.invoke(name, payload);
        return "ok";
      } catch (error: unknown) {
        return String(error);
      }
    },
    command,
    args,
  );
}

describe("reader window", () => {
  it("opens with Ctrl+O, holds only the reader's commands, and closes", async () => {
    await openFixtureMessage("E2E links");
    const main = await browser.getWindowHandle();
    await browser.keys(["Control", "o"]);
    await browser.waitUntil(async () => (await browser.getWindowHandles()).length === 2, {
      timeout: 15_000,
      timeoutMsg: "no reader window opened",
    });
    const reader = (await browser.getWindowHandles()).find((h) => h !== main) ?? "";
    await browser.switchToWindow(reader);
    await $('//h1[normalize-space()="E2E links"]').waitForDisplayed({ timeout: 30_000 });
    await waitForBody();
    expect(await $('[role="tab"]').isExisting()).toBe(false);

    const id = new URL(await browser.getUrl()).searchParams.get("message");
    expect(await tryCommand("get_message", { id: Number(id) })).toBe("ok");
    expect(await tryCommand("list_folders")).toMatch(/not allowed/i);
    expect(await tryCommand("start_import", { source: { kind: "Eml", path: "/" } })).toMatch(
      /not allowed/i,
    );

    await browser.closeWindow();
    await browser.switchToWindow(main);
    expect(await browser.getWindowHandles()).toEqual([main]);
    await $('[role="tab"]').waitForDisplayed();
  });
});
