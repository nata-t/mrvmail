import { describe, expect, it } from "vitest";

import { parsePx, readPaneMetrics } from "./pane-metrics.logic";

describe("pane metrics", () => {
  it("reads pixel lengths only", () => {
    expect(parsePx("244px")).toBe(244);
    expect(parsePx(" 12.5px ")).toBe(12.5);
    expect(parsePx("")).toBeUndefined();
    expect(parsePx("20rem")).toBeUndefined();
  });

  it("maps the layout tokens", () => {
    const tokens: Record<string, string> = {
      "--sidebar-width": "244px",
      "--list-min-width": "360px",
    };
    const metrics = readPaneMetrics({ getPropertyValue: (name) => tokens[name] ?? "" });
    expect(metrics).toEqual({
      sidebarWidth: 244,
      listMinWidth: 360,
      readerMinWidth: undefined,
      paneMinHeight: undefined,
    });
  });
});
