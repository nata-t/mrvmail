// The real Tauri app under WebdriverIO, through tauri-driver and WebKitGTK's
// WebKitWebDriver (05-testing-strategy). Playwright can't drive a Tauri window.
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";

const desktop = path.resolve(import.meta.dirname, "..");
const root = path.resolve(desktop, "../..");
/** A debug build loads the page from Vite at `devUrl`, so `?perf=list` exists. */
/**
 * `MRV_PERF_RELEASE=1` measures the release app (optimized core, the page
 * built in), as users run it: B1 and B2. Otherwise a debug build loads the
 * page from Vite at `devUrl`, so `?perf=list` and `?perf=folder` exist.
 */
const release = process.env.MRV_PERF_RELEASE === "1";
const application = path.join(root, `target/${release ? "release" : "debug"}/mrvmail-desktop`);
const DEV_URL = "http://localhost:1420";

/**
 * `MRV_PERF_REACT=development` times the Vite dev server; by default the page
 * comes from a production build (`--mode perf`), as the shipped app's would.
 */
const production = process.env.MRV_PERF_REACT !== "development";

let vite: ChildProcess | undefined;
let tauriDriver: ChildProcess | undefined;
let dataDir: string | undefined;

async function waitForVite(): Promise<void> {
  for (let attempt = 0; attempt < 120; attempt += 1) {
    try {
      if ((await fetch(DEV_URL)).ok) return;
    } catch {
      // Not listening yet.
    }
    await new Promise((resolve) => setTimeout(resolve, 500));
  }
  throw new Error(`Vite didn't start at ${DEV_URL}`);
}

/** Serves the page at `devUrl`: a production build, or the dev server. */
function startVite(): ChildProcess {
  const serve = ["--port", "1420", "--strictPort"];
  if (!production) return spawn("pnpm", ["exec", "vite", ...serve], { cwd: desktop });
  const outDir = ["--mode", "perf", "--outDir", "dist-perf"];
  const build = spawnSync("pnpm", ["exec", "vite", "build", ...outDir], {
    cwd: desktop,
    stdio: "inherit",
  });
  if (build.status !== 0) throw new Error("vite build --mode perf failed");
  return spawn("pnpm", ["exec", "vite", "preview", ...outDir, ...serve], { cwd: desktop });
}

/**
 * What runs: `MRV_E2E_SPECS` names scripts (such as the learning-site
 * screenshots); `MRV_PERF_SPEC=startup` runs one measurement; an imported
 * corpus (`MRV_PERF_FOLDER`) runs every measurement, as in Phase 4; otherwise
 * the functional specs run on the seeded fixtures.
 */
function specs(): string {
  const { MRV_E2E_SPECS, MRV_PERF_SPEC, MRV_PERF_FOLDER } = process.env;
  if (MRV_E2E_SPECS) return MRV_E2E_SPECS;
  if (MRV_PERF_SPEC) return `./perf/${MRV_PERF_SPEC}.perf.ts`;
  return MRV_PERF_FOLDER ? "./perf/*.perf.ts" : "./*.spec.ts";
}

/** Imports the fixture messages (`fixtures/reader-e2e/`) into a fresh data folder, past the welcome. */
function seed(folder: string): void {
  const fixtures = path.join(desktop, "e2e-desktop/fixtures/reader-e2e");
  const args = ["run", "-q", "-p", "mrv-cli", "--", "--data-dir", folder, "import", fixtures];
  const run = spawnSync("cargo", [...args, "--kind", "eml"], { cwd: root, stdio: "inherit" });
  if (run.status !== 0) throw new Error("seeding the e2e data folder failed");
  // The fixtures live in Local Folders: choose "Local Folders only" so the
  // tabs show instead of the first-run welcome (6.x, `ui.welcome`).
  const db = new DatabaseSync(path.join(folder, "mrvmail.sqlite"));
  db.prepare("INSERT INTO settings (scope, key, value) VALUES ('app', 'ui.welcome', ?)").run(
    JSON.stringify({ localFoldersOnly: true }),
  );
  db.close();
}

export const config: WebdriverIO.Config = {
  runner: "local",
  specs: [specs()],
  maxInstances: 1,
  hostname: "127.0.0.1",
  port: 4444,
  capabilities: [{ "tauri:options": { application } } as WebdriverIO.Capabilities],
  logLevel: "warn",
  reporters: ["spec"],
  framework: "mocha",
  mochaOpts: { ui: "bdd", timeout: 120_000 },

  // Build the app, start Vite, and give the core a throwaway data folder.
  onPrepare: async () => {
    // `tauri build --no-bundle` builds the page, then the release app with it inside.
    const [command, args] = release
      ? ["pnpm", ["tauri", "build", "--no-bundle"]]
      : ["cargo", ["build", "-p", "mrvmail-desktop"]];
    const build = spawnSync(command, args, { cwd: release ? desktop : root, stdio: "inherit" });
    if (build.status !== 0) throw new Error(`${command} build failed`);
    // `MRV_PERF_FOLDER` opens an existing data folder (an imported corpus)
    // and leaves it in place; otherwise the core gets a throwaway one.
    const folder = process.env.MRV_PERF_FOLDER;
    if (folder) {
      process.env.MRV_DATA_DIR = path.resolve(root, folder);
    } else {
      dataDir = mkdtempSync(path.join(os.tmpdir(), "mrv-e2e-desktop-"));
      process.env.MRV_DATA_DIR = dataDir;
      // Links the app "opens" are written here instead of opening anything.
      process.env.MRV_E2E_OPENED = path.join(dataDir, "opened.txt");
      seed(dataDir);
    }
    if (!release) {
      vite = startVite();
      await waitForVite();
    }
  },
  beforeSession: () => {
    tauriDriver = spawn(path.join(os.homedir(), ".cargo/bin/tauri-driver"), [], {
      stdio: [null, process.stdout, process.stderr],
    });
  },
  afterSession: () => {
    tauriDriver?.kill();
  },
  onComplete: () => {
    vite?.kill();
    if (dataDir) rmSync(dataDir, { recursive: true, force: true });
  },
};
