import { expect, test, type Page } from "@playwright/test";

// Phase 2.7.1: any visual change to the design system fails one of these
// screenshots. Each section of the Design Preview is shot in light and dark
// (the theme follows the emulated color scheme), one window at a time down its
// scrolling pane: element shots taller than the window are stitched and don't
// match themselves (see overlay.spec.ts).
//
// The Library is left out: its thumbnails come from a gitignored cache, so it
// differs from one machine to the next. The first test keeps this list in step
// with the preview's nav.
const sections = [
  { id: "colors", label: "Colors" },
  { id: "type", label: "Type" },
  { id: "space", label: "Space" },
  { id: "radius-shadow", label: "Radius & Shadow" },
  { id: "motion", label: "Motion" },
  { id: "icons", label: "Icons" },
  { id: "illustrations", label: "Illustrations" },
  { id: "primitives", label: "Primitives" },
  { id: "mail-blocks", label: "Mail blocks" },
];
const leftOut = ["library"];
const schemes = ["light", "dark"] as const;

test("covers every section in the preview's nav", async ({ page }) => {
  await page.goto("/?view=design-preview");
  const ids = await page
    .locator('nav a[href^="#"]')
    .evaluateAll((anchors) => anchors.map((a) => a.getAttribute("href")?.slice(1) ?? ""));
  expect(ids.sort()).toEqual([...sections.map((s) => s.id), ...leftOut].sort());
});

/** Waits until fonts, images and the lazily loaded illustrations are in. */
async function settle(page: Page) {
  await page.waitForLoadState("networkidle");
  await page.waitForFunction(() => {
    const drawings = [...document.querySelectorAll("[data-illustration]")];
    const images = [...document.querySelectorAll("img")];
    return (
      document.fonts.status === "loaded" &&
      drawings.every((drawing) => drawing.querySelector("svg") !== null) &&
      images.every((image) => image.complete)
    );
  });
}

// ANCHOR: visual_test
for (const scheme of schemes) {
  test.describe(`${scheme} theme`, () => {
    test.use({ colorScheme: scheme });

    for (const section of sections) {
      test(section.label, async ({ page }) => {
        await page.goto(`/?view=design-preview#${section.id}`);
        const pane = page.getByRole("main", { name: section.label });
        await expect(pane).toBeVisible();
        await settle(page);

        const { scrollHeight, clientHeight } = await pane.evaluate((el) => ({
          scrollHeight: el.scrollHeight,
          clientHeight: el.clientHeight,
        }));
        const windows = Math.ceil(scrollHeight / clientHeight);
        for (let i = 0; i < windows; i++) {
          await pane.evaluate((el, top) => {
            el.scrollTop = top;
          }, i * clientHeight);
          await expect(page).toHaveScreenshot([scheme, `${section.id}-${String(i + 1)}.png`]);
        }
      });
    }
  });
}
// ANCHOR_END: visual_test
