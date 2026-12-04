import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { Progress } from "./progress";

describe("Progress", () => {
  it("reports its value and fills that share of the track", () => {
    render(<Progress value={40} aria-label="Syncing" />);
    const bar = screen.getByRole("progressbar", { name: "Syncing" });
    expect(bar).toHaveAttribute("aria-valuenow", "40");
    expect(bar).toHaveClass("h-1", "rounded-full", "bg-surface-hover");
    const fill = bar.querySelector('[data-slot="progress-indicator"]');
    expect(fill).toHaveStyle({ transform: "translateX(-60%)" });
  });

  it("is empty without a value", () => {
    render(<Progress aria-label="Waiting" />);
    const fill = screen
      .getByRole("progressbar", { name: "Waiting" })
      .querySelector('[data-slot="progress-indicator"]');
    expect(fill).toHaveStyle({ transform: "translateX(-100%)" });
  });
});
