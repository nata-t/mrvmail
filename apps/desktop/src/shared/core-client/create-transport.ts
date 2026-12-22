import type { MockFixtures } from "./mock-fixtures";
import { createMockTransport } from "./mock-transport";
import { withStartupMarks } from "./startup-marks";
import { createTauriTransport } from "./tauri-transport";
import type { Transport } from "./transport";

/**
 * Browser mode's fixture switch: `?accounts=none` starts without accounts,
 * so the first-run welcome shows (e2e/account-setup.spec.ts).
 */
function browserFixtures(): Partial<MockFixtures> {
  const params = new URLSearchParams(window.location.search);
  return params.get("accounts") === "none" ? { accounts: [] } : {};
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
