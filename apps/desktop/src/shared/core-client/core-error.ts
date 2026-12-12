import type { CommandError } from "./bindings";

/**
 * Every way a core call can fail, as the UI sees it: the core's own
 * `CommandError`, or `Transport` when the call never reached the core (a
 * broken IPC bridge, a bug in the client).
 */
export type CoreError = CommandError | { kind: "Transport"; message: string };

/** Thrown by a transport when a command fails, so TanStack Query sees an error. */
export class CoreRequestError extends Error {
  readonly error: CoreError;

  constructor(error: CoreError) {
    super(error.message);
    this.name = "CoreRequestError";
    this.error = error;
  }
}

const COMMAND_KINDS: ReadonlySet<string> = new Set(["InvalidInput", "Internal", "Transport"]);

function isCoreError(value: unknown): value is CoreError {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const { kind, message } = value as Record<string, unknown>;
  return typeof kind === "string" && COMMAND_KINDS.has(kind) && typeof message === "string";
}

/** Turns anything a failed call threw into a `CoreError`. */
export function toCoreError(thrown: unknown): CoreError {
  if (thrown instanceof CoreRequestError) {
    return thrown.error;
  }
  if (isCoreError(thrown)) {
    return thrown;
  }
  const message = thrown instanceof Error ? thrown.message : String(thrown);
  return { kind: "Transport", message };
}
