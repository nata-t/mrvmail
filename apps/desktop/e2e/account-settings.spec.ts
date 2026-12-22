import { expect, test, type Page } from "@playwright/test";

// 6.7.4: editing and removing an account in browser mode, over MockTransport's
// account settings (mock-account-settings-calls.ts). A host ending in
// `.invalid` fails the re-check, as an unreachable server would.

const ACCOUNT = "me@larkspur.example";

/** From the sidebar's account row to that account's settings page. */
async function openAccount(page: Page) {
  await page.goto("/");
  await page
    .getByRole("region", { name: "Accounts" })
    .getByRole("button", { name: ACCOUNT })
    .click();
  await expect(page.getByRole("heading", { level: 1, name: "Accounts" })).toBeVisible();
  await expect(page.getByRole("heading", { name: ACCOUNT })).toBeVisible();
}

function serverField(page: Page, label: string) {
  return page
    .getByRole("form", { name: "Incoming server (IMAP)" })
    .getByRole("group", { name: label })
    .getByRole("textbox");
}

test("a server change that fails its check keeps the old value", async ({ page }) => {
  await openAccount(page);
  await serverField(page, "Server name").fill("imap.nowhere.invalid");
  await page.getByRole("button", { name: "Save" }).first().click();
  await expect(page.getByRole("alert")).toContainText("The old settings are kept");
  await page.getByRole("button", { name: "Undo changes" }).click();
  await expect(serverField(page, "Server name")).toHaveValue("imap.larkspur.example");
});

test("checking every 5 minutes is saved and shown when the account is opened again", async ({
  page,
}) => {
  await openAccount(page);
  const every = page.getByRole("combobox", { name: "Check for new messages every" });
  await every.click();
  await page.getByRole("option", { name: "5 minutes", exact: true }).click();
  await expect(every).toHaveText("5 minutes");
  await page.getByRole("button", { name: "All accounts" }).click();
  await page.getByRole("button", { name: `Edit ${ACCOUNT}` }).click();
  await expect(page.getByRole("combobox", { name: "Check for new messages every" })).toHaveText(
    "5 minutes",
  );
});

test("removing an account takes it out of the sidebar", async ({ page }) => {
  await openAccount(page);
  await page.getByRole("button", { name: "Remove account…" }).click();
  const dialog = page.getByRole("alertdialog", { name: `Remove ${ACCOUNT}?` });
  await expect(
    dialog.getByRole("checkbox", { name: "Also remove the saved password" }),
  ).toBeChecked();
  await dialog.getByRole("button", { name: "Remove account" }).click();
  await expect(page.getByText("Account removed")).toBeVisible();
  await expect(page.getByRole("region", { name: "Mail accounts" })).not.toContainText(ACCOUNT);
  await expect(page.getByRole("region", { name: "Accounts" })).not.toContainText(ACCOUNT);
  await expect(page.getByRole("tree").getByText("Work", { exact: true })).toHaveCount(0);
});

test("renaming an account shows the new name in the sidebar, and clearing it brings the address back", async ({
  page,
}) => {
  const name = "Larkspur engineering and the long-running launch project";
  await openAccount(page);
  const field = page.getByRole("group", { name: "Account name" }).getByRole("textbox");
  await expect(field).toHaveValue(ACCOUNT);
  await field.fill(name);
  await field.press("Enter");
  await expect(page.getByRole("heading", { name })).toBeVisible();
  await page.getByRole("tab", { name: "Inbox" }).click();
  const heading = page.getByRole("button", { name, expanded: true });
  await expect(heading).toBeVisible();
  // The long name ends in "…" inside the sidebar instead of widening it.
  const label = heading.locator("span");
  expect(await label.evaluate((el) => el.scrollWidth > el.clientWidth)).toBe(true);
  const row = page.getByRole("region", { name: "Accounts" }).getByRole("button", { name });
  await expect(row).toHaveAttribute("title", ACCOUNT);
  await row.click();
  await field.fill("");
  await field.press("Enter");
  await expect(page.getByRole("heading", { name: ACCOUNT })).toBeVisible();
  await page.getByRole("tab", { name: "Inbox" }).click();
  await expect(page.getByRole("region", { name: "Accounts" })).toContainText(ACCOUNT);
  await expect(page.getByRole("button", { name, expanded: true })).toHaveCount(0);
});
