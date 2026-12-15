import { describe, expect, it } from "vitest";

import { locate, pagesFor } from "./virtual-rows.logic";

describe("pagesFor", () => {
  it("covers the visible rows and adds the next page as a buffer", () => {
    expect(pagesFor({ start: 0, end: 29 }, 200_000)).toEqual([0, 1]);
    expect(pagesFor({ start: 95, end: 124 }, 200_000)).toEqual([0, 1, 2]);
    expect(pagesFor({ start: 50_000, end: 50_029 }, 200_000)).toEqual([500, 501]);
  });

  it("adds no buffer past the last page", () => {
    expect(pagesFor({ start: 199_980, end: 199_999 }, 200_000)).toEqual([1999]);
    expect(pagesFor({ start: 0, end: 40 }, 30)).toEqual([0]);
  });

  it("clamps a range that runs past the end", () => {
    expect(pagesFor({ start: 180, end: 260 }, 250)).toEqual([1, 2]);
  });

  it("has nothing to load for an empty list or range", () => {
    expect(pagesFor({ start: 0, end: 10 }, 0)).toEqual([]);
    expect(pagesFor({ start: 5, end: 4 }, 100)).toEqual([]);
  });

  it("uses the given page size", () => {
    expect(pagesFor({ start: 0, end: 9 }, 100, 10)).toEqual([0, 1]);
  });
});

describe("locate", () => {
  it("finds a row's page and slot", () => {
    expect(locate(0)).toEqual({ page: 0, slot: 0 });
    expect(locate(50_042)).toEqual({ page: 500, slot: 42 });
    expect(locate(25, 10)).toEqual({ page: 2, slot: 5 });
  });
});
