import { expect, test, type Page } from "@playwright/test";

// Phase 3.7.6: the app shell (tab bar, sidebar, message list, reader) and the
// settings tab, in light and dark. The list shows times relative to "now", so
// the clock is pinned to the demo data's DEMO_NOW (demo-mail.fixtures.ts).
const DEMO_NOW = Date.UTC(2026, 11, 1, 9, 30);
const schemes = ["light", "dark"] as const;

async function openShell(page: Page) {
  await page.clock.setFixedTime(DEMO_NOW);
  await page.goto("/");
  await page.getByRole("listbox", { name: "Messages" }).getByRole("option").first().waitFor();
  await page.waitForLoadState("networkidle");
  await page.waitForFunction(() => document.fonts.status === "loaded");
}

/** Moves the pointer off every control, so no hover state is in the shot. */
async function parkPointer(page: Page) {
  await page.mouse.move(1279, 799);
}

for (const scheme of schemes) {
  test.describe(`${scheme} theme`, () => {
    test.use({ colorScheme: scheme });

    test("mail tab with a message open", async ({ page }) => {
      await openShell(page);
      await page.getByRole("listbox", { name: "Messages" }).getByRole("option").nth(1).click();
      await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
      // The conversation's open cards each show their body once its frame
      // reports its height.
      const frames = page.getByTitle("Message body");
      await expect(frames.first()).toBeVisible();
      for (const frame of await frames.all()) {
        await expect(frame).toHaveAttribute("data-status", "ready");
      }
      await parkPointer(page);
      await expect(page).toHaveScreenshot(`app-shell-mail-${scheme}.png`);
    });

    test("settings tab", async ({ page }) => {
      await openShell(page);
      await page.keyboard.press("Control+Comma");
      await page.getByRole("button", { name: "Appearance" }).click();
      await expect(page.getByRole("heading", { level: 1, name: "Appearance" })).toBeVisible();
      await parkPointer(page);
      await expect(page).toHaveScreenshot(`app-shell-settings-${scheme}.png`);
    });
  });
}
