import { expect, test, type Page } from "@playwright/test";

// 10.6.4: new mail lands in the open list without a skeleton, a scroll jump
// or a lost selection. `?mail=arrives` makes the mock's "Check mail now"
// (F5) file a new message in Work's Inbox and emit MessagesChanged, as a
// sync does in the app.

function list(page: Page) {
  return page.getByRole("listbox", { name: "Messages" });
}

function subjectOf(row: ReturnType<Page["locator"]>) {
  return row.locator("span.truncate > span").first();
}

/** Counts skeletons drawn in the list from now on (a flash would be missed by polling). */
async function watchForSkeletons(page: Page): Promise<void> {
  await list(page).evaluate((element) => {
    const seen = { count: 0 };
    (window as unknown as { skeletons: typeof seen }).skeletons = seen;
    const skeleton = '[data-slot^="list-skeleton"], [data-slot="skeleton"]';
    new MutationObserver(() => {
      if (element.querySelector(skeleton)) seen.count += 1;
    }).observe(element, { childList: true, subtree: true });
  });
}

function skeletonsSeen(page: Page): Promise<number> {
  return page.evaluate(
    () => (window as unknown as { skeletons: { count: number } }).skeletons.count,
  );
}

test.beforeEach(async ({ page }) => {
  await page.goto("/?mail=arrives");
  await list(page).getByRole("option").first().waitFor();
});

// ANCHOR: live_updates_e2e
test("new mail slides in at the top; the selection and the rows stay", async ({ page }) => {
  const second = list(page).getByRole("option").nth(1);
  const selectedSubject = (await subjectOf(second).innerText()).trim();
  await second.click();
  await expect(second).toHaveAttribute("aria-selected", "true");
  await watchForSkeletons(page);

  await page.keyboard.press("F5");

  const first = list(page).getByRole("option").first();
  await expect(subjectOf(first)).toHaveText("New arrival 2001");
  await expect(list(page).locator("[data-arrived]")).toHaveCount(1);
  const selected = list(page).locator('[role="option"][aria-selected="true"]');
  await expect(selected).toHaveCount(1);
  await expect(subjectOf(selected)).toHaveText(selectedSubject);
  expect(await skeletonsSeen(page)).toBe(0);
});
// ANCHOR_END: live_updates_e2e

test("scrolled down, the rows on screen stay put when mail lands above", async ({ page }) => {
  const scroller = list(page);
  const rowHeight = await scroller
    .locator("[data-index]")
    .first()
    .evaluate((row) => row.getBoundingClientRect().height);
  await scroller.evaluate((element, height) => {
    element.scrollTop = height * 30;
  }, rowHeight);
  const topRow = scroller.locator('[data-index="30"]');
  await topRow.waitFor();
  const subject = (await subjectOf(topRow).innerText()).trim();
  const before = await topRow.boundingBox();

  await page.keyboard.press("F5");

  // The same message is one row further down the list, at the same place on screen.
  const moved = scroller.locator('[data-index="31"]');
  await expect(subjectOf(moved)).toHaveText(subject);
  await expect.poll(async () => (await moved.boundingBox())?.y).toBe(before?.y);
  await expect(scroller.locator("[data-arrived]")).toHaveCount(0);
});
