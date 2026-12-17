// 5.3.7: a link in a message opens in the system handler; the app never
// navigates away from its own page.
import { $, browser } from "@wdio/globals";
import { readFileSync } from "node:fs";

import { inFrame, openFixtureMessage } from "./reader.helpers";

describe("links in messages", () => {
  it("never navigate the app", async () => {
    await openFixtureMessage("E2E links");
    const appUrl = await browser.getUrl();
    const windows = await browser.getWindowHandles();
    // Real clicks (a user gesture), as a script's click() opens no popup.
    await browser.switchFrame($('iframe[title="Message body"]'));
    await $('a[href^="https:"]').click();
    await $('a[href^="mailto:"]').click();
    await browser.switchFrame(null);
    await browser.pause(1000);
    expect(await browser.getUrl()).toBe(appUrl);
    // Both went to the system handler (recorded instead, under test).
    const opened = readFileSync(process.env.MRV_E2E_OPENED ?? "", "utf8")
      .trim()
      .split("\n");
    expect(opened.sort()).toEqual(["https://example.invalid/page", "mailto:ana@example.invalid"]);
    expect(await browser.getWindowHandles()).toEqual(windows);
    // The sanitizer keeps no `id`s, so links are found by their href. They
    // were rewritten to open outside, with no referrer.
    const rel = await inFrame(
      () => document.querySelector('a[href^="https:"]')?.getAttribute("rel") ?? "",
    );
    expect(rel).toBe("noopener noreferrer");
  });
});
