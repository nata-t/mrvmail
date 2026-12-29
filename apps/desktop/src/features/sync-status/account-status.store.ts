import { create } from "zustand";

import { useCoreEvent, type AccountStatus } from "@/shared/core-client";

import { useConnectionFeed } from "./connection-state/connection-state.store";

export interface AccountStatusReport {
  status: AccountStatus;
  /** Why the account is offline or needs a sign-in, from the supervisor. */
  error: string | null;
}

interface AccountStatusStore {
  byAccount: Record<number, AccountStatusReport>;
  report: (account: number, report: AccountStatusReport) => void;
}

// ANCHOR: account_status_store
/** The last state each account's supervisor reported (`AccountStatusChanged`). */
export const useAccountStatusStore = create<AccountStatusStore>((set) => ({
  byAccount: {},
  report: (account, report) => {
    set((state) => ({ byAccount: { ...state.byAccount, [account]: report } }));
  },
}));

/** Feeds the store from the core's events; mount once where the sidebar lives. */
export function useAccountStatusFeed(): void {
  const report = useAccountStatusStore((state) => state.report);
  useConnectionFeed();
  useCoreEvent("AccountStatusChanged", (event) => {
    report(event.account, { status: event.status, error: event.error });
  });
}
// ANCHOR_END: account_status_store

/** One account's last report, or `undefined` before its supervisor spoke. */
export function useAccountStatus(account: number): AccountStatusReport | undefined {
  return useAccountStatusStore((state) => state.byAccount[account]);
}
