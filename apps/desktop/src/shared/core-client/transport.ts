import type { CommandError, CoreInfo } from "./bindings";

// ANCHOR: transport_interface
/**
 * Everything the UI can ask of mrv-core. It grows by one method per command.
 * The desktop app talks to Rust through Tauri; browser mode, tests and the
 * design preview use fixtures. Features never know which one they have.
 */
export interface Transport {
  coreInfo(): Promise<CoreInfo>;
}
// ANCHOR_END: transport_interface

/** Every way a core call can fail, as the UI sees it. */
export type CoreError = CommandError;

/** Thrown by a transport when a command fails, so TanStack Query sees an error. */
export class CoreRequestError extends Error {
  readonly error: CoreError;

  constructor(error: CoreError) {
    super(error.message);
    this.name = "CoreRequestError";
    this.error = error;
  }
}
