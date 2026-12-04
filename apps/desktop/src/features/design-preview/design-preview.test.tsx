import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import { ThemeProvider } from "@/shared/design-system";

import { DesignPreview } from "./design-preview";
import { previewSections, sectionFromHash, wantsDesignPreview } from "./design-preview.logic";

const renderPreview = () =>
  render(
    <ThemeProvider initial={{ theme: "light" }}>
      <DesignPreview />
    </ThemeProvider>,
  );

describe("DesignPreview", () => {
  beforeEach(() => {
    window.location.hash = "";
  });

  it("shows a nav entry for every section the plan lists", () => {
    renderPreview();
    const nav = screen.getByRole("navigation", { name: "Design Preview sections" });
    const labels = within(nav)
      .getAllByRole("link")
      .map((link) => link.textContent);
    expect(labels).toEqual([
      "Colors",
      "Type",
      "Space",
      "Radius & Shadow",
      "Motion",
      "Icons",
      "Illustrations",
      "Primitives",
      "Mail blocks",
      "Library",
    ]);
  });

  it("opens a section from the nav and marks it current", () => {
    renderPreview();
    fireEvent.click(screen.getByRole("link", { name: "Icons" }));
    expect(screen.getByRole("link", { name: "Icons" })).toHaveAttribute("aria-current", "page");
    expect(screen.getByRole("main", { name: "Icons" })).toBeInTheDocument();
  });

  it("switches the theme from the toolbar", () => {
    renderPreview();
    fireEvent.click(screen.getByRole("button", { name: "dark" }));
    expect(document.documentElement).toHaveAttribute("data-theme", "dark");
  });
});

describe("design preview logic", () => {
  it("is asked for with ?view=design-preview", () => {
    expect(wantsDesignPreview("?view=design-preview")).toBe(true);
    expect(wantsDesignPreview("?view=other")).toBe(false);
    expect(wantsDesignPreview("")).toBe(false);
  });

  it("reads the section from the hash, falling back to the first", () => {
    expect(sectionFromHash("#motion").id).toBe("motion");
    expect(sectionFromHash("#nope")).toBe(previewSections[0]);
  });
});
