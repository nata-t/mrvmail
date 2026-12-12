import { createMockTransport } from "./mock-transport";
import { createTauriTransport } from "./tauri-transport";
import type { Transport } from "./transport";

/** `just dev-web` sets VITE_TRANSPORT to "mock"; inside Tauri it is unset. */
export function createTransport(): Transport {
  return import.meta.env.VITE_TRANSPORT === "mock"
    ? createMockTransport({ persistSettings: true })
    : createTauriTransport();
}
