import { describe, expect, it } from "vitest";

import { windowRoute } from "./window-route";

describe("windowRoute", () => {
  it("reads a reader window's message", () => {
    expect(windowRoute("?window=reader&message=7")).toEqual({ kind: "reader", messageId: 7 });
  });

  it("is the app for anything else", () => {
    for (const search of [
      "",
      "?perf=list",
      "?window=reader",
      "?window=reader&message=x",
      "?window=reader&message=-2",
      "?window=other&message=7",
    ]) {
      expect(windowRoute(search)).toEqual({ kind: "main" });
    }
  });
});
