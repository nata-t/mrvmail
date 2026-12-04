import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { TypeSection } from "./type-section";

describe("TypeSection", () => {
  it("shows a sample for every text size, smallest first", () => {
    render(<TypeSection />);
    const samples = [...document.querySelectorAll("[data-type-size]")];
    expect(samples.map((s) => s.getAttribute("data-type-size"))).toEqual([
      "xs",
      "sm",
      "base",
      "lg",
      "xl",
      "2xl",
    ]);
    expect(samples[1]).toHaveClass("text-sm");
  });

  it("shows every weight, the tracking steps and the mono family", () => {
    render(<TypeSection />);
    const entry = screen.getByRole("region", { name: "Weights and families" });
    expect(within(entry).getByText("label-strong")).toHaveClass("font-label-strong");
    expect(within(entry).getByText(/Message-ID/)).toHaveClass("font-mono");
  });

  it("rebuilds the Page 2 side panel block for the overlay", () => {
    render(<TypeSection />);
    const specimen = document.querySelector('[data-specimen="page-2-panel"]');
    expect(specimen).toHaveClass("w-(--side-panel-width)", "pl-4", "pr-6");
    expect(within(specimen as HTMLElement).getByText("Page overview")).toHaveClass(
      "text-xs",
      "font-label-strong",
      "leading-auto",
    );
    expect(within(specimen as HTMLElement).getAllByRole("definition")).toHaveLength(5);
  });
});
