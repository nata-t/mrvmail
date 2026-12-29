// design-ref: sync-status, sidebar, tooltip | U4 fig:Ml8zBe:1:132 Left sidebar footer rows (Settings, Help & support, Trash: 32px row, 20px icon, 14px label in --text-secondary, pinned at the bottom) seen via get_screenshot 2026-12-29; sidebar__default__light__01; progress.tsx under the label; tooltip.tsx for the last sync time; no capture shows a sync indicator (missing-reference); U1 refresh, warning, check, info
import {
  cn,
  Icon,
  Popover,
  PopoverContent,
  PopoverTrigger,
  Progress,
  Tooltip,
  TooltipContent,
  TooltipTrigger,
  type IconName,
} from "@/shared/design-system";

import { StatusPopover } from "./status-popover/status-popover";
import type { SyncSummaryKind } from "./sync-status.logic";
import { useSyncStatus } from "./use-sync-status";

const LOOKS: Record<SyncSummaryKind, { icon: IconName; className: string }> = {
  connecting: { icon: "refresh", className: "text-text-muted" },
  syncing: { icon: "refresh", className: "text-text-secondary" },
  up_to_date: { icon: "check", className: "text-text-secondary" },
  offline: { icon: "warning", className: "text-danger" },
  needs_auth: { icon: "warning", className: "text-warning" },
  error: { icon: "info", className: "text-warning" },
};

const rowClasses =
  "flex h-(--sidebar-row-height) w-full items-center gap-3 rounded-sm px-4 text-start text-sm font-label tracking-label text-text-secondary select-none hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-focus-ring outline-none";

// ANCHOR: sync_status
/**
 * The sidebar footer's sync row: "Up to date · 2 min ago", "Syncing INBOX —
 * 12,400 of 50,000" with a bar, "Offline", or a problem, each opening the
 * per-account popover. Nothing shows until an account has reported.
 */
export function SyncStatus() {
  const { summary, accounts, now } = useSyncStatus();
  if (!summary) return null;
  const look = LOOKS[summary.kind];
  const percent =
    summary.progress && summary.progress.total > 0
      ? Math.round((summary.progress.done / summary.progress.total) * 100)
      : null;
  return (
    <Popover>
      <Tooltip>
        <TooltipTrigger asChild>
          <PopoverTrigger asChild>
            <button
              type="button"
              aria-label={`Sync status: ${summary.label}`}
              data-sync-state={summary.kind}
              className={cn(rowClasses, "flex-col items-stretch justify-center gap-1 py-1")}
            >
              <span className="flex items-center gap-3">
                <Icon name={look.icon} size="sm" className={cn("shrink-0", look.className)} />
                <span className="min-w-0 flex-1 truncate">{summary.label}</span>
              </span>
              {percent !== null && (
                <Progress value={percent} aria-label="Sync progress" className="ml-8" />
              )}
            </button>
          </PopoverTrigger>
        </TooltipTrigger>
        <TooltipContent side="right">{summary.detail}</TooltipContent>
      </Tooltip>
      <PopoverContent side="right" align="end" className="w-80 p-0">
        <StatusPopover accounts={accounts} now={now} />
      </PopoverContent>
    </Popover>
  );
}
// ANCHOR_END: sync_status
