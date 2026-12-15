import { describe, expect, it } from "vitest";

import { groupLabel } from "./group-label.logic";

describe("groupLabel", () => {
  it("names the date groups, and shows years as they are", () => {
    expect(groupLabel("today", "Date")).toBe("Today");
    expect(groupLabel("last-7-days", "Date")).toBe("Last 7 days");
    expect(groupLabel("future", "Date")).toBe("Future");
    expect(groupLabel("2025", "Date")).toBe("2025");
  });

  it("says what a flag group means", () => {
    expect(groupLabel("0", "ReadFlag")).toBe("Unread");
    expect(groupLabel("1", "ReadFlag")).toBe("Read");
    expect(groupLabel("0", "MarkedFlag")).toBe("Starred");
    expect(groupLabel("4", "MarkedFlag")).toBe("Not starred");
  });

  it("shows other values, with a placeholder for an empty one", () => {
    expect(groupLabel("Weekly report", "Subject")).toBe("Weekly report");
    expect(groupLabel("", "Subject")).toBe("(no subject)");
    expect(groupLabel("", "Sender")).toBe("(none)");
  });
});
