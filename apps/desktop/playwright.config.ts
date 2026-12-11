import process from "node:process";

import { defineConfig, devices } from "@playwright/test";

const isCi = Boolean(process.env.CI);
// Its own port: `just dev` holds 1420 with a Tauri-mode server, which must
// never be reused for browser-mode tests.
const port = 4173;

// End-to-end tests run against browser mode (`just dev-web`): the real UI over
// MockTransport, no Rust needed.
export default defineConfig({
  testDir: "./e2e",
  forbidOnly: isCi,
  retries: isCi ? 1 : 0,
  reporter: isCi ? [["list"], ["html", { open: "never" }]] : "list",
  use: {
    baseURL: `http://localhost:${String(port)}`,
    trace: "retain-on-failure",
  },
  // Visual baselines (2.7.1) must match pixel for pixel. `threshold` is the
  // per-pixel color tolerance (0.2 by default): left at that, a 1px radius
  // change only shifts anti-aliased edges a little and passes unseen (2.7.2).
  expect: {
    toHaveScreenshot: { maxDiffPixels: 0, threshold: 0, animations: "disabled", caret: "hide" },
  },
  projects: [
    {
      name: "chromium",
      testIgnore: "visual/**",
      // Locally, use the installed Chrome instead of downloading Playwright's
      // build; CI installs that build itself.
      use: { ...devices["Desktop Chrome"], ...(isCi ? {} : { channel: "chrome" }) },
    },
    {
      name: "visual",
      testMatch: "visual/**/*.spec.ts",
      // Playwright's own Chromium everywhere, never the installed Chrome, so
      // the screenshots come from the same browser build locally and in CI.
      use: {
        ...devices["Desktop Chrome"],
        viewport: { width: 1280, height: 800 },
        deviceScaleFactor: 1,
      },
      snapshotPathTemplate: "{testDir}/visual/__screenshots__/{arg}{ext}",
    },
  ],
  webServer: {
    // Vite's own binary, not `pnpm exec`: the visual tests run this inside
    // Playwright's image, which has Node but not pnpm.
    command: `node_modules/.bin/vite --mode web --port ${String(port)}`,
    url: `http://localhost:${String(port)}`,
    reuseExistingServer: !isCi,
  },
});
