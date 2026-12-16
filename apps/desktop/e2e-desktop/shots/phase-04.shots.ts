// Screenshots for the Phase 4 learning site, taken in the real app over an
// imported corpus: `just learn-shots-04` (MRV_PERF_FOLDER names the data).
import { $, $$, browser } from "@wdio/globals";
import path from "node:path";

const OUT = path.resolve(import.meta.dirname, "../../../../learn/phase-04/src/images");

async function shot(name: string): Promise<void> {
  // No tooltip: the pointer away from the header, and the menu button unfocused.
  await browser.execute(() => {
    if (document.activeElement instanceof HTMLButtonElement) document.activeElement.blur();
  });
  await browser.action("pointer").move({ x: 1000, y: 700 }).perform();
  await browser.pause(800);
  await browser.saveScreenshot(path.join(OUT, `${name}.png`));
}

/** Picks a radio item in the list header's "Sort and view" menu. */
async function chooseInSortMenu(label: string): Promise<void> {
  await $('button[aria-label="Sort and view"]').click();
  await $(`//*[@role="menuitemradio"][normalize-space()="${label}"]`).click();
  await browser.waitUntil(async () => (await $$('[role="menu"]').length) === 0);
}

async function waitForRows(): Promise<void> {
  await browser.waitUntil(
    () =>
      browser.execute(
        () => document.querySelectorAll('[data-virtual-list] [role="option"]').length > 0,
      ),
    { timeout: 60_000 },
  );
}

/** Scrolls the list so row `index` is at the top, and waits for its page. */
async function scrollToRow(index: number): Promise<void> {
  await browser.execute((index: number) => {
    const list = document.querySelector<HTMLElement>("[data-virtual-list]");
    const height = Number.parseFloat(
      getComputedStyle(document.documentElement).getPropertyValue("--row-height"),
    );
    if (list) list.scrollTop = index * height;
  }, index);
  await browser.pause(1500);
}

describe("Phase 4 screenshots", () => {
  it("captures the list, threads, date groups and the import dialog", async () => {
    await browser.setWindowSize(1280, 800);
    await waitForRows();
    await shot("list-100k");

    await chooseInSortMenu("Threaded");
    await waitForRows();
    await browser.keys("*");
    await waitForRows();
    await shot("threads");
    await browser.keys("\\");

    await chooseInSortMenu("Date");
    await chooseInSortMenu("Group by sort");
    await waitForRows();
    // Show where one year's group ends and the next begins.
    const firstGroup = await browser.execute(
      () =>
        document.querySelector('[data-slot="group-header"] span:last-child')?.textContent ?? "0",
    );
    await scrollToRow(Number(firstGroup) - 6);
    await shot("date-groups");
    await chooseInSortMenu("Unthreaded");

    await browser.keys(["Control", "k"]);
    await browser.keys("Import mail");
    await browser.keys("Enter");
    await $('//*[@role="dialog"][.//h2[normalize-space()="Import mail"]]').waitForDisplayed();
    await shot("import-dialog");
  });
});
