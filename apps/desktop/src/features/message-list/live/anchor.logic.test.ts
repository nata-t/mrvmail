import { describe, expect, it } from "vitest";

import type { MessageRow, ViewRow } from "@/shared/core-client";

import { anchorAt, computeScrollAdjust, rowKey, rowMessageId } from "./anchor.logic";

function message(id: number): ViewRow {
  const row: MessageRow = {
    id,
    thread_id: 1,
    date: 0,
    sender: null,
    sender_name: null,
    recipients: null,
    subject: null,
    snippet: null,
    flags: 0,
    has_attachments: false,
  };
  return { kind: "Message", ...row };
}

describe("computeScrollAdjust", () => {
  const anchor = { messageId: 7, index: 20, scrollTop: 800 };

  it("keeps the visible rows in place when rows land above", () => {
    expect(computeScrollAdjust(anchor, 23, 40)).toBe(120);
  });

  it("scrolls back when rows above leave", () => {
    expect(computeScrollAdjust(anchor, 18, 40)).toBe(-80);
  });

  it("leaves the list alone at the top, so new mail slides in", () => {
    expect(computeScrollAdjust({ ...anchor, index: 0, scrollTop: 0 }, 1, 40)).toBe(0);
  });

  it("leaves the list alone when the anchor row is gone or didn't move", () => {
    expect(computeScrollAdjust(anchor, null, 40)).toBe(0);
    expect(computeScrollAdjust(anchor, 20, 40)).toBe(0);
  });
});

describe("anchorAt", () => {
  const rows = [message(1), message(2), message(3)];

  it("takes the row at the top of the viewport", () => {
    expect(anchorAt(85, 40, (i) => rows[i])).toEqual({ messageId: 3, index: 2, scrollTop: 85 });
  });

  it("has no anchor while the top row's page loads", () => {
    expect(anchorAt(400, 40, (i) => rows[i])).toBeNull();
  });
});

describe("row keys", () => {
  it("are per message, per thread and per heading, so they never collide", () => {
    const thread: ViewRow = {
      kind: "Thread",
      thread_id: 4,
      newest: { ...(message(9) as MessageRow) },
      message_count: 2,
      unread_count: 0,
      expanded: false,
    };
    const heading: ViewRow = { kind: "GroupHeader", key: "today", message_count: 2 };
    expect([thread, message(9), heading].map(rowKey)).toEqual(["t4", "m9", "gtoday"]);
    expect(rowKey(undefined, 5)).toBe("i5");
    expect(rowMessageId(thread)).toBe(9);
    expect(rowMessageId(heading)).toBeNull();
  });
});
