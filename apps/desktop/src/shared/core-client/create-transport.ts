import type { MockFixtures } from "./mock-fixtures";
import type { SyncScript } from "./mock-folder-calls";
import { createMockTransport } from "./mock-transport";
import { withStartupMarks } from "./startup-marks";
import { createTauriTransport } from "./tauri-transport";
import type { Transport } from "./transport";

/**
 * Browser mode's fixture switches: `?accounts=none` starts without accounts,
 * so the first-run welcome shows (e2e/account-setup.spec.ts);
 * `?sync=offline|error` starts the first account in that sync state
 * (e2e/sync-status.spec.ts); `?mail=arrives` makes "Check mail now" deliver
 * a new message to Work's Inbox (e2e/live-updates.spec.ts).
 */
function browserFixtures(): Partial<MockFixtures> & {
  syncScript?: SyncScript;
  mailArrives?: boolean;
} {
  const params = new URLSearchParams(window.location.search);
  const sync = params.get("sync");
  return {
    ...(params.get("accounts") === "none" ? { accounts: [] } : {}),
    ...(sync === "offline" || sync === "error" ? { syncScript: sync } : {}),
    ...(params.get("mail") === "arrives" ? { mailArrives: true } : {}),
  };
}

/**
 * `just dev-web` sets VITE_TRANSPORT to "mock"; inside Tauri it is unset.
 * Either way the first core calls leave start-up marks (startup-marks.ts).
 */
export function createTransport(): Transport {
  const transport =
    import.meta.env.VITE_TRANSPORT === "mock"
      ? createMockTransport({ ...browserFixtures(), persistSettings: true, setupStepMs: 400 })
      : createTauriTransport();
  return withStartupMarks(transport);
}
