import { describe, expect, it } from "vitest";

import { coreInfoFixture } from "./app-status.fixtures";
import { statusRows } from "./app-status.logic";

describe("statusRows", () => {
  it("lists the four values in order", () => {
    expect(statusRows(coreInfoFixture).map((row) => row.label)).toEqual([
      "Version",
      "Data folder",
      "Schema version",
      "Database size",
    ]);
  });
});
