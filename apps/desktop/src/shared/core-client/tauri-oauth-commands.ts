import { commands } from "./bindings";
import { unwrap } from "./tauri-unwrap";
import type { Transport } from "./transport";

type OAuthCalls = Pick<
  Transport,
  | "accountSetupOAuthProvider"
  | "accountSetupOAuthStart"
  | "accountSetupOAuthCancel"
  | "accountReauth"
  | "accountCheckLogin"
  | "accountsNeedingAuth"
>;

/** Browser sign-in with Google or Microsoft, "Sign in again" and "Test connection". */
export function oauthCommands(): OAuthCalls {
  return {
    accountSetupOAuthProvider: async (setupId) =>
      unwrap(await commands.accountSetupOauthProvider(setupId)),
    accountSetupOAuthStart: async (setupId, edited) => {
      unwrap(await commands.accountSetupOauthStart(setupId, edited));
    },
    accountSetupOAuthCancel: async (setupId) => {
      unwrap(await commands.accountSetupOauthCancel(setupId));
    },
    accountReauth: async (accountId) => {
      unwrap(await commands.accountReauth(accountId));
    },
    accountCheckLogin: async (accountId) => {
      unwrap(await commands.accountCheckLogin(accountId));
    },
    accountsNeedingAuth: async () => unwrap(await commands.accountsNeedingAuth()),
  };
}
