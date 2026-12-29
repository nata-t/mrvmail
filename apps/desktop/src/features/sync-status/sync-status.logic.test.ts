import { describe, expect, it } from "vitest";

import type { AccountSyncStatus } from "@/shared/core-client";

import { ago, summarize, syncingLabel } from "./sync-status.logic";

const NOW = 1_000_000;

function status(overrides: Partial<AccountSyncStatus> = {}): AccountSyncStatus {
  return {
    account: 1,
    state: "online",
    current: null,
    last_sync_at: NOW - 120,
    last_error: null,
    ...overrides,
  };
}

describe("summarize", () => {
  it("is empty before any account reported", () => {
    expect(summarize([], {}, NOW)).toBeNull();
  });

  it("says up to date with the oldest account's last sync", () => {
    const summary = summarize(
      [status(), status({ account: 2, last_sync_at: NOW - 3_700 })],
      {},
      NOW,
    );
    expect(summary?.kind).toBe("up_to_date");
    expect(summary?.label).toBe("Up to date · 1 h ago");
  });

  it("shows the folder and the counts while a sync runs", () => {
    const syncing = status({ current: "INBOX" });
    const progress = {
      1: { account: 1, folder: 5, stage: "headers" as const, done: 12_400, total: 50_000 },
    };
    const summary = summarize([syncing], progress, NOW);
    expect(summary?.kind).toBe("syncing");
    expect(summary?.label).toBe("Syncing INBOX — 12,400 of 50,000");
    expect(summary?.progress).toEqual({ done: 12_400, total: 50_000 });
  });

  it("ranks sign-in, offline and errors above up to date", () => {
    const offline = status({ account: 2, state: "offline", last_error: "connection reset" });
    expect(summarize([status(), offline], {}, NOW)?.kind).toBe("offline");
    const auth = status({ account: 3, state: "needs_auth" });
    expect(summarize([status(), offline, auth], {}, NOW)?.kind).toBe("needs_auth");
    const failed = status({ account: 4, last_error: "NO [LIMIT]" });
    const summary = summarize([status(), failed], {}, NOW);
    expect(summary?.kind).toBe("error");
    expect(summary?.detail).toBe("Last sync 2 min ago · Last error: NO [LIMIT]");
  });
});

describe("ago and syncingLabel", () => {
  it("rounds down to the largest unit", () => {
    expect(ago(NOW - 5, NOW)).toBe("just now");
    expect(ago(NOW - 125, NOW)).toBe("2 min ago");
    expect(ago(NOW - 2 * 86_400, NOW)).toBe("2 days ago");
    expect(ago(NOW - 86_400, NOW)).toBe("yesterday");
  });

  it("leaves the counts out until the total is known", () => {
    expect(syncingLabel("INBOX", undefined)).toBe("Syncing INBOX");
    expect(syncingLabel(null, { account: 1, folder: 1, stage: "headers", done: 1, total: 0 })).toBe(
      "Syncing folders",
    );
  });
});
