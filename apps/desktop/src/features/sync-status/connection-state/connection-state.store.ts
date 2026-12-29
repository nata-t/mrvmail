import { create } from "zustand";

import { useCoreEvent, type ConnectionState } from "@/shared/core-client";

interface ConnectionStore {
  byAccount: Record<number, ConnectionState>;
  set: (account: number, state: ConnectionState) => void;
}

/** The last connection state each supervisor reported (`AccountConnection`). */
export const useConnectionStore = create<ConnectionStore>((set) => ({
  byAccount: {},
  set: (account, state) => {
    set((store) => ({ byAccount: { ...store.byAccount, [account]: state } }));
  },
}));

/** Feeds the store from the core's events; mounted with the account status feed. */
export function useConnectionFeed(): void {
  const update = useConnectionStore((store) => store.set);
  useCoreEvent("AccountConnection", (event) => {
    update(event.account, event.state);
  });
}

/** One account's connection, or `undefined` before its supervisor spoke. */
export function useConnection(account: number): ConnectionState | undefined {
  return useConnectionStore((store) => store.byAccount[account]);
}
