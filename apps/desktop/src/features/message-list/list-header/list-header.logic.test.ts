import { describe, expect, it } from "vitest";

import { defaultViewOptions } from "../message-list.queries";
import { isGrouping, isSortColumn, SORT_COLUMNS, withSort } from "./list-header.logic";

describe("withSort", () => {
  it("starts a new column ascending, as sortThreadPane does", () => {
    expect(withSort(defaultViewOptions, "Subject")).toEqual({
      ...defaultViewOptions,
      sort: "Subject",
      descending: false,
    });
  });

  it("leaves the options alone for the current column", () => {
    expect(withSort(defaultViewOptions, "Date")).toBe(defaultViewOptions);
  });
});

describe("menu values", () => {
  it("offers Thunderbird's six sort columns", () => {
    expect(SORT_COLUMNS.map((entry) => entry.label)).toEqual([
      "Date",
      "Subject",
      "Sender",
      "Recipients",
      "Read",
      "Starred",
    ]);
  });

  it("recognizes only real columns and groupings", () => {
    expect(isSortColumn("Subject")).toBe(true);
    expect(isSortColumn("Size")).toBe(false);
    expect(isGrouping("Threaded")).toBe(true);
    expect(isGrouping("GroupedBySort")).toBe(true);
    expect(isGrouping("Grouped")).toBe(false);
  });
});
