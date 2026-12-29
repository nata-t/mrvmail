import { describe, expect, it } from "vitest";

import { describeConnection } from "./connection-state.logic";

const NOW = 1_000;

describe("describeConnection", () => {
  it.each([
    [{ kind: "connecting" } as const, "Connecting", "muted", undefined],
    [{ kind: "idle" } as const, "Live", "live", undefined],
    [{ kind: "polling" } as const, "Checking every 10 min", "muted", undefined],
    [{ kind: "offline" } as const, "Offline", "warning", undefined],
    [
      { kind: "reconnecting", retry_at: NOW + 32 } as const,
      "Reconnecting in 32 s",
      "warning",
      "retry",
    ],
    [
      { kind: "reconnecting", retry_at: NOW + 150 } as const,
      "Reconnecting in 3 min",
      "warning",
      "retry",
    ],
    [{ kind: "reconnecting", retry_at: NOW - 5 } as const, "Reconnecting", "warning", "retry"],
    [{ kind: "needs_auth" } as const, "Needs sign-in", "danger", "sign_in"],
    [{ kind: "failed" } as const, "Can't connect", "danger", undefined],
  ])("%o reads %s", (state, label, tone, action) => {
    expect(describeConnection(state, NOW)).toEqual({ label, tone, ...(action ? { action } : {}) });
  });

  it("names the account's own check interval", () => {
    expect(describeConnection({ kind: "polling" }, NOW, 30).label).toBe("Checking every 30 min");
  });
});
