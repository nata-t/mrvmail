// design-ref: sync-status, tooltip | U21 callout blocks (Wikis fig:SMhKvO:2:28233: a 20px icon, a SemiBold 14 title, Regular 14 muted text on --surface-raised) as one block per account; U19 popover chrome; button.tsx secondary for Sync now; U1 refresh, warning, check; no capture (missing-reference)
import { useMutation } from "@tanstack/react-query";

import { useAccounts } from "@/features/account-setup";
import { useTransport, type AccountSyncStatus } from "@/shared/core-client";
import { Button, Icon, toast } from "@/shared/design-system";

import { ConnectionStateLine } from "../connection-state/connection-state";
import { detailOf } from "../sync-status.logic";

const STATE_TEXT: Record<AccountSyncStatus["state"], string> = {
  connecting: "Connecting",
  online: "Up to date",
  offline: "Offline",
  needs_auth: "Needs sign-in",
};

function AccountRow({ status, now }: { status: AccountSyncStatus; now: number }) {
  const transport = useTransport();
  const accounts = useAccounts().data ?? [];
  const name =
    accounts.find((a) => a.id === status.account)?.display_name ??
    `Account ${String(status.account)}`;
  const syncNow = useMutation({
    mutationFn: () => transport.syncNow(status.account),
    onError: (error: unknown) => {
      toast(error instanceof Error ? error.message : "Sync failed");
    },
  });
  const headline = status.current ? `Syncing ${status.current}` : STATE_TEXT[status.state];
  return (
    <li className="flex flex-col gap-1 px-4 py-3">
      <div className="flex items-center gap-2">
        <Icon
          name={
            status.state === "online"
              ? "check"
              : status.state === "connecting"
                ? "refresh"
                : "warning"
          }
          size="sm"
          className={
            status.state === "online" || status.state === "connecting"
              ? "text-text-muted"
              : "text-danger"
          }
        />
        <span className="min-w-0 flex-1 truncate text-sm font-semibold text-text-primary">
          {name}
        </span>
        <Button
          variant="secondary"
          size="sm"
          disabled={syncNow.isPending || status.current !== null}
          onClick={() => {
            syncNow.mutate();
          }}
        >
          Sync now
        </Button>
      </div>
      <p className="text-sm text-text-secondary">{headline}</p>
      <ConnectionStateLine account={status.account} />
      <p className="text-xs text-text-muted">{detailOf(status, now)}</p>
    </li>
  );
}

// ANCHOR: status_popover
/** Every account: its state, the folder in progress, the last sync and error, and Sync now. `now` is Unix seconds. */
export function StatusPopover({ accounts, now }: { accounts: AccountSyncStatus[]; now: number }) {
  return (
    <section aria-label="Sync status">
      <h2 className="border-b border-divider px-4 py-2 text-xs font-semibold text-text-muted">
        Accounts
      </h2>
      <ul className="flex flex-col divide-y divide-divider">
        {accounts.map((status) => (
          <AccountRow key={status.account} status={status} now={now} />
        ))}
      </ul>
    </section>
  );
}
// ANCHOR_END: status_popover
