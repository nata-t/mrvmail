import { expect, test, type Page } from "@playwright/test";

function statusRow(page: Page) {
  return page.getByRole("button", { name: /^Sync status:/ });
}

// ANCHOR: sync_status_e2e
test("the footer says up to date, syncs on request with progress, and comes back", async ({
  page,
}) => {
  await page.goto("/");
  await expect(statusRow(page)).toHaveAttribute("data-sync-state", "up_to_date");
  await expect(statusRow(page)).toContainText("Up to date");
  await statusRow(page).click();
  const popover = page.getByRole("region", { name: "Sync status" });
  await expect(popover.getByRole("listitem")).toHaveCount(2);
  await popover.getByRole("button", { name: "Sync now" }).first().click();
  // The demo plays three progress reports; the last one completes the folder.
  await expect(statusRow(page)).toHaveAttribute("data-sync-state", "up_to_date");
});
// ANCHOR_END: sync_status_e2e

test("offline shows in the footer with the error in the tooltip", async ({ page }) => {
  await page.goto("/?sync=offline");
  await expect(statusRow(page)).toHaveAttribute("data-sync-state", "offline");
  await expect(statusRow(page)).toContainText("Offline");
  await statusRow(page).hover();
  await expect(page.getByRole("tooltip")).toContainText("connection refused");
});

test("a folder error shows as a sync problem", async ({ page }) => {
  await page.goto("/?sync=error");
  await expect(statusRow(page)).toHaveAttribute("data-sync-state", "error");
  await expect(statusRow(page)).toContainText("Sync problem");
  await statusRow(page).click();
  await expect(page.getByRole("region", { name: "Sync status" })).toContainText("LIMIT");
});
