import { expect, test, type Page } from "@playwright/test";

const WORK = "me@larkspur.example";
const PERSONAL = "me@meadow.example";

function tree(page: Page, account: string) {
  return page.getByRole("tree", { name: `${account} folders` });
}

function item(page: Page, account: string, name: RegExp) {
  return tree(page, account).getByRole("treeitem", { name });
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await item(page, WORK, /^Inbox/).waitFor();
});

// ANCHOR: folder_tree_e2e
test("folders nest, fold, and stay folded across a reload", async ({ page }) => {
  await expect(item(page, WORK, /^Launch/)).toHaveAttribute("aria-level", "2");
  await item(page, WORK, /^Projects/).hover();
  await page.getByRole("button", { name: "Collapse Projects" }).click();
  await expect(item(page, WORK, /^Launch/)).toHaveCount(0);
  await page.reload();
  await item(page, WORK, /^Inbox/).waitFor();
  await expect(item(page, WORK, /^Launch/)).toHaveCount(0);
  await item(page, WORK, /^Projects/).hover();
  await page.getByRole("button", { name: "Expand Projects" }).click();
  await expect(item(page, WORK, /^Launch/)).toBeVisible();
});

test("the account menu shows and hides unsubscribed folders", async ({ page }) => {
  await expect(item(page, WORK, /^Unsubscribed/)).toHaveCount(0);
  await page.getByRole("button", { name: `Options for ${WORK}` }).click();
  await page.getByRole("menuitemcheckbox", { name: "Show unsubscribed folders" }).click();
  await expect(item(page, WORK, /^Unsubscribed/)).toBeVisible();
  await page.getByRole("button", { name: `Options for ${WORK}` }).click();
  await page.getByRole("menuitemcheckbox", { name: "Show unsubscribed folders" }).click();
  await expect(item(page, WORK, /^Unsubscribed/)).toHaveCount(0);
});

test("a Gmail account keeps Inbox first and groups its roles under [Gmail]", async ({ page }) => {
  const names = await tree(page, PERSONAL).getByRole("treeitem").allInnerTexts();
  expect(names[0]).toMatch(/^Inbox/);
  const gmail = item(page, PERSONAL, /^\[Gmail\]/);
  await expect(gmail).toHaveAttribute("aria-disabled", "true");
  await expect(item(page, PERSONAL, /^All Mail/)).toHaveAttribute("aria-level", "2");
  await expect(item(page, PERSONAL, /^Spam/)).toHaveAttribute("aria-level", "2");
  // Clicking the level folds it instead of opening a message list, so the
  // Work Inbox stays selected. The row is aria-disabled, hence the force.
  await gmail.click({ force: true });
  await expect(item(page, PERSONAL, /^Spam/)).toHaveCount(0);
  await expect(item(page, WORK, /^Inbox/)).toHaveAttribute("aria-selected", "true");
});

test("a synced folder without local messages says so", async ({ page }) => {
  await item(page, WORK, /^Caf/).click();
  await expect(
    page.getByText("Messages for this folder haven't been downloaded yet"),
  ).toBeVisible();
});
// ANCHOR_END: folder_tree_e2e
