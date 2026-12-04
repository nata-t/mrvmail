import { commands } from "./bindings";
import { CoreRequestError, type Transport } from "./transport";

type CommandResult<T> =
  { status: "ok"; data: T } | { status: "error"; error: CoreRequestError["error"] };

function unwrap<T>(result: CommandResult<T>): T {
  if (result.status === "error") {
    throw new CoreRequestError(result.error);
  }
  return result.data;
}

/** Calls the generated Tauri commands. */
export function createTauriTransport(): Transport {
  return {
    coreInfo: async () => unwrap(await commands.coreInfo()),
  };
}
