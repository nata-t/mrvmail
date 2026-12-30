import { describe, expect, it } from "vitest";

import type { ViewRow } from "@/shared/core-client";

import type { IndexedRow } from "../use-message-window";

import { arrivedAbove } from "./arrived.logic";

function rows(...ids: number[]) {
  return ids.map((id, index) => ({ index, row: { kind: "Message", id } as ViewRow }));
}

describe("arrivedAbove", () => {
  it("names the rows above the first one the list held", () => {
    expect([...arrivedAbove(rows(5, 4, 3), rows(7, 6, 5, 4, 3))]).toEqual([7, 6]);
  });

  it("is empty when nothing landed above", () => {
    expect(arrivedAbove(rows(5, 4), rows(5, 4, 2)).size).toBe(0);
  });

  it("skips date headings", () => {
    const heading: ViewRow = { kind: "GroupHeader", key: "today", message_count: 2 };
    const after: IndexedRow[] = [
      { index: 0, row: heading },
      ...rows(8, 5).map((r) => ({ ...r, index: r.index + 1 })),
    ];
    expect([...arrivedAbove(rows(5), after)]).toEqual([8]);
  });
});
