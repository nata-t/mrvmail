import { expect, test, type Page } from "@playwright/test";

// 6.6.9: adding an account in browser mode, over MockTransport's scripted
// setups (mock-account-setup.fixtures.ts): `?accounts=none` starts with no
// account, so the welcome screen shows first.

const FINGERPRINT = /^([0-9A-F]{2}:){31}[0-9A-F]{2}$/;

/** From the welcome screen to the lookup of `email`. */
async function lookUp(page: Page, email: string) {
  await page.goto("/?accounts=none");
  await expect(page.getByRole("heading", { name: "Welcome to mrvmail" })).toBeVisible();
  await page.getByRole("button", { name: "Add email account" }).click();
  await page.getByLabel("Your name").fill("Ada Lovelace");
  await page.getByLabel("Email address").fill(email);
  await page.getByRole("button", { name: "Continue" }).click();
}

/** Continues from the found card and submits `password`. */
async function signInFromFound(page: Page, password: string) {
  await expect(page.getByText("from the Thunderbird ISPDB")).toBeVisible();
  await page.getByRole("button", { name: "Continue" }).click();
  await signIn(page, password);
}

async function signIn(page: Page, password: string) {
  await page.getByLabel("Password").fill(password);
  await page.getByRole("button", { name: "Sign in" }).click();
}

/** The success screen, then the inbox with the account in the sidebar. */
async function expectAdded(page: Page, email: string) {
  await expect(page.getByRole("heading", { name: `${email} is ready` })).toBeVisible();
  await page.getByRole("button", { name: "Open inbox" }).click();
  await expect(page.getByRole("region", { name: "Accounts" })).toContainText(email);
  await expect(page.getByRole("tab", { name: /Add account/ })).toHaveCount(0);
}

test("a found configuration is verified and the account appears in the sidebar", async ({
  page,
}) => {
  await lookUp(page, "ada@mrv.test");
  await expect(page.getByRole("heading", { name: "Looking up settings" })).toBeVisible();
  await expect(page.getByText("mail.mrv.test:993")).toBeVisible();
  await signInFromFound(page, "secret");
  await expectAdded(page, "ada@mrv.test");
});

test("nothing found leads to the manual form", async ({ page }) => {
  await lookUp(page, "nobody@example.invalid");
  await expect(page.getByText(/Trying imap\.example\.invalid:993/)).toBeVisible();
  await expect(page.getByText("Couldn't find settings for example.invalid")).toBeVisible();
  await page.getByRole("button", { name: "Configure manually" }).click();
  await page.locator("#setup-incoming-host").fill("127.0.0.1");
  await page.locator("#setup-incoming-port").fill("10993");
  await page.locator("#setup-outgoing-host").fill("127.0.0.1");
  await page.locator("#setup-outgoing-port").fill("10587");
  await page.getByLabel("Connection security").nth(1).click();
  await page.getByRole("option", { name: "STARTTLS" }).click();
  await page.getByRole("button", { name: "Continue" }).click();
  await signIn(page, "secret");
  await expectAdded(page, "nobody@example.invalid");
});

test("a wrong password is explained and can be typed again", async ({ page }) => {
  await lookUp(page, "ada@mrv.test");
  await signInFromFound(page, "wrong");
  await expect(page.getByRole("alert")).toContainText(
    "Incoming server (IMAP): the username or password wasn't accepted",
  );
  await page.getByRole("button", { name: "Edit server settings" }).click();
  await expect(page.locator("#setup-incoming-host")).toHaveValue("mail.mrv.test");
  await page.getByRole("button", { name: "Continue" }).click();
  await signIn(page, "secret");
  await expectAdded(page, "ada@mrv.test");
});

test("a self-signed certificate is shown with its fingerprint before it is trusted", async ({
  page,
}) => {
  await lookUp(page, "selfsigned@mrv.test");
  await signInFromFound(page, "secret");
  const dialog = page.getByRole("dialog", { name: "Trust this server's certificate?" });
  await expect(dialog).toContainText("mail.mrv.test:993");
  await expect(dialog.locator("code")).toHaveText(FINGERPRINT);
  await dialog.getByRole("button", { name: "Trust this certificate" }).click();
  await expectAdded(page, "selfsigned@mrv.test");
});

/** The faint subtitle under the step's heading takes one line. */
async function expectOneLineSubtitle(page: Page, text: string) {
  const subtitle = page.locator("h1 + p");
  await expect(subtitle).toHaveText(text);
  const { height, lineHeight } = await subtitle.evaluate((el) => ({
    height: el.getBoundingClientRect().height,
    lineHeight: parseFloat(getComputedStyle(el).lineHeight),
  }));
  expect(height).toBe(lineHeight);
}

test("the welcome, email and password subtitles fit on one line", async ({ page }) => {
  await page.goto("/?accounts=none");
  await expectOneLineSubtitle(page, "Add an account to begin");
  await page.getByRole("button", { name: "Add email account" }).click();
  await expectOneLineSubtitle(page, "Your existing address");
  await page.getByLabel("Your name").fill("Ada Lovelace");
  await page.getByLabel("Email address").fill("ada@mrv.test");
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.getByText("from the Thunderbird ISPDB")).toBeVisible();
  await page.getByRole("button", { name: "Continue" }).click();
  await expectOneLineSubtitle(page, "Enter your password");
});
