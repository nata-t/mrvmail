import { expect, test, type Page } from "@playwright/test";

// 7.5.1b: "Sign in with Google / Microsoft" in browser mode. MockTransport
// scripts the browser (mock-account-oauth-calls.ts): a Gmail or Outlook
// address gets an OAuth2 config, `denied@…` gets "access denied".

async function lookUp(page: Page, email: string) {
  await page.goto("/?accounts=none");
  await page.getByRole("button", { name: "Add email account" }).click();
  await page.getByLabel("Your name").fill("Ada Lovelace");
  await page.getByLabel("Email address").fill(email);
  await page.getByRole("button", { name: "Continue" }).click();
}

test("Sign in with Google adds the account through the browser", async ({ page }) => {
  await lookUp(page, "ada@gmail.com");
  await expect(page.getByText("imap.gmail.com:993")).toBeVisible();
  await expect(page.getByRole("button", { name: "Continue" })).toHaveCount(0);
  await page.getByRole("button", { name: "Sign in with Google" }).click();
  await expect(page.getByRole("heading", { name: "Continue in your browser" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "ada@gmail.com is ready" })).toBeVisible();
  await page.getByRole("button", { name: "Open inbox" }).click();
  await expect(page.getByRole("region", { name: "Accounts" })).toContainText("ada@gmail.com");
});

test("a denied consent shows inline, and Cancel returns to the card", async ({ page }) => {
  await lookUp(page, "denied@outlook.com");
  await page.getByRole("button", { name: "Sign in with Microsoft" }).click();
  await expect(page.getByRole("alert")).toContainText("Access wasn't allowed");
  await page.getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("button", { name: "Sign in with Microsoft" })).toBeVisible();
});
