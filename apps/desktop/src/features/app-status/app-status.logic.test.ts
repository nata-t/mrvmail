import { describe, expect, it } from "vitest";

import { coreInfoFixture } from "./app-status.fixtures";
import { formatBytes, statusRows } from "./app-status.logic";

describe("formatBytes", () => {
  it("keeps small sizes in bytes", () => {
    expect(formatBytes(512)).toBe("512 bytes");
  });

  it("shows one decimal below 10 and whole numbers above", () => {
    expect(formatBytes(4096)).toBe("4 KB");
    expect(formatBytes(1_258_291)).toBe("1.2 MB");
    expect(formatBytes(20_480)).toBe("20 KB");
  });
});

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
