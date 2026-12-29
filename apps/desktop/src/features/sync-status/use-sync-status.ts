import { useSyncExternalStore } from "react";

import type { AccountSyncStatus } from "@/shared/core-client";

import { summarize, type SyncSummary } from "./sync-status.logic";
import {
  useSyncProgressFeed,
  useSyncProgressStore,
  useSyncStatusQuery,
} from "./sync-status.queries";

/** Seconds, ticking once a minute so "2 min ago" ages while the app sits. */
function useNowSeconds(): number {
  return useSyncExternalStore(
    (notify) => {
      const timer = setInterval(notify, 60_000);
      return () => {
        clearInterval(timer);
      };
    },
    () => Math.floor(Date.now() / 60_000) * 60,
    () => 0,
  );
}

// ANCHOR: use_sync_status
/**
 * The footer's summary and the per-account list behind the popover:
 * the `sync_status` query, refetched on status changes, plus the live
 * `SyncProgress` events for the counts and the bar.
 */
export function useSyncStatus(): {
  summary: SyncSummary | null;
  accounts: AccountSyncStatus[];
  /** Unix seconds, ticking once a minute. */
  now: number;
} {
  useSyncProgressFeed();
  const statuses = useSyncStatusQuery().data ?? [];
  const progress = useSyncProgressStore((state) => state.byAccount);
  const now = useNowSeconds();
  // A progress event means a sync runs even before the query catches up.
  const live = statuses.map((status) =>
    status.current === null && progress[status.account] && status.state === "online"
      ? { ...status, current: "folders" }
      : status,
  );
  return { summary: summarize(live, progress, now), accounts: statuses, now };
}
// ANCHOR_END: use_sync_status
