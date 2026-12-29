import { useQuery } from "@tanstack/react-query";
import { create } from "zustand";

import {
  defineQueryKeys,
  registerInvalidation,
  useCoreEvent,
  useTransport,
  type SyncProgress,
} from "@/shared/core-client";

export const syncStatusKeys = defineQueryKeys("sync-status", {
  list: () => [],
});

// A state change or a finished folder changes the summary; refetch.
registerInvalidation("AccountStatusChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: syncStatusKeys.all });
});
registerInvalidation("FolderCountsChanged", (_event, queryClient) => {
  void queryClient.invalidateQueries({ queryKey: syncStatusKeys.all });
});

/** Every account's sync state from the core (`sync_status`). */
export function useSyncStatusQuery() {
  const transport = useTransport();
  return useQuery({
    queryKey: syncStatusKeys.list(),
    queryFn: () => transport.syncStatus(),
    // The footer is always on screen; a sync that stalls still ages out.
    refetchInterval: 60_000,
  });
}

interface ProgressStore {
  byAccount: Record<number, SyncProgress>;
  report: (progress: SyncProgress) => void;
  clear: (account: number) => void;
}

/** The latest `SyncProgress` per account, cleared when the account's status changes. */
export const useSyncProgressStore = create<ProgressStore>((set) => ({
  byAccount: {},
  report: (progress) => {
    set((state) => ({ byAccount: { ...state.byAccount, [progress.account]: progress } }));
  },
  clear: (account) => {
    set((state) => ({
      byAccount: Object.fromEntries(
        Object.entries(state.byAccount).filter(([key]) => Number(key) !== account),
      ),
    }));
  },
}));

/** Feeds the progress store from the core's events; mount once with the footer. */
export function useSyncProgressFeed(): void {
  const report = useSyncProgressStore((state) => state.report);
  const clear = useSyncProgressStore((state) => state.clear);
  useCoreEvent("SyncProgress", (event) => {
    report(event.progress);
  });
  useCoreEvent("AccountStatusChanged", (event) => {
    clear(event.account);
  });
}
