import { expect, test } from "@playwright/test";

// 7.5.3: a grant that stops working. MockTransport (mock-account-reauth-calls.ts)
// refuses "Test connection" once for a `revoked@…` account and emits
// AccountNeedsAuth; "Sign in again" clears it.

test("a revoked sign-in is badged, and Sign in again clears it", async ({ page }) => {
  await page.goto("/?accounts=none");
  await page.getByRole("button", { name: "Add email account" }).click();
  await page.getByLabel("Your name").fill("Ada Lovelace");
  await page.getByLabel("Email address").fill("revoked@gmail.com");
  await page.getByRole("button", { name: "Continue" }).click();
  await page.getByRole("button", { name: "Sign in with Google" }).click();
  await page.getByRole("button", { name: "Open inbox" }).click();

  const accounts = page.getByRole("region", { name: "Accounts" });
  await accounts.getByRole("button", { name: "revoked@gmail.com" }).click();
  await page.getByRole("button", { name: "Test connection" }).click();
  await expect(
    page.getByText("The test failed: the sign-in has expired or was revoked"),
  ).toBeVisible();
  await expect(page.getByText("The sign-in stopped working.", { exact: false })).toBeVisible();
  const toast = page.getByText("revoked@gmail.com needs you to sign in again");
  await expect(toast).toBeVisible();

  // Back in the mail view, the sidebar marks the account.
  await page.getByRole("tab", { name: "Inbox" }).click();
  await expect(accounts.getByRole("img", { name: "Needs sign-in" })).toBeVisible();
  await page.getByRole("button", { name: "Sign in again" }).click();
  await expect(accounts.getByRole("img", { name: "Needs sign-in" })).toHaveCount(0);
});
