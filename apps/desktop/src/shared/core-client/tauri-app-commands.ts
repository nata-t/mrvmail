import { commands } from "./bindings";
import { unwrap } from "./tauri-unwrap";
import type { Transport } from "./transport";

type AppCalls = Pick<
  Transport,
  "coreInfo" | "settingsGet" | "settingsSet" | "accountsList" | "closeToTray"
>;

/** The app-wide calls: core info, settings, the account list and close to tray. */
export function appCommands(): AppCalls {
  return {
    coreInfo: async () => unwrap(await commands.coreInfo()),
    settingsGet: async (scope, key) => unwrap(await commands.settingsGet(scope, key)),
    settingsSet: async (scope, key, value) => {
      unwrap(await commands.settingsSet(scope, key, value));
    },
    accountsList: async () => unwrap(await commands.accountsList()),
    closeToTray: async () => unwrap(await commands.closeToTray()),
  };
}
