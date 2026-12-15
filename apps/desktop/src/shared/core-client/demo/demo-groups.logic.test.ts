import { describe, expect, it } from "vitest";

import { MessageFlag } from "../mail-flags";
import type { MessageRow } from "../bindings";
import { dateGroupKey, withGroupHeaders } from "./demo-groups.logic";

const NOW = new Date(2026, 11, 15, 12, 0).getTime();
const DAY = 86_400_000;

function row(id: number, date: number, flags: number = MessageFlag.Read): MessageRow {
  return {
    id,
    thread_id: null,
    date,
    sender: null,
    sender_name: `Sender ${String(id % 2)}`,
    recipients: null,
    subject: null,
    snippet: null,
    flags,
    has_attachments: false,
  };
}

describe("demo groups", () => {
  it("puts dates in the core's bands", () => {
    expect(dateGroupKey(NOW, NOW)).toBe("today");
    expect(dateGroupKey(NOW - DAY, NOW)).toBe("yesterday");
    expect(dateGroupKey(NOW - 5 * DAY, NOW)).toBe("last-7-days");
    expect(dateGroupKey(NOW - 10 * DAY, NOW)).toBe("last-14-days");
    expect(dateGroupKey(new Date(2025, 2, 1).getTime(), NOW)).toBe("2025");
    expect(dateGroupKey(NOW + 2 * 3_600_000, NOW)).toBe("future");
  });

  it("adds a counted heading before each run", () => {
    const rows = [row(1, NOW), row(2, NOW - 3_600_000), row(3, NOW - DAY)];
    const grouped = withGroupHeaders(rows, "Date", NOW);
    const shown = grouped.map((r) => {
      if (r.kind === "GroupHeader") return `${r.key}:${String(r.message_count)}`;
      return r.kind === "Message" ? r.id : -1;
    });
    expect(shown).toEqual(["today:2", 1, 2, "yesterday:1", 3]);
  });

  it("groups starred first under the core's key", () => {
    const grouped = withGroupHeaders([row(1, NOW, MessageFlag.Marked)], "MarkedFlag", NOW);
    expect(grouped[0]).toEqual({ kind: "GroupHeader", key: "0", message_count: 1 });
  });
});
