// Opening the seeded fixture messages (fixtures/reader-e2e/) in the real app.
import { $, browser } from "@wdio/globals";

/** Clicks the "reader-e2e" folder, then the message with `subject`. */
export async function openFixtureMessage(subject: string): Promise<void> {
  const folder = $('//*[@role="treeitem"][.//*[normalize-space()="reader-e2e"]]');
  await folder.waitForClickable({ timeout: 60_000 });
  await folder.click();
  const row = $(`//*[@role="option"][.//*[normalize-space()="${subject}"]]`);
  await row.waitForClickable({ timeout: 30_000 });
  await row.click();
  await waitForBody();
}

/** Waits until the message frame has reported its height. */
export async function waitForBody(): Promise<void> {
  const frame = $('iframe[title="Message body"]');
  await frame.waitForExist({ timeout: 30_000 });
  await browser.waitUntil(async () => (await frame.getAttribute("data-status")) === "ready", {
    timeout: 30_000,
    timeoutMsg: "the message frame never reported its height",
  });
}

/** Runs `script` inside the message frame, then returns to the app. */
export async function inFrame<T>(script: () => T): Promise<T> {
  await browser.switchFrame($('iframe[title="Message body"]'));
  try {
    return (await browser.execute(script)) as T;
  } finally {
    await browser.switchFrame(null);
  }
}
