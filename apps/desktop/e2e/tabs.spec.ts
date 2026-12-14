import { expect, test, type Page } from "@playwright/test";

function rows(page: Page) {
  return page.getByRole("listbox", { name: "Messages" }).getByRole("option");
}

async function subjectOf(page: Page, index: number): Promise<string> {
  const text = await rows(page).nth(index).locator("span.truncate > span").first().innerText();
  return text.trim();
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await rows(page).first().waitFor();
});

test("Enter opens the selected message in a new tab in the foreground", async ({ page }) => {
  const subject = await subjectOf(page, 1);
  await rows(page).nth(1).click();
  await page.keyboard.press("Enter");
  const tabs = page.getByRole("tab");
  await expect(tabs).toHaveCount(2);
  await expect(tabs.nth(1)).toHaveAttribute("aria-selected", "true");
  await expect(tabs.nth(1)).toHaveText(subject);
  await expect(page.getByRole("heading", { level: 1, name: subject })).toBeVisible();
});

test("double-click opens a tab; Ctrl+Enter and Ctrl+click open in the background", async ({
  page,
}) => {
  await rows(page).nth(0).dblclick();
  const tabs = page.getByRole("tab");
  await expect(tabs).toHaveCount(2);
  await expect(tabs.nth(1)).toHaveAttribute("aria-selected", "true");

  await tabs.nth(0).click();
  await rows(page).nth(2).click();
  await page.keyboard.press("Control+Enter");
  await rows(page)
    .nth(3)
    .click({ modifiers: ["Control"] });
  await expect(tabs).toHaveCount(4);
  await expect(tabs.nth(0)).toHaveAttribute("aria-selected", "true");
});

test("middle-click closes a message tab but never the first mail tab", async ({ page }) => {
  await rows(page).nth(0).dblclick();
  const tabs = page.getByRole("tab");
  await expect(tabs).toHaveCount(2);
  await tabs.nth(1).click({ button: "middle" });
  await expect(tabs).toHaveCount(1);
  await tabs.nth(0).click({ button: "middle" });
  await expect(tabs).toHaveCount(1);
});
