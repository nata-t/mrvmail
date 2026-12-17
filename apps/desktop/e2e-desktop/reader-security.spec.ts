// 5.3.8: a hostile message runs nothing, can't reach the app's IPC bridge or
// DOM, and its javascript: links do nothing (decision 0010).
import { $, browser } from "@wdio/globals";

import { inFrame, openFixtureMessage } from "./reader.helpers";

describe("the message frame", () => {
  before(async () => {
    await openFixtureMessage("E2E hostile");
  });

  it("runs none of the message's scripts", async () => {
    await browser.pause(500);
    // WebDriver hands `undefined` back as `null`.
    const app = await browser.execute(() => (window as { __mrvPwned?: string }).__mrvPwned ?? null);
    const frame = await inFrame(() => (window as { __mrvPwned?: string }).__mrvPwned ?? null);
    expect(app).toBeNull();
    expect(frame).toBeNull();
    const left = await inFrame(() => ({
      onerror: document.querySelector("[onerror]") !== null,
      scripts: document.querySelectorAll("script").length,
      frames: document.querySelectorAll("iframe, form, svg").length,
      text: document.querySelector("p")?.textContent ?? "",
    }));
    // The only script is the height reporter.
    expect(left).toEqual({ onerror: false, scripts: 1, frames: 0, text: "Hostile body" });
  });

  it("has no Tauri bridge and no way into the app", async () => {
    const reach = await inFrame(() => {
      const w = window as { __TAURI_INTERNALS__?: unknown; __TAURI__?: unknown };
      let parentDom = "reachable";
      try {
        parentDom = window.parent.document.title;
      } catch {
        parentDom = "blocked";
      }
      let storage = "available";
      try {
        localStorage.getItem("x");
      } catch {
        storage = "blocked";
      }
      return {
        internals: typeof w.__TAURI_INTERNALS__,
        tauri: typeof w.__TAURI__,
        parentDom,
        storage,
        origin: window.origin,
      };
    });
    expect(reach).toEqual({
      internals: "undefined",
      tauri: "undefined",
      parentDom: "blocked",
      storage: "blocked",
      origin: "null",
    });
  });

  it("makes javascript: links inert", async () => {
    const href = await inFrame(() => {
      // The sanitizer keeps no `id`s; the link is the only one.
      const link = [...document.querySelectorAll<HTMLAnchorElement>("a")].find(
        (a) => a.textContent === "click me",
      );
      link?.click();
      return link?.getAttribute("href") ?? null;
    });
    expect(href).toBeNull();
    await browser.pause(300);
    expect(
      await browser.execute(() => (window as { __mrvPwned?: string }).__mrvPwned ?? null),
    ).toBeNull();
    expect(await $('iframe[title="Message body"]').isExisting()).toBe(true);
  });
});
