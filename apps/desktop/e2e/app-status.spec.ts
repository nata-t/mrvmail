import { expect, test } from "@playwright/test";

test("settings → About shows the Core status card with fixture values", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("tab", { name: "Inbox" })).toBeVisible();
  await expect(page.getByText("Core status")).toHaveCount(0);
  await page.keyboard.press("Control+Comma");
  await page
    .getByRole("navigation", { name: "Settings pages" })
    .getByRole("button", { name: "About" })
    .click();
  await expect(page.getByText("Core status")).toBeVisible();
  await expect(page.getByText("0.1.0-mock")).toBeVisible();
  await expect(page.getByText("/mock/app.mrvmail.desktop")).toBeVisible();
});
