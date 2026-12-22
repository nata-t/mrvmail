import { createMockTransport } from "./mock-transport";
import { withStartupMarks } from "./startup-marks";
import { createTauriTransport } from "./tauri-transport";
import type { Transport } from "./transport";

/**
 * `just dev-web` sets VITE_TRANSPORT to "mock"; inside Tauri it is unset.
 * Either way the first core calls leave start-up marks (startup-marks.ts).
 */
export function createTransport(): Transport {
  const transport =
    import.meta.env.VITE_TRANSPORT === "mock"
      ? createMockTransport({ persistSettings: true, setupStepMs: 400 })
      : createTauriTransport();
  return withStartupMarks(transport);
}
