import type { AccountId, AccountSummary, CoreEventPayload } from "./bindings";
import { CoreRequestError } from "./core-error";
import type { Transport } from "./transport";

/** A mail account with this user name has a revoked grant: "Test connection" finds it. */
export const MOCK_REVOKED_USER = "revoked";

export type ReauthCalls = Pick<
  Transport,
  "accountReauth" | "accountCheckLogin" | "accountsNeedingAuth"
>;

interface ReauthOptions {
  accounts: AccountSummary[];
  emit: (event: CoreEventPayload) => void;
}

function later<T>(fn: () => T): Promise<T> {
  return Promise.resolve().then(fn);
}

// ANCHOR: mock_reauth_calls
/**
 * "Test connection" and "Sign in again" played from fixtures: a
 * `revoked@…` account's check fails once with `AccountNeedsAuth`, and a new
 * sign-in clears it.
 */
export function reauthCalls({ accounts, emit }: ReauthOptions): ReauthCalls {
  const needing = new Set<AccountId>();
  const revoked = new Set<AccountId>();
  const known = (id: AccountId) =>
    accounts.find((a) => a.id === id) ??
    (() => {
      throw new CoreRequestError({
        kind: "InvalidInput",
        message: `no account AccountId(${String(id)})`,
      });
    })();
  return {
    accountCheckLogin: (id) =>
      later(() => {
        const account = known(id);
        const user = account.email?.split("@")[0] ?? "";
        if (user !== MOCK_REVOKED_USER || revoked.has(id)) return;
        revoked.add(id);
        needing.add(id);
        emit({ kind: "AccountNeedsAuth", account: id });
        throw new CoreRequestError({
          kind: "InvalidInput",
          message: "the sign-in has expired or was revoked",
        });
      }),
    accountReauth: (id) =>
      later(() => {
        known(id);
        needing.delete(id);
        emit({ kind: "AccountsChanged" });
      }),
    accountsNeedingAuth: () => later(() => [...needing]),
  };
}
// ANCHOR_END: mock_reauth_calls
