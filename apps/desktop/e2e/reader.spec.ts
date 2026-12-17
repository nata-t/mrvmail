import { expect, test, type Page } from "@playwright/test";

// 5.8.1: a message tab shows one message, titled after its subject; Ctrl+Shift+O
// (key_openConversation) opens the whole conversation in a tab instead.

function rows(page: Page) {
  return page.getByRole("listbox", { name: "Messages" }).getByRole("option");
}

/** The index of the first row that is a reply, so its conversation has more than one message. */
async function firstReply(page: Page): Promise<number> {
  const subjects = await rows(page).locator("span.truncate > span").allInnerTexts();
  const index = subjects.findIndex((s) => s.trim().startsWith("Re:"));
  if (index < 0) throw new Error("no reply in the first rows");
  return index;
}

async function subjectOf(page: Page, index: number): Promise<string> {
  return (await rows(page).nth(index).locator("span.truncate > span").first().innerText()).trim();
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await rows(page).first().waitFor();
});

test("Enter opens one message in a tab titled with its subject", async ({ page }) => {
  const index = await firstReply(page);
  const subject = await subjectOf(page, index);
  await rows(page).nth(index).click();
  await page.keyboard.press("Enter");
  const tab = page.getByRole("tab").nth(1);
  await expect(tab).toHaveAttribute("aria-selected", "true");
  await expect(tab).toHaveText(subject);
  await expect(page.getByRole("heading", { level: 1, name: subject })).toBeVisible();
  // The mail tab behind keeps its reader mounted; count only what shows.
  await expect(page.getByTitle("Message body").filter({ visible: true })).toHaveCount(1);
  await expect(page.getByRole("list", { name: "Messages" })).toHaveCount(0);
});

test("Ctrl+Shift+O opens the conversation in a tab", async ({ page }) => {
  const index = await firstReply(page);
  const subject = await subjectOf(page, index);
  await rows(page).nth(index).click();
  await page.keyboard.press("Control+Shift+O");
  const tab = page.getByRole("tab").nth(1);
  await expect(tab).toHaveAttribute("aria-selected", "true");
  await expect(tab).toHaveText(subject);
  const cards = page.getByRole("list", { name: "Messages" }).getByRole("listitem");
  await expect(cards.first()).toBeVisible();
  expect(await cards.count()).toBeGreaterThan(1);
});
