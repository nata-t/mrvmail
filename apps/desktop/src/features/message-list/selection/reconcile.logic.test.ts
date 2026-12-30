import { describe, expect, it } from "vitest";

import type { ViewRow } from "@/shared/core-client";

import type { IndexedRow } from "../use-message-window";
import { reconcileSelection } from "./reconcile.logic";

function message(id: number): ViewRow {
  return {
    kind: "Message",
    id,
    thread_id: null,
    date: 0,
    sender: null,
    sender_name: null,
    recipients: null,
    subject: null,
    snippet: null,
    flags: 0,
    has_attachments: false,
  };
}

function window(ids: number[], first = 0, total = ids.length + first) {
  return { rows: ids.map((id, i) => ({ index: first + i, row: message(id) })), total };
}

describe("reconcileSelection", () => {
  it("keeps a message that is still there and follows its new index", () => {
    expect(reconcileSelection({ id: 5, index: 2 }, window([9, 8, 7, 5, 4]))).toEqual({
      id: 5,
      index: 3,
    });
  });

  it("moves to the row now at the old index when the message left", () => {
    // 5 was at index 2 and was expunged elsewhere: 4 slid up into its place.
    expect(reconcileSelection({ id: 5, index: 2 }, window([8, 7, 4, 3]))).toEqual({
      id: 4,
      index: 2,
    });
  });

  it("takes the new last row when the last message left", () => {
    expect(reconcileSelection({ id: 3, index: 3 }, window([8, 7, 4]))).toEqual({
      id: 4,
      index: 2,
    });
  });

  it("clears the selection when the view emptied", () => {
    expect(reconcileSelection({ id: 3, index: 0 }, window([]))).toEqual({ id: null, index: null });
  });

  it("waits while the rows around the old index aren't loaded", () => {
    const prev = { id: 5, index: 250 };
    expect(reconcileSelection(prev, window([1, 2, 3], 0, 400))).toBe(prev);
  });

  it("skips a date heading at the old index", () => {
    const heading: IndexedRow = {
      index: 1,
      row: { kind: "GroupHeader", key: "yesterday", message_count: 1 },
    };
    const rows = [{ index: 0, row: message(9) }, heading, { index: 2, row: message(4) }];
    expect(reconcileSelection({ id: 5, index: 1 }, { rows, total: 3 })).toEqual({
      id: 4,
      index: 2,
    });
  });

  it("leaves no selection alone", () => {
    const none = { id: null, index: null };
    expect(reconcileSelection(none, window([1]))).toBe(none);
  });
});
