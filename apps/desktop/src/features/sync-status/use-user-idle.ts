import { useEffect } from "react";

import { useTransport } from "@/shared/core-client";

/** Thunderbird's `kIdleTimeInSec`: no input for this long counts as idle. */
export const IDLE_AFTER_MS = 10_000;

const ACTIVITY_EVENTS = ["pointerdown", "pointermove", "keydown", "wheel"] as const;

// ANCHOR: use_user_idle
/**
 * Reports to the core when the user has been idle for `IDLE_AFTER_MS` and
 * again on the first input after that, so bodies prefetch only while the
 * app sits unused (`nsAutoSyncManager`'s `mail:appIdle`).
 */
export function useUserIdle(): void {
  const transport = useTransport();
  useEffect(() => {
    let idle = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const report = (next: boolean) => {
      if (idle === next) return;
      idle = next;
      void transport.syncSetUserIdle(next).catch(() => undefined);
    };
    const arm = () => {
      clearTimeout(timer);
      timer = setTimeout(() => {
        report(true);
      }, IDLE_AFTER_MS);
    };
    const onActivity = () => {
      report(false);
      arm();
    };
    for (const name of ACTIVITY_EVENTS)
      window.addEventListener(name, onActivity, { passive: true });
    arm();
    return () => {
      clearTimeout(timer);
      for (const name of ACTIVITY_EVENTS) window.removeEventListener(name, onActivity);
    };
  }, [transport]);
}
// ANCHOR_END: use_user_idle

/** Mounts the idle report once, near the app root. */
export function UserIdleReporter() {
  useUserIdle();
  return null;
}
