import { describe, expect, it } from "vitest";

import {
  loadOffset,
  nudge,
  referencesFor,
  saveOffset,
  surfacesOf,
  type ReferenceEntry,
} from "./overlay.logic";

const entries: ReferenceEntry[] = [
  {
    surface: "inbox-list",
    state: "default",
    theme: "light",
    file: "screenshots/a.png",
    also: ["inbox-row"],
  },
  { surface: "inbox-row", state: "hover", theme: "dark", file: "screenshots/b.png" },
  { surface: "sidebar", state: "default", theme: "light", file: "screenshots/c.png" },
];

describe("overlay logic", () => {
  it("nudges 1px per arrow key and 10px with Shift", () => {
    expect(nudge({ x: 0, y: 0 }, "ArrowRight", false)).toEqual({ x: 1, y: 0 });
    expect(nudge({ x: 5, y: 5 }, "ArrowUp", true)).toEqual({ x: 5, y: -5 });
    expect(nudge({ x: 0, y: 0 }, "Enter", false)).toBeNull();
  });

  it("lists surfaces, including those reached through `also`", () => {
    expect(surfacesOf(entries)).toEqual(["inbox-list", "inbox-row", "sidebar"]);
  });

  it("puts a surface's own captures before larger ones that show it", () => {
    expect(referencesFor(entries, "inbox-row").map((e) => e.file)).toEqual([
      "screenshots/b.png",
      "screenshots/a.png",
    ]);
  });

  it("saves and restores an offset per reference", () => {
    saveOffset(window.localStorage, "screenshots/a.png", { x: 3, y: -2 });
    expect(loadOffset(window.localStorage, "screenshots/a.png")).toEqual({ x: 3, y: -2 });
    expect(loadOffset(window.localStorage, "screenshots/other.png")).toEqual({ x: 0, y: 0 });
  });

  it("survives missing or broken storage", () => {
    window.localStorage.setItem("mrv.overlay.offset:bad", "{nope");
    expect(loadOffset(window.localStorage, "bad")).toEqual({ x: 0, y: 0 });
    expect(loadOffset(undefined, "x")).toEqual({ x: 0, y: 0 });
    expect(() => {
      saveOffset(undefined, "x", { x: 1, y: 1 });
    }).not.toThrow();
  });
});
