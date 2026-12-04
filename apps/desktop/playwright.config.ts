import process from "node:process";

import { defineConfig, devices } from "@playwright/test";

const isCi = Boolean(process.env.CI);

// End-to-end tests run against browser mode (`just dev-web`): the real UI over
// MockTransport, no Rust needed.
export default defineConfig({
  testDir: "./e2e",
  forbidOnly: isCi,
  retries: isCi ? 1 : 0,
  reporter: isCi ? [["list"], ["html", { open: "never" }]] : "list",
  use: {
    baseURL: "http://localhost:1420",
    trace: "retain-on-failure",
  },
  projects: [
    {
      name: "chromium",
      // Locally, use the installed Chrome instead of downloading Playwright's
      // build; CI installs that build itself.
      use: { ...devices["Desktop Chrome"], ...(isCi ? {} : { channel: "chrome" }) },
    },
  ],
  webServer: {
    command: "pnpm exec vite --mode web",
    url: "http://localhost:1420",
    reuseExistingServer: !isCi,
  },
});
