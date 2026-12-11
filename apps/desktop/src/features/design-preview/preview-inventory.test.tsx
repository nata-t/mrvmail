import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { MailBlocksSection } from "./mail-blocks/mail-blocks-section";
import { PrimitivesSection } from "./primitives/primitives-section";

// Only the file names are read: the globs are lazy and never imported.
const primitiveFiles = Object.keys(
  import.meta.glob("../../shared/design-system/primitives/*.tsx"),
).filter((path) => !path.endsWith(".test.tsx"));
const mailBlockFiles = Object.keys(
  import.meta.glob("../../shared/design-system/mail/*/*.preview.tsx"),
);

const baseName = (path: string) => path.split("/").at(-1)?.replace(".tsx", "") ?? path;
const slot = (name: string) => (root: HTMLElement) =>
  root.querySelector(`[data-slot="${name}"]`) !== null;
const button = (name: string) => (root: HTMLElement) =>
  within(root).queryAllByRole("button", { name }).length > 0;

/** How to find each primitive: its root slot, or the trigger of an overlay that renders closed. */
const primitiveProbes: Record<string, (root: HTMLElement) => boolean> = {
  "alert-dialog": button("Open alert"),
  alert: slot("alert"),
  avatar: slot("avatar"),
  badge: slot("badge"),
  button: slot("button"),
  card: slot("card"),
  checkbox: slot("checkbox"),
  command: slot("command"),
  "context-menu": (root) => within(root).queryByText("Right-click here") !== null,
  dialog: button("Open dialog"),
  "dropdown-menu": button("Open menu"),
  "hover-card": button("Ada Park"),
  input: slot("input"),
  label: slot("label"),
  popover: button("Open popover"),
  progress: slot("progress"),
  "radio-group": slot("radio-group"),
  resizable: slot("resizable-panel-group"),
  "scroll-area": slot("scroll-area"),
  select: slot("select-trigger"),
  separator: slot("separator"),
  sheet: button("Open side panel"),
  skeleton: slot("skeleton"),
  sonner: button("Show toast"),
  switch: slot("switch"),
  tabs: slot("tabs"),
  textarea: slot("textarea"),
  "toggle-group": slot("toggle-group"),
  toggle: slot("toggle"),
  tooltip: (root) => button("Archive")(within(root).getByRole("region", { name: "Overlays" })),
};

describe("Design Preview inventory", () => {
  it("has a probe for every primitive file", () => {
    expect(primitiveFiles.map(baseName).sort()).toEqual(Object.keys(primitiveProbes).sort());
  });

  it("finds every mail block preview", () => {
    expect(mailBlockFiles.length).toBe(9);
  });

  it.each(Object.entries(primitiveProbes))("shows the %s primitive", (_, probe) => {
    const { container } = render(<PrimitivesSection />);
    expect(probe(container)).toBe(true);
  });

  it.each(mailBlockFiles.map((path) => path.split("/").at(-2) ?? path))(
    "shows the %s mail block",
    (name) => {
      const { container } = render(<MailBlocksSection />);
      expect(container.querySelector(`[data-slot="${name}"]`)).not.toBeNull();
    },
  );
});

describe("Design Preview forced states", () => {
  it("forces focus on text fields, choices and select triggers", () => {
    render(<PrimitivesSection />);
    for (const name of ["focused input", "focused comment"]) {
      expect(screen.getByRole("textbox", { name })).toHaveClass("force-focus");
    }
    expect(screen.getByRole("switch", { name: "focused switch" })).toHaveClass("force-focus");
    expect(screen.getByRole("combobox", { name: "Group by (focus)" })).toHaveClass("force-focus");
    expect(screen.getByRole("combobox", { name: "Group by (disabled)" })).toBeDisabled();
  });

  it("holds menu items in their hover, disabled and danger states", () => {
    render(<PrimitivesSection />);
    const menu = screen.getByRole("group", { name: "Menu item states" });
    expect(within(menu).getByText("hover")).toHaveAttribute("data-highlighted");
    expect(within(menu).getByText("disabled")).toHaveAttribute("data-disabled");
    expect(within(menu).getByText("danger")).toHaveAttribute("data-variant", "danger");
  });

  it("forces hover and focus on tabs and icon buttons", () => {
    render(<PrimitivesSection />);
    const tabs = screen.getByRole("tablist", { name: "Tab states" });
    expect(within(tabs).getByRole("tab", { name: "hover" })).toHaveClass("force-hover");
    render(<MailBlocksSection />);
    const [hover] = screen.getAllByRole("button", { name: "Archive (hover)" });
    expect(hover).toHaveClass("force-hover");
    expect(hover).toHaveAttribute("data-slot", "icon-button");
  });
});
