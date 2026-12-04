import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { LibraryBrowser } from "./library-browser";
import { entriesFor, groupByKind, thumbnailUrl, type LibraryEntry } from "./library.logic";

const entry = (over: Partial<LibraryEntry>): LibraryEntry => ({
  id: "x",
  source: "figma",
  label: "x",
  kind: "website-page",
  description: "",
  surfaces: [],
  usage_rows: [],
  ...over,
});

const library = [
  entry({
    id: "fig:b8rhGY:14363:11",
    label: "Icons",
    kind: "icon-set",
    surfaces: ["*"],
    usage_rows: ["U1"],
  }),
  entry({
    id: "fig:Ml8zBe:1:174",
    label: "Page 2",
    kind: "app-screen",
    surfaces: ["sidebar", "thread-view"],
  }),
  entry({ id: "fig:SMhKvO:2:26722", label: "Contact Sales", surfaces: ["settings-row"] }),
  entry({ id: "fig:b8rhGY:14367:163", label: "Full pack", kind: "pack-preview", surfaces: ["*"] }),
  entry({
    id: "shot:screenshots/sidebar__default__light__01.png",
    source: "screenshot",
    label: "sidebar__default__light__01",
    kind: "surface-capture",
    path: "design/references/screenshots/sidebar__default__light__01.png",
    surfaces: ["sidebar"],
  }),
];

describe("library logic", () => {
  it("filters by surface like design.py refs: all-surface icons in, pack previews out", () => {
    expect(entriesFor(library, "sidebar").map((e) => e.label)).toEqual([
      "Icons",
      "Page 2",
      "sidebar__default__light__01",
    ]);
    expect(entriesFor(library, "")).toHaveLength(5);
  });

  it("finds a picture for screenshots, exported frames and the cache", () => {
    expect(thumbnailUrl(library[4] as LibraryEntry)).toBe(
      "/__refs/screenshots/sidebar__default__light__01.png",
    );
    expect(thumbnailUrl(library[0] as LibraryEntry)).toBe(
      "/__refs/figma-export/notion-icons-components.svg",
    );
    expect(thumbnailUrl(library[2] as LibraryEntry)).toBe("/__refs/cache/fig_SMhKvO_2_26722.png");
  });

  it("groups captures first", () => {
    expect(groupByKind(library).map(([kind]) => kind)).toEqual([
      "surface-capture",
      "app-screen",
      "website-page",
      "icon-set",
      "pack-preview",
    ]);
  });
});

describe("LibraryBrowser", () => {
  beforeEach(() => {
    vi.stubGlobal(
      "fetch",
      vi.fn(() => Promise.resolve(new Response(JSON.stringify(library)))),
    );
  });
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("lists every entry and opens one in the overlay", async () => {
    const onOpen = vi.fn();
    render(<LibraryBrowser onOpen={onOpen} />);
    expect(await screen.findByLabelText("Entry count")).toHaveTextContent("5 of 5 entries");

    fireEvent.change(screen.getByRole("combobox", { name: "Filter by surface" }), {
      target: { value: "settings-row" },
    });
    expect(screen.getByLabelText("Entry count")).toHaveTextContent("2 of 5 entries");

    fireEvent.click(screen.getByRole("button", { name: "Open Contact Sales in the overlay" }));
    expect(onOpen).toHaveBeenCalledWith(
      "fig:SMhKvO:2:26722",
      "/__refs/cache/fig_SMhKvO_2_26722.png",
    );
  });
});
