import { create } from "zustand";

import type { AccountId } from "@/shared/core-client";

export interface SelectedAccountStore {
  /** The account the Accounts page shows, or `null` for the list of accounts. */
  accountId: AccountId | null;
  select: (accountId: AccountId | null) => void;
}

/** Which account the settings tab's Accounts page is on. Not saved: a new session starts at the list. */
export const useSelectedAccount = create<SelectedAccountStore>((set) => ({
  accountId: null,
  select: (accountId) => {
    set({ accountId });
  },
}));
