import { describe, expect, it } from "vitest";

import {
  selectNext,
  selectNextUnread,
  selectPrevious,
  selectPreviousUnread,
  type SelectableRow,
} from "./selection.logic";

// ids 1..5; 2 and 4 are unread
const rows: SelectableRow[] = [1, 2, 3, 4, 5].map((id) => ({ id, unread: id === 2 || id === 4 }));

describe("selectNext and selectPrevious", () => {
  it("move one row and stop at the ends", () => {
    expect(selectNext(rows, 3)).toBe(4);
    expect(selectNext(rows, 5)).toBeNull();
    expect(selectPrevious(rows, 3)).toBe(2);
    expect(selectPrevious(rows, 1)).toBeNull();
  });

  it("start from the first or last row with nothing selected", () => {
    expect(selectNext(rows, null)).toBe(1);
    expect(selectPrevious(rows, null)).toBe(5);
    expect(selectNext([], null)).toBeNull();
  });
});

describe("selectNextUnread", () => {
  it("finds the next unread row", () => {
    expect(selectNextUnread(rows, 1)).toBe(2);
    expect(selectNextUnread(rows, 2)).toBe(4);
    expect(selectNextUnread(rows, null)).toBe(2);
  });

  it("wraps to the top after the last unread row", () => {
    expect(selectNextUnread(rows, 4)).toBe(2);
    expect(selectNextUnread(rows, 5)).toBe(2);
  });

  it("finds nothing when the only unread row is the current one", () => {
    const one = rows.map((row) => ({ ...row, unread: row.id === 3 }));
    expect(selectNextUnread(one, 3)).toBeNull();
    expect(
      selectNextUnread(
        rows.map((row) => ({ ...row, unread: false })),
        1,
      ),
    ).toBeNull();
  });
});

describe("selectPreviousUnread", () => {
  it("finds the previous unread row and stops at the top", () => {
    expect(selectPreviousUnread(rows, 5)).toBe(4);
    expect(selectPreviousUnread(rows, 4)).toBe(2);
    expect(selectPreviousUnread(rows, 2)).toBeNull();
  });

  it("searches from the bottom with nothing selected", () => {
    expect(selectPreviousUnread(rows, null)).toBe(4);
  });
});
