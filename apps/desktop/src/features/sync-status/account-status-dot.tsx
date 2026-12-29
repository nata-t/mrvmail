// design-ref: sync-status, sidebar-item | missing-reference (no capture shows a status indicator); the dot takes the colored view icons of sidebar-item__default__light__01 (green --success, golden --warning, red --danger, derived in 2.2.3) at 8px, at the row's end where the reference puts counts; tooltip.tsx
import type { AccountStatus } from "@/shared/core-client";
import { cn, Tooltip, TooltipContent, TooltipTrigger } from "@/shared/design-system";

import { useAccountStatus } from "./account-status.store";

const LOOKS: Record<AccountStatus, { label: string; className: string }> = {
  connecting: { label: "Connecting", className: "bg-text-muted" },
  online: { label: "Online", className: "bg-success" },
  offline: { label: "Offline", className: "bg-danger" },
  needs_auth: { label: "Needs sign-in", className: "bg-warning" },
};

// ANCHOR: account_status_dot
/**
 * An 8px dot after an account's name: green online, red offline, golden
 * when a sign-in is needed, muted while connecting. The tooltip carries the
 * last error. Nothing shows until the account's supervisor has reported.
 * The full sync status comes in 9.9.
 */
export function AccountStatusDot({ account }: { account: number }) {
  const report = useAccountStatus(account);
  if (!report) {
    return null;
  }
  const look = LOOKS[report.status];
  const text = report.error ? `${look.label}: ${report.error}` : look.label;
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <span
          role="img"
          aria-label={text}
          data-status={report.status}
          className={cn("inline-block size-2 shrink-0 rounded-full", look.className)}
        />
      </TooltipTrigger>
      <TooltipContent side="right">{text}</TooltipContent>
    </Tooltip>
  );
}
// ANCHOR_END: account_status_dot
