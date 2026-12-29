import type { AccountSyncStatus, SyncProgress } from "@/shared/core-client";

/** What the footer row says, with the worst account first. */
export type SyncSummaryKind =
  "connecting" | "syncing" | "up_to_date" | "offline" | "needs_auth" | "error";

export interface SyncSummary {
  kind: SyncSummaryKind;
  /** The row's label: "Up to date · 2 min ago", "Syncing INBOX — 12,400 of 50,000". */
  label: string;
  /** Headers done out of total while a sync runs, for the bar. */
  progress: { done: number; total: number } | null;
  /** The tooltip: the last sync time and the last error. */
  detail: string;
}

/** "just now", "2 min ago", "3 h ago", "yesterday", "4 days ago". */
export function ago(epochSec: number, nowSec: number): string {
  const seconds = Math.max(0, nowSec - epochSec);
  if (seconds < 60) return "just now";
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return `${String(minutes)} min ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${String(hours)} h ago`;
  const days = Math.floor(hours / 24);
  return days === 1 ? "yesterday" : `${String(days)} days ago`;
}

const COUNT = new Intl.NumberFormat("en-US");

/** "Syncing INBOX — 12,400 of 50,000", or without the counts before the total is known. */
export function syncingLabel(folder: string | null, progress: SyncProgress | undefined): string {
  const name = folder ?? "folders";
  if (!progress || progress.total === 0) return `Syncing ${name}`;
  return `Syncing ${name} — ${COUNT.format(progress.done)} of ${COUNT.format(progress.total)}`;
}

// ANCHOR: summarize
/**
 * One line for every account: a sync in progress wins, then a sign-in
 * needed, then offline, then a folder error, then "Up to date" with the
 * oldest last sync among the accounts, so the row never overstates.
 */
export function summarize(
  statuses: readonly AccountSyncStatus[],
  progressByAccount: Readonly<Record<number, SyncProgress>>,
  nowSec: number,
): SyncSummary | null {
  if (statuses.length === 0) return null;
  const syncing = statuses.find((s) => s.current !== null);
  if (syncing) {
    const progress = progressByAccount[syncing.account];
    return {
      kind: "syncing",
      label: syncingLabel(syncing.current, progress),
      progress: progress ? { done: progress.done, total: progress.total } : null,
      detail: detailOf(syncing, nowSec),
    };
  }
  const needsAuth = statuses.find((s) => s.state === "needs_auth");
  if (needsAuth) return plain("needs_auth", "Sign in needed", needsAuth, nowSec);
  const offline = statuses.find((s) => s.state === "offline");
  if (offline) return plain("offline", "Offline", offline, nowSec);
  const failed = statuses.find((s) => s.last_error !== null);
  if (failed) return plain("error", "Sync problem", failed, nowSec);
  const connecting = statuses.find((s) => s.state === "connecting");
  if (connecting) return plain("connecting", "Connecting", connecting, nowSec);
  const oldest = statuses.reduce((a, b) =>
    (a.last_sync_at ?? 0) <= (b.last_sync_at ?? 0) ? a : b,
  );
  const when = oldest.last_sync_at === null ? "" : ` · ${ago(oldest.last_sync_at, nowSec)}`;
  return plain("up_to_date", `Up to date${when}`, oldest, nowSec);
}
// ANCHOR_END: summarize

function plain(
  kind: SyncSummaryKind,
  label: string,
  status: AccountSyncStatus,
  nowSec: number,
): SyncSummary {
  return { kind, label, progress: null, detail: detailOf(status, nowSec) };
}

/** "Last sync 2 min ago · Last error: connection reset". */
export function detailOf(status: AccountSyncStatus, nowSec: number): string {
  const parts: string[] = [];
  parts.push(
    status.last_sync_at === null
      ? "Not synced yet"
      : `Last sync ${ago(status.last_sync_at, nowSec)}`,
  );
  if (status.last_error) parts.push(`Last error: ${status.last_error}`);
  return parts.join(" · ");
}
