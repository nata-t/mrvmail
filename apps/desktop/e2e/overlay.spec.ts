import { writeFileSync } from "node:fs";

import { expect, test } from "@playwright/test";
import { PNG } from "pngjs";

// Phase 2.6.4 check: a screenshot of the preview, laid over the preview itself
// in difference mode, must come out fully black. The tests use a short, static
// section: an element screenshot of a stage taller than the window (Colors is
// ≈ 2,500px inside a scrolling pane) is stitched by Playwright and does not
// match itself, although the screen itself shows black.
test("difference mode turns a matching reference black", async ({ page }, testInfo) => {
  await page.goto("/?view=design-preview#radius-shadow");
  await page.getByRole("button", { name: "Overlay" }).click();
  const stage = page.locator("[data-overlay-stage]");

  // ANCHOR: difference_check
  const reference = testInfo.outputPath("stage.png");
  writeFileSync(reference, await stage.screenshot());
  await page.getByLabel("Reference file").setInputFiles(reference);
  await page.getByRole("radio", { name: "difference" }).click();
  await expect(page.locator("[data-overlay-image]")).toHaveJSProperty("complete", true);

  const shot = PNG.sync.read(await stage.screenshot());
  let lit = 0;
  for (let i = 0; i < shot.data.length; i += 4) {
    if (Math.max(shot.data[i] ?? 0, shot.data[i + 1] ?? 0, shot.data[i + 2] ?? 0) > 0) lit++;
  }
  // ANCHOR_END: difference_check
  expect(shot.width * shot.height).toBeGreaterThan(0);
  expect(lit, `${String(lit)} pixels differ`).toBe(0);
});

test("a one-pixel nudge shows up in difference mode", async ({ page }, testInfo) => {
  await page.goto("/?view=design-preview#radius-shadow");
  await page.getByRole("button", { name: "Overlay" }).click();
  const stage = page.locator("[data-overlay-stage]");
  const reference = testInfo.outputPath("stage.png");
  writeFileSync(reference, await stage.screenshot());
  await page.getByLabel("Reference file").setInputFiles(reference);
  await page.getByRole("radio", { name: "difference" }).click();
  await page.locator("body").press("ArrowRight");

  const shot = PNG.sync.read(await stage.screenshot());
  let lit = 0;
  for (let i = 0; i < shot.data.length; i += 4) {
    if (Math.max(shot.data[i] ?? 0, shot.data[i + 1] ?? 0, shot.data[i + 2] ?? 0) > 16) lit++;
  }
  expect(lit).toBeGreaterThan(0);
});
