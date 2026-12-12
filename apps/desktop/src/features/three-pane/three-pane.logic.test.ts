import { describe, expect, it } from "vitest";

import { panelsFor } from "./three-pane.logic";
import type { PaneLayout, PaneMode } from "./three-pane.types";

const modes: PaneMode[] = ["split-vertical", "split-horizontal", "full"];
const layout = (mode: PaneMode, sidebarVisible: boolean, readerVisible: boolean): PaneLayout => ({
  mode,
  sidebarVisible,
  readerVisible,
});

describe("panelsFor", () => {
  it.each(modes)("%s keeps the sidebar only when it is visible", (mode) => {
    expect(panelsFor(layout(mode, true, true)).sidebar).toBe(true);
    expect(panelsFor(layout(mode, false, true)).sidebar).toBe(false);
  });

  it("puts list and reader side by side in split-vertical", () => {
    expect(panelsFor(layout("split-vertical", true, true))).toEqual({
      sidebar: true,
      orientation: "horizontal",
      panes: ["list", "reader"],
      backToList: false,
    });
  });

  it("stacks the reader below the list in split-horizontal", () => {
    const plan = panelsFor(layout("split-horizontal", true, true));
    expect(plan).toMatchObject({ orientation: "vertical", panes: ["list", "reader"] });
  });

  it.each(["split-vertical", "split-horizontal"] as const)(
    "%s with the reader hidden shows only the list",
    (mode) => {
      expect(panelsFor(layout(mode, true, false), "reader").panes).toEqual(["list"]);
    },
  );

  it("shows the list or the reader in full view, never both", () => {
    expect(panelsFor(layout("full", true, true), "list")).toMatchObject({
      panes: ["list"],
      backToList: false,
    });
    expect(panelsFor(layout("full", true, true), "reader")).toMatchObject({
      panes: ["reader"],
      backToList: true,
    });
  });

  it("full view with the reader hidden stays on the list", () => {
    expect(panelsFor(layout("full", false, false), "reader")).toEqual({
      sidebar: false,
      orientation: "horizontal",
      panes: ["list"],
      backToList: false,
    });
  });
});
