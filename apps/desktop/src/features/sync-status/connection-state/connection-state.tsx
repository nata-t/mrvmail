// design-ref: sync-status, tooltip | one more muted status line in the 9.9.3 account block (U21 Wikis fig:SMhKvO:2:28233: 20px icon + Regular 14 muted text), button.tsx ghost sm for Retry now and Sign in again; U1 check, refresh, warning, lock, error; no capture (missing-reference)
import { useEffect, useState } from "react";

import { openAccountSettings, useAccountDetails } from "@/features/account-settings";
import { useTransport, type ConnectionState } from "@/shared/core-client";
import { Button, Icon, type IconName } from "@/shared/design-system";

import { describeConnection, type ConnectionTone } from "./connection-state.logic";
import { useConnection } from "./connection-state.store";

const TONE: Record<ConnectionTone, string> = {
  live: "text-success",
  muted: "text-text-muted",
  warning: "text-warning",
  danger: "text-danger",
};

const ICON: Record<ConnectionState["kind"], IconName> = {
  connecting: "refresh",
  idle: "check",
  polling: "refresh",
  offline: "warning",
  reconnecting: "warning",
  needs_auth: "lock",
  failed: "error",
};

/** Unix seconds, ticking every second while `ticking` (a countdown shows). */
function useSeconds(ticking: boolean): number {
  const [now, setNow] = useState(() => Math.floor(Date.now() / 1000));
  useEffect(() => {
    if (!ticking) return undefined;
    const timer = setInterval(() => {
      setNow(Math.floor(Date.now() / 1000));
    }, 1000);
    return () => {
      clearInterval(timer);
    };
  }, [ticking]);
  return now;
}

// ANCHOR: connection_state_line
/** How the account is kept current, with Retry now or Sign in again when that helps (10.3.6). */
export function ConnectionStateLine({ account }: { account: number }) {
  const state = useConnection(account);
  const transport = useTransport();
  const minutes = useAccountDetails(account).data?.settings["server.check_every_minutes"];
  const now = useSeconds(state?.kind === "reconnecting");
  if (!state) return null;
  const { label, tone, action } = describeConnection(state, now, minutes ?? 10);
  return (
    <div className="flex items-center gap-2">
      <Icon name={ICON[state.kind]} size="sm" className={TONE[tone]} />
      <span className="min-w-0 flex-1 truncate text-sm text-text-secondary">{label}</span>
      {action === "retry" && (
        <Button variant="ghost" size="sm" onClick={() => void transport.syncNowAll()}>
          Retry now
        </Button>
      )}
      {action === "sign_in" && (
        <Button
          variant="ghost"
          size="sm"
          onClick={() => {
            openAccountSettings(account);
          }}
        >
          Sign in again
        </Button>
      )}
    </div>
  );
}
// ANCHOR_END: connection_state_line
