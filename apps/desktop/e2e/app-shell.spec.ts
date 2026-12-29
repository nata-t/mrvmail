import { expect, test, type Page } from "@playwright/test";

function rows(page: Page) {
  return page.getByRole("listbox", { name: "Messages" }).getByRole("option");
}

function tabs(page: Page) {
  return page.getByRole("tab");
}

async function tabTitles(page: Page): Promise<string[]> {
  return (await tabs(page).allInnerTexts()).map((text) => text.trim());
}

/** dnd-kit's live region says "item X was moved over droppable area Y". */
async function movedOverAnother(page: Page): Promise<boolean> {
  const region = page.getByRole("status").filter({ hasText: /draggable item/i });
  const match = /item (\S+) was moved over droppable area (\S+?)\./.exec(await region.innerText());
  return match !== null && match[1] !== match[2];
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await rows(page).first().waitFor();
});

// ANCHOR: app_shell_e2e
test("tabs: open three, reorder, close, reopen, and the session survives a reload", async ({
  page,
}) => {
  await rows(page).nth(0).dblclick();
  await tabs(page).nth(0).click();
  await rows(page).nth(1).dblclick();
  await expect(tabs(page)).toHaveCount(3);
  const [mail, first, second] = await tabTitles(page);

  // Space lifts the tab, the arrow moves it, Space drops it.
  await tabs(page).nth(1).focus();
  await page.keyboard.press("Space");
  // dnd-kit measures the tabs after the lift; an arrow pressed before that
  // is lost. Its live region says when the tab is up.
  await expect(page.getByRole("status").filter({ hasText: /draggable item/i })).toBeAttached();
  await page.keyboard.press("ArrowRight");
  // The move lands a render later; a drop before it drops in place.
  await expect.poll(() => movedOverAnother(page)).toBe(true);
  await page.keyboard.press("Space");
  await expect.poll(() => tabTitles(page)).toEqual([mail, second, first]);

  await tabs(page).nth(2).click({ button: "middle" });
  await expect(tabs(page)).toHaveCount(2);
  await page.keyboard.press("Control+Shift+T");
  await expect.poll(() => tabTitles(page)).toEqual([mail, second, first]);

  await page.reload();
  await expect.poll(() => tabTitles(page)).toEqual([mail, second, first]);
});

test("Ctrl+K runs a command", async ({ page }) => {
  const html = page.locator("html");
  await expect(html).toHaveAttribute("data-theme", "light");
  await page.keyboard.press("Control+K");
  await page.getByRole("combobox").fill("toggle theme");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("combobox")).toBeHidden();
  await expect(html).toHaveAttribute("data-theme", "dark");
});

test("F8 hides the reader and shows it again", async ({ page }) => {
  const divider = page.getByRole("separator", { name: "Resize the message list" });
  await expect(page.getByText("No message selected")).toBeVisible();
  await page.keyboard.press("F8");
  await expect(page.getByText("No message selected")).toBeHidden();
  await expect(divider).toHaveCount(0);
  await page.keyboard.press("F8");
  await expect(page.getByText("No message selected")).toBeVisible();
});
// ANCHOR_END: app_shell_e2e
