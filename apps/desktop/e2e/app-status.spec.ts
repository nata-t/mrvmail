import { expect, test } from "@playwright/test";

test("browser mode shows the Core status card with fixture values", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByText("Core status")).toBeVisible();
  await expect(page.getByText("0.1.0-mock")).toBeVisible();
  await expect(page.getByText("/mock/app.mrvmail.desktop")).toBeVisible();
});
