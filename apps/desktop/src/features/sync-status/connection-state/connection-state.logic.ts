import type { ConnectionState } from "@/shared/core-client";

/** How the line looks: live, quiet, a problem that fixes itself, one that needs you. */
export type ConnectionTone = "live" | "muted" | "warning" | "danger";

export interface ConnectionDescription {
  label: string;
  tone: ConnectionTone;
  /** "Retry now" while waiting to reconnect, "Sign in again" when the login was refused. */
  action?: "retry" | "sign_in";
}

/** "in 32 s", "in 2 min": the wait before the next try. */
function wait(seconds: number): string {
  if (seconds < 60) return `in ${String(seconds)} s`;
  return `in ${String(Math.ceil(seconds / 60))} min`;
}

// ANCHOR: describe_connection
/**
 * One account's connection as the sync status says it (10.3.6): "Live" in
 * IDLE, "Checking every 10 min" when polled, "Offline", "Reconnecting in
 * 32 s" with Retry now, "Needs sign-in" with Sign in again. `now` is Unix
 * seconds; `checkMinutes` is the account's `server.check_every_minutes`.
 */
export function describeConnection(
  state: ConnectionState,
  now: number,
  checkMinutes = 10,
): ConnectionDescription {
  switch (state.kind) {
    case "connecting":
      return { label: "Connecting", tone: "muted" };
    case "idle":
      return { label: "Live", tone: "live" };
    case "polling":
      return { label: `Checking every ${String(checkMinutes)} min`, tone: "muted" };
    case "offline":
      return { label: "Offline", tone: "warning" };
    case "reconnecting": {
      const left = Math.max(0, state.retry_at - now);
      const label = left === 0 ? "Reconnecting" : `Reconnecting ${wait(left)}`;
      return { label, tone: "warning", action: "retry" };
    }
    case "needs_auth":
      return { label: "Needs sign-in", tone: "danger", action: "sign_in" };
    case "failed":
      return { label: "Can't connect", tone: "danger" };
  }
}
// ANCHOR_END: describe_connection
